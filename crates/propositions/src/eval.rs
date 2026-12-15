//! The evaluator (`specs/phase2/proposition-language.md` §5 and §6). It reads
//! a context and changes nothing. Every sub-expression has a value or is
//! unresolved in one of three kinds, and nothing unresolved becomes false.

use crate::ast::{
    Alignment, ArithFn, Basis, CharacterId, CharacterType, Cmp, DeterminationId, Expr, LifeBasis,
    TimeRef,
};
use crate::context::{Lookup, MomentLookup, SemanticContext, SnapshotRef};
use crate::render::render_both;
use crate::validate::{Diagnostic, Limits, validate};
use crate::vocabulary::{Bilingual, Vocabulary};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use clocktower_domain::{PlayerId, Seq};
use serde::{Deserialize, Serialize};

/// What a proposition evaluates to (§5.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Verdict {
    True,
    False,
    /// A fact it needs is not available.
    Unknown,
    /// It depends on a human determination that has not been made.
    DecisionRequired,
    /// Part of it has no defined value in this state.
    Undefined,
}

/// The three ways an expression can be without a value. None is false.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Kind {
    Unknown,
    DecisionRequired,
    Undefined,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IssueCode {
    MissingFact,
    MissingExternalFact,
    MissingGroup,
    IncompleteGroup,
    HistoryUnavailable,
    PendingDetermination,
    EmptyAggregate,
    ModuloByZero,
    ArithmeticOverflow,
    MomentNotReached,
    MomentNotOnBranch,
    AmbiguousMoment,
    NotApplicable,
}

impl IssueCode {
    /// The kind of unresolved value this causes (§6).
    #[must_use]
    pub fn kind(self) -> Kind {
        match self {
            IssueCode::MissingFact
            | IssueCode::MissingExternalFact
            | IssueCode::MissingGroup
            | IssueCode::IncompleteGroup
            | IssueCode::HistoryUnavailable => Kind::Unknown,
            IssueCode::PendingDetermination => Kind::DecisionRequired,
            IssueCode::EmptyAggregate
            | IssueCode::ModuloByZero
            | IssueCode::ArithmeticOverflow
            | IssueCode::MomentNotReached
            | IssueCode::MomentNotOnBranch
            | IssueCode::AmbiguousMoment
            | IssueCode::NotApplicable => Kind::Undefined,
        }
    }

    /// Whether the code names no subject, so that the node is its identity.
    fn computed(self) -> bool {
        matches!(
            self,
            IssueCode::EmptyAggregate | IssueCode::ModuloByZero | IssueCode::ArithmeticOverflow
        )
    }
}

/// Which fact about a player the context was asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Aspect {
    Character,
    PerceivedCharacter,
    Type,
    Alignment,
    Alive,
    ApparentlyAlive,
}

/// Why a value is unresolved: what is missing, pending or undefined, and at
/// which node.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Issue {
    pub code: IssueCode,
    pub kind: Kind,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player: Option<PlayerId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aspect: Option<Aspect>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<TimeRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub determination: Option<DeterminationId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub message: Bilingual,
}

impl Issue {
    /// Whether the two are one issue (§6): the same subject, or for a code
    /// that names none, the same node.
    #[must_use]
    pub fn same(&self, other: &Issue) -> bool {
        self.code == other.code
            && self.player == other.player
            && self.name == other.name
            && self.determination == other.determination
            && self.aspect == other.aspect
            && self.at == other.at
            && (!self.code.computed() || self.path == other.path)
    }
}

/// A time reference and the log entry the context resolved it to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ResolvedMoment {
    pub at: TimeRef,
    pub entry: Seq,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceKind {
    Fact,
    Group,
}

/// An external fact or group that was consulted, with its provenance.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Source {
    pub kind: SourceKind,
    pub name: String,
    pub source: String,
}

/// The value of a sub-expression, for explanation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Shown {
    Bool(bool),
    Int(i64),
    Player(PlayerId),
    Character(CharacterId),
    CharacterType(CharacterType),
    Alignment(Alignment),
    /// The players who are members, and those whose membership is unresolved.
    Players {
        members: Vec<PlayerId>,
        unresolved: Vec<PlayerId>,
    },
    Unresolved(Kind),
}

/// One evaluated sub-expression. The body of a binder is not traced once per
/// player; its binder says who decided it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Trace {
    pub path: String,
    pub text: Bilingual,
    pub value: Shown,
    /// For `exists`, the players for whom it holds; for `forAll`, those for
    /// whom it fails; for `min` and `max`, those who attain the value.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub witnesses: Vec<PlayerId>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Trace>,
}

/// The result of evaluating one proposition against one snapshot (§6).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Evaluation {
    pub verdict: Verdict,
    /// The snapshot this result is about, and no other.
    pub snapshot: SnapshotRef,
    pub moments: Vec<ResolvedMoment>,
    /// What an unresolved verdict rests on. Empty for `TRUE` and `FALSE`.
    pub issues: Vec<Issue>,
    /// Issues that arose and did not reach the verdict.
    pub absorbed: Vec<Issue>,
    pub sources: Vec<Source>,
    pub trace: Trace,
}

/// Evaluate `expr` against `context`. The tree is validated against the
/// context's vocabulary first, and a tree that is not a valid proposition has
/// no verdict: its diagnostics are returned instead.
pub fn evaluate(
    context: &dyn SemanticContext,
    expr: &Expr,
    limits: &Limits,
) -> Result<Evaluation, Vec<Diagnostic>> {
    let vocabulary = context.vocabulary();
    let found = validate(expr, &vocabulary, limits);
    if !found.is_empty() {
        return Err(found);
    }
    let mut evaluator = Evaluator {
        context,
        order: vocabulary.seat_order(),
        vocabulary,
        env: Vec::new(),
        absorbed: Vec::new(),
        moments: Vec::new(),
        sources: Vec::new(),
        focus: None,
    };
    let (value, trace) = evaluator.eval(expr, "", true);
    let (verdict, issues) = match as_bool(value, "") {
        Ok(true) => (Verdict::True, Vec::new()),
        Ok(false) => (Verdict::False, Vec::new()),
        Err(unresolved) => (
            match unresolved.kind {
                Kind::Unknown => Verdict::Unknown,
                Kind::DecisionRequired => Verdict::DecisionRequired,
                Kind::Undefined => Verdict::Undefined,
            },
            distinct(unresolved.issues),
        ),
    };
    let absorbed = evaluator
        .absorbed
        .into_iter()
        .filter(|issue| !issues.iter().any(|reached| reached.same(issue)))
        .collect();
    Ok(Evaluation {
        verdict,
        snapshot: context.snapshot(),
        moments: evaluator.moments,
        issues,
        absorbed,
        sources: evaluator.sources,
        trace: trace.unwrap_or_else(|| Trace {
            path: String::from("/"),
            text: render_both(expr),
            value: Shown::Unresolved(Kind::Undefined),
            witnesses: Vec::new(),
            children: Vec::new(),
        }),
    })
}

/// A value without one: its kind, and the issues it rests on.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Unresolved {
    kind: Kind,
    issues: Vec<Issue>,
}

/// True, false or unresolved.
type Tri = Result<bool, Unresolved>;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Val {
    Bool(bool),
    Int(i64),
    Player(PlayerId),
    Character(CharacterId),
    Type(CharacterType),
    Alignment(Alignment),
    /// Each player of the game, in seat order, with their membership.
    Players(Vec<(PlayerId, Tri)>),
}

type Res = Result<Val, Unresolved>;

fn shown_path(path: &str) -> String {
    String::from(if path.is_empty() { "/" } else { path })
}

fn issue(code: IssueCode, path: &str, message: Bilingual) -> Issue {
    Issue {
        code,
        kind: code.kind(),
        path: shown_path(path),
        player: None,
        aspect: None,
        at: None,
        determination: None,
        options: None,
        name: None,
        message,
    }
}

fn single(issue: Issue) -> Unresolved {
    Unresolved {
        kind: issue.kind,
        issues: vec![issue],
    }
}

/// The issues with each one kept once, in the order met.
fn distinct(issues: Vec<Issue>) -> Vec<Issue> {
    let mut kept: Vec<Issue> = Vec::new();
    for issue in issues {
        if !kept.iter().any(|earlier| earlier.same(&issue)) {
            kept.push(issue);
        }
    }
    kept
}

/// A tree whose sorts do not fit reached the evaluator. Validation refuses
/// such a tree, so this says the caller skipped it; it is surfaced as
/// undefined instead of being answered.
fn fault(path: &str) -> Unresolved {
    single(issue(
        IssueCode::NotApplicable,
        path,
        Bilingual::new(
            "This part of the proposition has no value of the sort its place needs; the proposition was not validated.",
            "命题的这一部分没有其位置所需类别的值；该命题未经校验。",
        ),
    ))
}

fn as_bool(value: Res, path: &str) -> Tri {
    match value {
        Ok(Val::Bool(value)) => Ok(value),
        Ok(
            Val::Int(_)
            | Val::Player(_)
            | Val::Character(_)
            | Val::Type(_)
            | Val::Alignment(_)
            | Val::Players(_),
        ) => Err(fault(path)),
        Err(unresolved) => Err(unresolved),
    }
}

fn as_int(value: Res, path: &str) -> Result<i64, Unresolved> {
    match value {
        Ok(Val::Int(value)) => Ok(value),
        Ok(
            Val::Bool(_)
            | Val::Player(_)
            | Val::Character(_)
            | Val::Type(_)
            | Val::Alignment(_)
            | Val::Players(_),
        ) => Err(fault(path)),
        Err(unresolved) => Err(unresolved),
    }
}

fn as_player(value: Res, path: &str) -> Result<PlayerId, Unresolved> {
    match value {
        Ok(Val::Player(value)) => Ok(value),
        Ok(
            Val::Bool(_)
            | Val::Int(_)
            | Val::Character(_)
            | Val::Type(_)
            | Val::Alignment(_)
            | Val::Players(_),
        ) => Err(fault(path)),
        Err(unresolved) => Err(unresolved),
    }
}

fn as_set(value: Res, path: &str) -> Result<Vec<(PlayerId, Tri)>, Unresolved> {
    match value {
        Ok(Val::Players(value)) => Ok(value),
        Ok(
            Val::Bool(_)
            | Val::Int(_)
            | Val::Player(_)
            | Val::Character(_)
            | Val::Type(_)
            | Val::Alignment(_),
        ) => Err(fault(path)),
        Err(unresolved) => Err(unresolved),
    }
}

fn shown(value: &Res) -> Shown {
    match value {
        Ok(Val::Bool(value)) => Shown::Bool(*value),
        Ok(Val::Int(value)) => Shown::Int(*value),
        Ok(Val::Player(value)) => Shown::Player(value.clone()),
        Ok(Val::Character(value)) => Shown::Character(value.clone()),
        Ok(Val::Type(value)) => Shown::CharacterType(*value),
        Ok(Val::Alignment(value)) => Shown::Alignment(*value),
        Ok(Val::Players(members)) => Shown::Players {
            members: members
                .iter()
                .filter(|(_, member)| matches!(member, Ok(true)))
                .map(|(player, _)| player.clone())
                .collect(),
            unresolved: members
                .iter()
                .filter(|(_, member)| member.is_err())
                .map(|(player, _)| player.clone())
                .collect(),
        },
        Err(unresolved) => Shown::Unresolved(unresolved.kind),
    }
}

fn type_name(value: CharacterType) -> &'static str {
    match value {
        CharacterType::Townsfolk => "Townsfolk",
        CharacterType::Outsider => "Outsider",
        CharacterType::Minion => "Minion",
        CharacterType::Demon => "Demon",
    }
}

fn alignment_name(value: Alignment) -> &'static str {
    match value {
        Alignment::Good => "Good",
        Alignment::Evil => "Evil",
    }
}

fn aspect_name(aspect: Aspect) -> Bilingual {
    let (en, zh) = match aspect {
        Aspect::Character => ("character", "角色"),
        Aspect::PerceivedCharacter => ("perceived character", "自己以为的角色"),
        Aspect::Type => ("character type", "角色类型"),
        Aspect::Alignment => ("alignment", "阵营"),
        Aspect::Alive => ("whether they are alive", "是否存活"),
        Aspect::ApparentlyAlive => ("whether they appear alive", "是否看似存活"),
    };
    Bilingual::new(en, zh)
}

fn at_name(at: TimeRef) -> Bilingual {
    match at {
        TimeRef::Now => Bilingual::new("now", "当前"),
        TimeRef::Dawn(day) => {
            Bilingual::new(format!("the dawn of day {day}"), format!("第 {day} 天黎明"))
        }
        TimeRef::Dusk(night) => Bilingual::new(
            format!("the dusk of night {night}"),
            format!("第 {night} 夜黄昏"),
        ),
        TimeRef::Entry(seq) => {
            Bilingual::new(format!("log entry {seq}"), format!("日志条目 {seq}"))
        }
    }
}

/// The player fact a lookup is about, for its issue. A registration has a
/// determination and no time; every other fact has a time.
struct Subject<'a> {
    player: &'a PlayerId,
    aspect: Aspect,
    at: Option<TimeRef>,
    determination: Option<&'a DeterminationId>,
}

#[derive(Clone, Copy)]
enum Aggregate {
    Min,
    Max,
    Sum,
}

struct Evaluator<'a> {
    context: &'a dyn SemanticContext,
    vocabulary: Vocabulary,
    /// The players in seat order.
    order: Vec<PlayerId>,
    /// The bound variables, innermost last.
    env: Vec<(String, PlayerId)>,
    absorbed: Vec<Issue>,
    moments: Vec<ResolvedMoment>,
    sources: Vec<Source>,
    /// While the set of an `in` is evaluated, the one player whose
    /// membership is asked: a `filter` on that chain evaluates its `where`
    /// for that player alone, so that nothing unresolved about another
    /// player's membership reaches the `in`, not even as absorbed (§5.7).
    focus: Option<PlayerId>,
}

impl Evaluator<'_> {
    fn absorb(&mut self, issues: Vec<Issue>) {
        for issue in issues {
            if !self.absorbed.iter().any(|earlier| earlier.same(&issue)) {
                self.absorbed.push(issue);
            }
        }
    }

    /// Strong Kleene conjunction (`settles` false) or disjunction (`settles`
    /// true), the same whatever the order of the operands (§5.6).
    fn kleene(&mut self, operands: Vec<Tri>, settles: bool) -> Tri {
        let settled = operands
            .iter()
            .any(|operand| matches!(operand, Ok(value) if *value == settles));
        let unresolved: Vec<Unresolved> = operands.into_iter().filter_map(Result::err).collect();
        if settled {
            for operand in unresolved {
                self.absorb(operand.issues);
            }
            return Ok(settles);
        }
        if unresolved.is_empty() {
            return Ok(!settles);
        }
        let has = |kind| unresolved.iter().any(|operand| operand.kind == kind);
        let kind = if has(Kind::Unknown) {
            Kind::Unknown
        } else if has(Kind::DecisionRequired) {
            Kind::DecisionRequired
        } else {
            Kind::Undefined
        };
        Err(Unresolved {
            kind,
            issues: distinct(unresolved.into_iter().flat_map(|u| u.issues).collect()),
        })
    }

    /// What a strict operator is when these of its needs are unresolved
    /// (§5.4): undefined is settled and wins.
    fn strict(&mut self, unresolved: Vec<Unresolved>) -> Unresolved {
        let has = |kind| unresolved.iter().any(|operand| operand.kind == kind);
        if has(Kind::Undefined) {
            let mut issues = Vec::new();
            for operand in unresolved {
                match operand.kind {
                    Kind::Undefined => issues.extend(operand.issues),
                    Kind::Unknown | Kind::DecisionRequired => self.absorb(operand.issues),
                }
            }
            return Unresolved {
                kind: Kind::Undefined,
                issues: distinct(issues),
            };
        }
        let kind = if has(Kind::Unknown) {
            Kind::Unknown
        } else {
            Kind::DecisionRequired
        };
        Unresolved {
            kind,
            issues: distinct(unresolved.into_iter().flat_map(|u| u.issues).collect()),
        }
    }

    fn bound<T>(&mut self, var: &str, player: &PlayerId, body: impl FnOnce(&mut Self) -> T) -> T {
        self.env.push((String::from(var), player.clone()));
        let value = body(self);
        self.env.pop();
        value
    }

    fn eval(&mut self, expr: &Expr, path: &str, traced: bool) -> (Res, Option<Trace>) {
        let mut children = Vec::new();
        let mut witnesses = Vec::new();
        let value = self.node(expr, path, traced, &mut children, &mut witnesses);
        let trace = traced.then(|| Trace {
            path: shown_path(path),
            text: render_both(expr),
            value: shown(&value),
            witnesses,
            children,
        });
        (value, trace)
    }

    /// Evaluate an operand that is not the body of a binder.
    fn child(
        &mut self,
        expr: &Expr,
        path: &str,
        field: &str,
        traced: bool,
        children: &mut Vec<Trace>,
    ) -> (Res, String) {
        let at = format!("{path}/{field}");
        let (value, trace) = self.eval(expr, &at, traced);
        children.extend(trace);
        (value, at)
    }

    fn node(
        &mut self,
        expr: &Expr,
        path: &str,
        traced: bool,
        children: &mut Vec<Trace>,
        witnesses: &mut Vec<PlayerId>,
    ) -> Res {
        match expr {
            Expr::Bool { value } => Ok(Val::Bool(*value)),
            Expr::Int { value } => Ok(Val::Int(*value)),
            Expr::Player { id } => Ok(Val::Player(id.clone())),
            Expr::Character { id } => Ok(Val::Character(id.clone())),
            Expr::CharacterType { value } => Ok(Val::Type(*value)),
            Expr::Alignment { value } => Ok(Val::Alignment(*value)),
            Expr::Var { name } => self
                .env
                .iter()
                .rev()
                .find(|(bound, _)| bound == name)
                .map(|(_, player)| Val::Player(player.clone()))
                .ok_or_else(|| fault(path)),
            Expr::AllPlayers {} => Ok(Val::Players(
                self.order
                    .iter()
                    .map(|player| (player.clone(), Ok(true)))
                    .collect(),
            )),
            Expr::Players { ids } => Ok(Val::Players(
                self.order
                    .iter()
                    .map(|player| (player.clone(), Ok(ids.contains(player))))
                    .collect(),
            )),
            Expr::Group { name } => Ok(self.group(name, path)),
            Expr::Fact { name } => match self.context.fact(name) {
                Some(fact) => {
                    self.source(SourceKind::Fact, name, fact.source);
                    Ok(Val::Bool(fact.value))
                }
                None => {
                    let mut missing = issue(
                        IssueCode::MissingExternalFact,
                        path,
                        Bilingual::new(
                            format!("No fact \"{name}\" has been supplied."),
                            format!("尚未提供事实 \"{name}\"。"),
                        ),
                    );
                    missing.name = Some(name.clone());
                    Err(single(missing))
                }
            },
            Expr::Filter { var, set, cond } => {
                let (members, _) = self.child(set, path, "in", traced, children);
                let members = as_set(members, path)?;
                let body_path = format!("{path}/where");
                let mut kept = Vec::new();
                for (player, member) in members {
                    if self.focus.as_ref().is_some_and(|focus| *focus != player) {
                        continue;
                    }
                    if matches!(member, Ok(false)) {
                        kept.push((player, Ok(false)));
                        continue;
                    }
                    // The condition is not on the chain of an `in`'s set.
                    let outer = self.focus.take();
                    let body = self.bound(var, &player, |this| {
                        as_bool(this.eval(cond, &body_path, false).0, &body_path)
                    });
                    self.focus = outer;
                    let membership = self.kleene(vec![member, body], false);
                    kept.push((player, membership));
                }
                Ok(Val::Players(kept))
            }
            Expr::Exists { var, set, cond } => {
                let (members, _) = self.child(set, path, "in", traced, children);
                let members = as_set(members, path)?;
                let body_path = format!("{path}/where");
                let mut terms = Vec::new();
                for (player, member) in members {
                    if matches!(member, Ok(false)) {
                        continue;
                    }
                    let body = self.bound(var, &player, |this| {
                        as_bool(this.eval(cond, &body_path, false).0, &body_path)
                    });
                    let term = self.kleene(vec![member, body], false);
                    if matches!(term, Ok(true)) {
                        witnesses.push(player);
                    }
                    terms.push(term);
                }
                self.kleene(terms, true).map(Val::Bool)
            }
            Expr::ForAll { var, set, cond } => {
                let (members, _) = self.child(set, path, "in", traced, children);
                let members = as_set(members, path)?;
                let body_path = format!("{path}/where");
                let mut terms = Vec::new();
                for (player, member) in members {
                    if matches!(member, Ok(false)) {
                        continue;
                    }
                    let body = self.bound(var, &player, |this| {
                        as_bool(this.eval(cond, &body_path, false).0, &body_path)
                    });
                    let outside = member.map(|inside| !inside);
                    let term = self.kleene(vec![outside, body], true);
                    if matches!(term, Ok(false)) {
                        witnesses.push(player);
                    }
                    terms.push(term);
                }
                self.kleene(terms, false).map(Val::Bool)
            }
            Expr::Count { of } => {
                let (members, _) = self.child(of, path, "of", traced, children);
                let members = as_set(members, path)?;
                let mut count: i64 = 0;
                let mut unresolved = Vec::new();
                for (_, member) in members {
                    match member {
                        Ok(true) => count = count.saturating_add(1),
                        Ok(false) => {}
                        Err(open) => unresolved.push(open),
                    }
                }
                if unresolved.is_empty() {
                    Ok(Val::Int(count))
                } else {
                    Err(self.strict(unresolved))
                }
            }
            Expr::Min { var, set, of } => self.aggregate(
                Aggregate::Min,
                (var, set, of),
                path,
                traced,
                children,
                witnesses,
            ),
            Expr::Max { var, set, of } => self.aggregate(
                Aggregate::Max,
                (var, set, of),
                path,
                traced,
                children,
                witnesses,
            ),
            Expr::Sum { var, set, of } => self.aggregate(
                Aggregate::Sum,
                (var, set, of),
                path,
                traced,
                children,
                witnesses,
            ),
            Expr::CharacterOf { player, basis, at } => {
                let (player, at_path) = self.child(player, path, "player", traced, children);
                let player = as_player(player, &at_path)?;
                self.character(&player, basis, *at, path)
                    .map(Val::Character)
            }
            Expr::TypeOf { player, basis, at } => {
                let (player, at_path) = self.child(player, path, "player", traced, children);
                let player = as_player(player, &at_path)?;
                match basis {
                    Basis::Actual | Basis::Perceived => {
                        let character = self.character(&player, basis, *at, path)?;
                        self.vocabulary
                            .script
                            .characters
                            .get(&character)
                            .map(|found| Val::Type(*found))
                            .ok_or_else(|| fault(path))
                    }
                    Basis::Registered { determination } => {
                        let lookup = self.context.registered_type(&player, determination);
                        let subject = Subject {
                            player: &player,
                            aspect: Aspect::Type,
                            at: None,
                            determination: Some(determination),
                        };
                        self.answer(lookup, &subject, path, |value| {
                            String::from(type_name(*value))
                        })
                        .map(Val::Type)
                    }
                }
            }
            Expr::AlignmentOf { player, basis, at } => {
                let (player, at_path) = self.child(player, path, "player", traced, children);
                let player = as_player(player, &at_path)?;
                let (lookup, subject) = match basis {
                    Basis::Actual => {
                        let moment = self.moment(*at, path)?;
                        (
                            self.context.alignment(&player, moment),
                            Subject {
                                player: &player,
                                aspect: Aspect::Alignment,
                                at: *at,
                                determination: None,
                            },
                        )
                    }
                    Basis::Registered { determination } => (
                        self.context.registered_alignment(&player, determination),
                        Subject {
                            player: &player,
                            aspect: Aspect::Alignment,
                            at: None,
                            determination: Some(determination),
                        },
                    ),
                    Basis::Perceived => return Err(fault(path)),
                };
                self.answer(lookup, &subject, path, |value| {
                    String::from(alignment_name(*value))
                })
                .map(Val::Alignment)
            }
            Expr::Alive { player, basis, at } => {
                let (player, at_path) = self.child(player, path, "player", traced, children);
                let player = as_player(player, &at_path)?;
                let moment = self.moment(*at, path)?;
                let (lookup, aspect) = match basis {
                    LifeBasis::Actual => (self.context.alive(&player, moment), Aspect::Alive),
                    LifeBasis::Apparent => (
                        self.context.apparently_alive(&player, moment),
                        Aspect::ApparentlyAlive,
                    ),
                };
                let subject = Subject {
                    player: &player,
                    aspect,
                    at: *at,
                    determination: None,
                };
                self.answer(lookup, &subject, path, |value| format!("{value}"))
                    .map(Val::Bool)
            }
            Expr::SeatOf { player } => {
                let (player, at_path) = self.child(player, path, "player", traced, children);
                let player = as_player(player, &at_path)?;
                self.vocabulary
                    .players
                    .iter()
                    .find(|seated| seated.id == player)
                    .map(|seated| Val::Int(i64::from(seated.seat)))
                    .ok_or_else(|| fault(path))
            }
            Expr::SeatDistance { a, b } => {
                let (a, a_path) = self.child(a, path, "a", traced, children);
                let (b, b_path) = self.child(b, path, "b", traced, children);
                let (a, b) = (as_player(a, &a_path)?, as_player(b, &b_path)?);
                let position = |player: &PlayerId| self.order.iter().position(|p| p == player);
                let (Some(i), Some(j)) = (position(&a), position(&b)) else {
                    return Err(fault(path));
                };
                let apart = i.abs_diff(j);
                let around = self.order.len().saturating_sub(apart);
                i64::try_from(apart.min(around))
                    .map(Val::Int)
                    .map_err(|_| fault(path))
            }
            Expr::In { player, set } => {
                let (player, at_path) = self.child(player, path, "player", traced, children);
                let player = as_player(player, &at_path)?;
                let outer = self.focus.replace(player.clone());
                let (members, set_path) = self.child(set, path, "set", traced, children);
                self.focus = outer;
                let members = as_set(members, &set_path)?;
                members
                    .into_iter()
                    .find(|(member, _)| *member == player)
                    .ok_or_else(|| fault(path))?
                    .1
                    .map(Val::Bool)
            }
            Expr::Arith {
                function,
                left,
                right,
            } => {
                let (left, left_path) = self.child(left, path, "left", traced, children);
                let (right, right_path) = self.child(right, path, "right", traced, children);
                match (as_int(left, &left_path), as_int(right, &right_path)) {
                    (Ok(left), Ok(right)) => arith(*function, left, right, path).map(Val::Int),
                    (left, right) => {
                        Err(self.strict([left.err(), right.err()].into_iter().flatten().collect()))
                    }
                }
            }
            Expr::Compare { cmp, left, right } => {
                let (left, left_path) = self.child(left, path, "left", traced, children);
                let (right, right_path) = self.child(right, path, "right", traced, children);
                match (left, right) {
                    (Ok(left), Ok(right)) => match cmp {
                        Cmp::Eq => Ok(Val::Bool(left == right)),
                        Cmp::Ne => Ok(Val::Bool(left != right)),
                        Cmp::Lt | Cmp::Le | Cmp::Gt | Cmp::Ge => {
                            let left = as_int(Ok(left), &left_path)?;
                            let right = as_int(Ok(right), &right_path)?;
                            Ok(Val::Bool(match cmp {
                                Cmp::Lt => left < right,
                                Cmp::Le => left <= right,
                                Cmp::Gt => left > right,
                                Cmp::Ge => left >= right,
                                Cmp::Eq => left == right,
                                Cmp::Ne => left != right,
                            }))
                        }
                    },
                    (left, right) => {
                        Err(self.strict([left.err(), right.err()].into_iter().flatten().collect()))
                    }
                }
            }
            Expr::Not { of } => {
                let (value, at_path) = self.child(of, path, "of", traced, children);
                as_bool(value, &at_path).map(|value| Val::Bool(!value))
            }
            Expr::And { of } => {
                let operands = self.operands(of, path, traced, children);
                self.kleene(operands, false).map(Val::Bool)
            }
            Expr::Or { of } => {
                let operands = self.operands(of, path, traced, children);
                self.kleene(operands, true).map(Val::Bool)
            }
        }
    }

    fn operands(
        &mut self,
        of: &[Expr],
        path: &str,
        traced: bool,
        children: &mut Vec<Trace>,
    ) -> Vec<Tri> {
        of.iter()
            .enumerate()
            .map(|(index, operand)| {
                let (value, at) =
                    self.child(operand, path, &format!("of/{index}"), traced, children);
                as_bool(value, &at)
            })
            .collect()
    }

    fn aggregate(
        &mut self,
        which: Aggregate,
        (var, set, of): (&str, &Expr, &Expr),
        path: &str,
        traced: bool,
        children: &mut Vec<Trace>,
        witnesses: &mut Vec<PlayerId>,
    ) -> Res {
        let (members, _) = self.child(set, path, "in", traced, children);
        let members = as_set(members, path)?;
        let body_path = format!("{path}/of");
        let mut values: Vec<(PlayerId, i64)> = Vec::new();
        let mut unresolved = Vec::new();
        for (player, member) in members {
            match member {
                Ok(false) => {}
                Err(open) => unresolved.push(open),
                Ok(true) => {
                    let value = self.bound(var, &player, |this| {
                        as_int(this.eval(of, &body_path, false).0, &body_path)
                    });
                    match value {
                        Ok(value) => values.push((player, value)),
                        Err(open) => unresolved.push(open),
                    }
                }
            }
        }
        if !unresolved.is_empty() {
            return Err(self.strict(unresolved));
        }
        let extreme = match which {
            Aggregate::Min => values.iter().map(|(_, value)| *value).min(),
            Aggregate::Max => values.iter().map(|(_, value)| *value).max(),
            Aggregate::Sum => {
                return values
                    .iter()
                    .try_fold(0i64, |total, (_, value)| total.checked_add(*value))
                    .map(Val::Int)
                    .ok_or_else(|| overflow(path));
            }
        };
        let Some(extreme) = extreme else {
            return Err(single(issue(
                IssueCode::EmptyAggregate,
                path,
                Bilingual::new(
                    "A minimum or maximum over no players has no value.",
                    "对零名玩家取最小值或最大值没有定义。",
                ),
            )));
        };
        witnesses.extend(
            values
                .into_iter()
                .filter(|(_, value)| *value == extreme)
                .map(|(player, _)| player),
        );
        Ok(Val::Int(extreme))
    }

    fn source(&mut self, kind: SourceKind, name: &str, source: String) {
        if !self
            .sources
            .iter()
            .any(|known| known.kind == kind && known.name == name)
        {
            self.sources.push(Source {
                kind,
                name: String::from(name),
                source,
            });
        }
    }

    fn group(&mut self, name: &str, path: &str) -> Val {
        let Some(group) = self.context.group(name) else {
            let mut missing = issue(
                IssueCode::MissingGroup,
                path,
                Bilingual::new(
                    format!("No group \"{name}\" has been supplied."),
                    format!("尚未提供玩家组 \"{name}\"。"),
                ),
            );
            missing.name = Some(String::from(name));
            let unknown = single(missing);
            return Val::Players(
                self.order
                    .iter()
                    .map(|player| (player.clone(), Err(unknown.clone())))
                    .collect(),
            );
        };
        let members = self
            .order
            .iter()
            .map(|player| {
                let membership = if group.members.contains(player) {
                    Ok(true)
                } else if group.complete || group.non_members.contains(player) {
                    Ok(false)
                } else {
                    let mut open = issue(
                        IssueCode::IncompleteGroup,
                        path,
                        Bilingual::new(
                            format!(
                                "The group \"{name}\" is not complete and does not say whether player {player} is a member."
                            ),
                            format!(
                                "玩家组 \"{name}\" 并不完整，没有说明玩家 {player} 是否属于其中。"
                            ),
                        ),
                    );
                    open.name = Some(String::from(name));
                    open.player = Some(player.clone());
                    Err(single(open))
                };
                (player.clone(), membership)
            })
            .collect();
        self.source(SourceKind::Group, name, group.source);
        Val::Players(members)
    }

    /// Resolve `at` to a log entry of this snapshot's branch (§5.2). The
    /// evaluator never picks among moments and never substitutes the present.
    fn moment(&mut self, at: Option<TimeRef>, path: &str) -> Result<Seq, Unresolved> {
        // Validation refuses a lookup without the time it needs.
        let at = at.ok_or_else(|| fault(path))?;
        let name = at_name(at);
        let (code, message) = match self.context.moment(at) {
            MomentLookup::At(entry) => {
                let resolved = ResolvedMoment { at, entry };
                if at != TimeRef::Now && !self.moments.contains(&resolved) {
                    self.moments.push(resolved);
                }
                return Ok(entry);
            }
            MomentLookup::NotReached => (
                IssueCode::MomentNotReached,
                Bilingual::new(
                    format!(
                        "The moment \"{}\" has not happened in this history.",
                        name.en
                    ),
                    format!("“{}”这一时刻在本局历史中尚未发生。", name.zh),
                ),
            ),
            MomentLookup::NotOnBranch => (
                IssueCode::MomentNotOnBranch,
                Bilingual::new(
                    format!(
                        "The moment \"{}\" is on a branch this snapshot is not on.",
                        name.en
                    ),
                    format!("“{}”这一时刻位于本快照所在分支之外。", name.zh),
                ),
            ),
            MomentLookup::Ambiguous => (
                IssueCode::AmbiguousMoment,
                Bilingual::new(
                    format!("More than one moment of this history fits \"{}\".", name.en),
                    format!("本局历史中有不止一个时刻符合“{}”。", name.zh),
                ),
            ),
            MomentLookup::Unavailable => (
                IssueCode::HistoryUnavailable,
                Bilingual::new(
                    format!(
                        "The context does not hold the history for the moment \"{}\".",
                        name.en
                    ),
                    format!("上下文没有“{}”这一时刻的历史。", name.zh),
                ),
            ),
        };
        let mut unresolved = issue(code, path, message);
        unresolved.at = Some(at);
        Err(single(unresolved))
    }

    /// What the fact is about, in words: the aspect, and its time or its
    /// determination.
    fn described(subject: &Subject<'_>) -> Bilingual {
        let aspect = aspect_name(subject.aspect);
        match (subject.determination, subject.at) {
            (Some(determination), _) => Bilingual::new(
                format!("{}, as registered for \"{determination}\"", aspect.en),
                format!("针对 \"{determination}\" 被当作的{}", aspect.zh),
            ),
            (None, Some(at)) => {
                let at = at_name(at);
                Bilingual::new(
                    format!("{}, {}", aspect.en, at.en),
                    format!("{}，{}", aspect.zh, at.zh),
                )
            }
            (None, None) => aspect,
        }
    }

    fn about(issue: &mut Issue, subject: &Subject<'_>) {
        issue.player = Some(subject.player.clone());
        issue.aspect = Some(subject.aspect);
        issue.at = subject.at;
        issue.determination = subject.determination.cloned();
    }

    /// Turn a context's answer about a player into a value or an issue (§5.3).
    fn answer<T>(
        &self,
        lookup: Lookup<T>,
        subject: &Subject<'_>,
        path: &str,
        name: impl Fn(&T) -> String,
    ) -> Result<T, Unresolved> {
        let what = Self::described(subject);
        let player = subject.player;
        let mut unresolved = match lookup {
            Lookup::Known(value) => return Ok(value),
            Lookup::Unavailable => issue(
                IssueCode::MissingFact,
                path,
                Bilingual::new(
                    format!(
                        "The context does not hold this fact about player {player} ({}).",
                        what.en
                    ),
                    format!("上下文没有玩家 {player} 的这一事实（{}）。", what.zh),
                ),
            ),
            Lookup::Pending(options) => {
                let options: Vec<String> = options.iter().map(name).collect();
                let mut pending = issue(
                    IssueCode::PendingDetermination,
                    path,
                    Bilingual::new(
                        format!(
                            "A determination about player {player} has not been made ({}); the options are: {}.",
                            what.en,
                            options.join(", ")
                        ),
                        format!(
                            "关于玩家 {player} 的一项判定尚未作出（{}）；可选项为：{}。",
                            what.zh,
                            options.join("、")
                        ),
                    ),
                );
                pending.options = Some(options);
                pending
            }
            Lookup::NotApplicable => issue(
                IssueCode::NotApplicable,
                path,
                Bilingual::new(
                    format!("There is no such fact about player {player} ({}).", what.en),
                    format!("不存在关于玩家 {player} 的这一事实（{}）。", what.zh),
                ),
            ),
        };
        Self::about(&mut unresolved, subject);
        Err(single(unresolved))
    }

    /// A player's character on `basis`: actual, perceived, or registered for
    /// one determination. Three different facts.
    fn character(
        &mut self,
        player: &PlayerId,
        basis: &Basis,
        at: Option<TimeRef>,
        path: &str,
    ) -> Result<CharacterId, Unresolved> {
        let (lookup, subject) = match basis {
            Basis::Actual => {
                let moment = self.moment(at, path)?;
                (
                    self.context.character(player, moment),
                    Subject {
                        player,
                        aspect: Aspect::Character,
                        at,
                        determination: None,
                    },
                )
            }
            Basis::Perceived => {
                let moment = self.moment(at, path)?;
                (
                    self.context.perceived_character(player, moment),
                    Subject {
                        player,
                        aspect: Aspect::PerceivedCharacter,
                        at,
                        determination: None,
                    },
                )
            }
            Basis::Registered { determination } => (
                self.context.registered_character(player, determination),
                Subject {
                    player,
                    aspect: Aspect::Character,
                    at: None,
                    determination: Some(determination),
                },
            ),
        };
        self.answer(lookup, &subject, path, |value| value.0.clone())
    }
}

fn overflow(path: &str) -> Unresolved {
    single(issue(
        IssueCode::ArithmeticOverflow,
        path,
        Bilingual::new(
            "The result is outside the range of the language's integers.",
            "结果超出了本语言整数的范围。",
        ),
    ))
}

fn arith(function: ArithFn, left: i64, right: i64, path: &str) -> Result<i64, Unresolved> {
    let value = match function {
        ArithFn::Add => left.checked_add(right),
        ArithFn::Sub => left.checked_sub(right),
        ArithFn::Mul => left.checked_mul(right),
        ArithFn::Mod => {
            if right == 0 {
                return Err(single(issue(
                    IssueCode::ModuloByZero,
                    path,
                    Bilingual::new(
                        "A remainder by zero has no value.",
                        "除数为零的余数没有定义。",
                    ),
                )));
            }
            // The remainder by -1 is 0 for every integer, the least included.
            if right == -1 {
                Some(0)
            } else {
                left.checked_rem_euclid(right)
            }
        }
    };
    value.ok_or_else(|| overflow(path))
}
