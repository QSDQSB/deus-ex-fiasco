//! Reading and checking a proposition (`specs/phase2/proposition-language.md`
//! §4). Validation is static: it needs the vocabulary and the limits, never
//! the game's facts. A tree is untrusted until it has passed.

use crate::ast::{Basis, Cmp, Expr, OPS, RESERVED_OPS, TimeRef};
use crate::vocabulary::{Bilingual, Vocabulary};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The sort of an expression (§2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Sort {
    Bool,
    Int,
    Player,
    Players,
    Character,
    CharacterType,
    Alignment,
}

impl Sort {
    fn name(self) -> Bilingual {
        let (en, zh) = match self {
            Sort::Bool => ("a truth value", "真假值"),
            Sort::Int => ("an integer", "整数"),
            Sort::Player => ("a player", "玩家"),
            Sort::Players => ("a set of players", "玩家集合"),
            Sort::Character => ("a character", "角色"),
            Sort::CharacterType => ("a character type", "角色类型"),
            Sort::Alignment => ("an alignment", "阵营"),
        };
        Bilingual::new(en, zh)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DiagnosticCode {
    Malformed,
    UnsupportedConstruct,
    TypeMismatch,
    UnboundVariable,
    ShadowedVariable,
    InvalidName,
    TooFewOperands,
    DuplicatePlayer,
    UnknownPlayer,
    UnknownCharacter,
    UnknownDetermination,
    InvalidTime,
    TooDeep,
    TooLarge,
    TooCostly,
}

/// Why a proposition was refused, and at which node (`/of/0/left`; the root
/// is `/`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    pub code: DiagnosticCode,
    pub path: String,
    pub message: Bilingual,
}

/// How large a proposition may be before it is refused unevaluated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The deepest nesting; the root is at depth 1.
    pub max_depth: usize,
    pub max_nodes: usize,
    /// The largest estimated cost: the sum over nodes of n^b, for n players
    /// and b binders whose body the node is inside.
    pub max_cost: u64,
    /// The longest text that is read at all.
    pub max_bytes: usize,
}

/// How many diagnostics one proposition reports at most.
pub const MAX_DIAGNOSTICS: usize = 64;

/// Whether `text` has the form of a fact or group name, or of an id of a
/// vocabulary (§2): 1 to 64 ASCII letters, digits, `-`, `_` and `.`. The form
/// is restricted so that a rendering cannot be made to read as another tree.
#[must_use]
pub fn is_name(text: &str) -> bool {
    (1..=64).contains(&text.len())
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_depth: 24,
            max_nodes: 400,
            max_cost: 200_000,
            max_bytes: 65_536,
        }
    }
}

fn diagnostic(code: DiagnosticCode, path: &str, en: String, zh: String) -> Diagnostic {
    Diagnostic {
        code,
        path: String::from(if path.is_empty() { "/" } else { path }),
        message: Bilingual { en, zh },
    }
}

/// Read a proposition from JSON text. Text that is not JSON, and a tree that
/// is not of the language, are `MALFORMED`; a tree that uses an operator kept
/// for a later version is `UNSUPPORTED_CONSTRUCT`.
pub fn parse(text: &str, limits: &Limits) -> Result<Expr, Vec<Diagnostic>> {
    if text.len() > limits.max_bytes {
        return Err(vec![diagnostic(
            DiagnosticCode::TooLarge,
            "",
            format!(
                "The text is {} bytes long; the limit is {}.",
                text.len(),
                limits.max_bytes
            ),
            format!("文本长 {} 字节；上限为 {}。", text.len(), limits.max_bytes),
        )]);
    }
    let value: Value = serde_json::from_str(text).map_err(|error| {
        vec![diagnostic(
            DiagnosticCode::Malformed,
            "",
            format!("This is not JSON: {error}."),
            format!("这不是 JSON：{error}。"),
        )]
    })?;
    parse_value(value)
}

/// Read a proposition from a JSON value, as [`parse`] does from text.
pub fn parse_value(value: Value) -> Result<Expr, Vec<Diagnostic>> {
    let mut found = Vec::new();
    unknown_ops(&value, "", &mut found);
    if !found.is_empty() {
        found.truncate(MAX_DIAGNOSTICS);
        return Err(found);
    }
    serde_json::from_value(value).map_err(|error| {
        vec![diagnostic(
            DiagnosticCode::Malformed,
            "",
            format!("This is not a proposition of the language: {error}."),
            format!("这不是本语言的命题：{error}。"),
        )]
    })
}

/// Every node whose `op` the language does not have, told apart by whether
/// the name is reserved.
fn unknown_ops(value: &Value, path: &str, found: &mut Vec<Diagnostic>) {
    match value {
        Value::Object(fields) => {
            if let Some(Value::String(op)) = fields.get("op")
                && !OPS.contains(&op.as_str())
            {
                if RESERVED_OPS.contains(&op.as_str()) {
                    found.push(diagnostic(
                        DiagnosticCode::UnsupportedConstruct,
                        path,
                        format!(
                            "The operator \"{op}\" is reserved for a later version of the language."
                        ),
                        format!("运算符 \"{op}\" 保留给本语言的后续版本。"),
                    ));
                } else {
                    found.push(diagnostic(
                        DiagnosticCode::Malformed,
                        path,
                        format!("The language has no operator \"{op}\"."),
                        format!("本语言没有运算符 \"{op}\"。"),
                    ));
                }
            }
            for (key, child) in fields {
                unknown_ops(child, &format!("{path}/{key}"), found);
            }
        }
        Value::Array(items) => {
            for (index, child) in items.iter().enumerate() {
                unknown_ops(child, &format!("{path}/{index}"), found);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

/// Check a tree against the vocabulary and the limits. Empty when it is a
/// valid proposition; otherwise every reason it is not.
#[must_use]
pub fn validate(expr: &Expr, vocabulary: &Vocabulary, limits: &Limits) -> Vec<Diagnostic> {
    let mut checker = Checker {
        vocabulary,
        limits,
        players: u64::try_from(vocabulary.players.len().max(1)).unwrap_or(u64::MAX),
        found: Vec::new(),
        scope: Vec::new(),
        nodes: 0,
        cost: 0,
        too_deep: false,
    };
    let sort = checker.check(expr, "", 1);
    if let Some(sort) = sort
        && sort != Sort::Bool
    {
        checker.mismatch("", Sort::Bool, sort);
    }
    if checker.nodes > limits.max_nodes {
        checker.found.push(diagnostic(
            DiagnosticCode::TooLarge,
            "",
            format!(
                "The proposition has {} nodes; the limit is {}.",
                checker.nodes, limits.max_nodes
            ),
            format!(
                "该命题有 {} 个节点；上限为 {}。",
                checker.nodes, limits.max_nodes
            ),
        ));
    }
    if checker.cost > limits.max_cost {
        checker.found.push(diagnostic(
            DiagnosticCode::TooCostly,
            "",
            format!(
                "Evaluating the proposition is estimated at {} steps; the limit is {}.",
                checker.cost, limits.max_cost
            ),
            format!(
                "该命题的求值估计需要 {} 步；上限为 {}。",
                checker.cost, limits.max_cost
            ),
        ));
    }
    checker.found.truncate(MAX_DIAGNOSTICS);
    checker.found
}

struct Checker<'a> {
    vocabulary: &'a Vocabulary,
    limits: &'a Limits,
    players: u64,
    found: Vec<Diagnostic>,
    scope: Vec<String>,
    nodes: usize,
    cost: u64,
    too_deep: bool,
}

fn valid_variable(name: &str) -> bool {
    let mut chars = name.chars();
    name.len() <= 32
        && chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

impl Checker<'_> {
    fn push(&mut self, code: DiagnosticCode, path: &str, en: String, zh: String) {
        self.found.push(diagnostic(code, path, en, zh));
    }

    fn mismatch(&mut self, path: &str, wanted: Sort, got: Sort) {
        let (wanted, got) = (wanted.name(), got.name());
        self.push(
            DiagnosticCode::TypeMismatch,
            path,
            format!("This must be {}, and it is {}.", wanted.en, got.en),
            format!("此处应为{}，实际为{}。", wanted.zh, got.zh),
        );
    }

    /// Check `expr` and require its sort to be `wanted`.
    fn expect(&mut self, expr: &Expr, path: &str, depth: usize, wanted: Sort) {
        if let Some(got) = self.check(expr, path, depth)
            && got != wanted
        {
            self.mismatch(path, wanted, got);
        }
    }

    /// A time reference where one is required: it is never defaulted.
    fn time(&mut self, at: Option<TimeRef>, path: &str) {
        match at {
            None => self.push(
                DiagnosticCode::InvalidTime,
                path,
                String::from("This needs a time reference (\"at\"); none is assumed."),
                String::from("此处需要时间引用（\"at\"）；不会默认任何时间。"),
            ),
            Some(TimeRef::Dawn(0) | TimeRef::Dusk(0)) => self.push(
                DiagnosticCode::InvalidTime,
                &format!("{path}/at"),
                String::from("Nights and days are numbered from 1."),
                String::from("夜晚和白天从 1 开始编号。"),
            ),
            Some(TimeRef::Now | TimeRef::Dawn(_) | TimeRef::Dusk(_) | TimeRef::Entry(_)) => {}
        }
    }

    fn basis(&mut self, basis: &Basis, path: &str) {
        match basis {
            Basis::Actual | Basis::Perceived => {}
            Basis::Registered { determination } => {
                if !self.vocabulary.has_determination(determination) {
                    self.push(
                        DiagnosticCode::UnknownDetermination,
                        &format!("{path}/basis"),
                        format!("The game has no determination \"{determination}\"."),
                        format!("本局没有判定 \"{determination}\"。"),
                    );
                }
            }
        }
    }

    /// A binder: its name, its set, and its body with the name in scope.
    fn binder(
        &mut self,
        var: &str,
        set: &Expr,
        body: (&Expr, &str, Sort),
        path: &str,
        depth: usize,
    ) {
        if !valid_variable(var) {
            self.push(
                DiagnosticCode::InvalidName,
                path,
                format!(
                    "\"{var}\" is not a variable name: at most 32 letters, digits and _, starting with a letter."
                ),
                format!("\"{var}\" 不是合法的变量名：至多 32 个字母、数字和 _，并以字母开头。"),
            );
        } else if self
            .vocabulary
            .players
            .iter()
            .any(|player| player.id.0 == var)
        {
            self.push(
                DiagnosticCode::InvalidName,
                path,
                format!("\"{var}\" is the id of a player and cannot name a variable."),
                format!("\"{var}\" 是一名玩家的标识，不能用作变量名。"),
            );
        }
        if self.scope.iter().any(|name| name == var) {
            self.push(
                DiagnosticCode::ShadowedVariable,
                path,
                format!("The variable \"{var}\" is already in use here."),
                format!("变量 \"{var}\" 在此处已被使用。"),
            );
        }
        self.expect(set, &format!("{path}/in"), depth + 1, Sort::Players);
        let (body, field, wanted) = body;
        self.scope.push(String::from(var));
        self.expect(body, &format!("{path}/{field}"), depth + 1, wanted);
        self.scope.pop();
    }

    /// The sort of `expr`, or `None` when it could not be told. Every problem
    /// found on the way is recorded.
    fn check(&mut self, expr: &Expr, path: &str, depth: usize) -> Option<Sort> {
        if depth > self.limits.max_depth {
            if !self.too_deep {
                self.too_deep = true;
                self.push(
                    DiagnosticCode::TooDeep,
                    path,
                    format!(
                        "The proposition is nested deeper than {} levels.",
                        self.limits.max_depth
                    ),
                    format!("该命题的嵌套超过 {} 层。", self.limits.max_depth),
                );
            }
            return None;
        }
        self.nodes = self.nodes.saturating_add(1);
        let binders = u32::try_from(self.scope.len()).unwrap_or(u32::MAX);
        self.cost = self
            .cost
            .saturating_add(self.players.saturating_pow(binders));
        let next = depth + 1;
        match expr {
            Expr::Bool { .. } => Some(Sort::Bool),
            Expr::Int { .. } => Some(Sort::Int),
            Expr::Player { id } => {
                if !self.vocabulary.has_player(id) {
                    self.push(
                        DiagnosticCode::UnknownPlayer,
                        path,
                        format!("The game has no player \"{id}\"."),
                        format!("本局没有玩家 \"{id}\"。"),
                    );
                }
                Some(Sort::Player)
            }
            Expr::Character { id } => {
                if !self.vocabulary.script.characters.contains_key(id) {
                    self.push(
                        DiagnosticCode::UnknownCharacter,
                        path,
                        format!("The script has no character \"{id}\"."),
                        format!("本剧本没有角色 \"{id}\"。"),
                    );
                }
                Some(Sort::Character)
            }
            Expr::CharacterType { .. } => Some(Sort::CharacterType),
            Expr::Alignment { .. } => Some(Sort::Alignment),
            Expr::Var { name } => {
                if !self.scope.iter().any(|bound| bound == name) {
                    self.push(
                        DiagnosticCode::UnboundVariable,
                        path,
                        format!("Nothing here binds the variable \"{name}\"."),
                        format!("此处没有绑定变量 \"{name}\"。"),
                    );
                }
                Some(Sort::Player)
            }
            Expr::AllPlayers {} => Some(Sort::Players),
            Expr::Players { ids } => {
                self.nodes = self.nodes.saturating_add(ids.len());
                for (index, id) in ids.iter().enumerate() {
                    if !self.vocabulary.has_player(id) {
                        self.push(
                            DiagnosticCode::UnknownPlayer,
                            path,
                            format!("The game has no player \"{id}\"."),
                            format!("本局没有玩家 \"{id}\"。"),
                        );
                    }
                    if ids.iter().take(index).any(|earlier| earlier == id) {
                        self.push(
                            DiagnosticCode::DuplicatePlayer,
                            path,
                            format!("The player \"{id}\" is listed more than once."),
                            format!("玩家 \"{id}\" 被列出了不止一次。"),
                        );
                    }
                }
                Some(Sort::Players)
            }
            Expr::Group { name } => {
                self.name(name, path);
                Some(Sort::Players)
            }
            Expr::Fact { name } => {
                self.name(name, path);
                Some(Sort::Bool)
            }
            Expr::Filter { var, set, cond } => {
                self.binder(var, set, (cond, "where", Sort::Bool), path, depth);
                Some(Sort::Players)
            }
            Expr::Exists { var, set, cond } | Expr::ForAll { var, set, cond } => {
                self.binder(var, set, (cond, "where", Sort::Bool), path, depth);
                Some(Sort::Bool)
            }
            Expr::Min { var, set, of }
            | Expr::Max { var, set, of }
            | Expr::Sum { var, set, of } => {
                self.binder(var, set, (of, "of", Sort::Int), path, depth);
                Some(Sort::Int)
            }
            Expr::CharacterOf { player, basis, at } => {
                self.lookup(player, basis, *at, path, next);
                Some(Sort::Character)
            }
            Expr::TypeOf { player, basis, at } => {
                self.lookup(player, basis, *at, path, next);
                Some(Sort::CharacterType)
            }
            Expr::AlignmentOf { player, basis, at } => {
                self.lookup(player, basis, *at, path, next);
                if *basis == Basis::Perceived {
                    self.push(
                        DiagnosticCode::UnsupportedConstruct,
                        &format!("{path}/basis"),
                        String::from(
                            "The language has no perceived alignment: only a character or a character type can be perceived.",
                        ),
                        String::from("本语言没有“自己以为的阵营”：只有角色和角色类型可以是自己以为的。"),
                    );
                }
                Some(Sort::Alignment)
            }
            Expr::Alive { player, at, .. } => {
                self.expect(player, &format!("{path}/player"), next, Sort::Player);
                self.time(*at, path);
                Some(Sort::Bool)
            }
            Expr::SeatOf { player } => {
                self.expect(player, &format!("{path}/player"), next, Sort::Player);
                Some(Sort::Int)
            }
            Expr::SeatDistance { a, b } => {
                self.expect(a, &format!("{path}/a"), next, Sort::Player);
                self.expect(b, &format!("{path}/b"), next, Sort::Player);
                Some(Sort::Int)
            }
            Expr::In { player, set } => {
                self.expect(player, &format!("{path}/player"), next, Sort::Player);
                self.expect(set, &format!("{path}/set"), next, Sort::Players);
                Some(Sort::Bool)
            }
            Expr::Count { of } => {
                self.expect(of, &format!("{path}/of"), next, Sort::Players);
                Some(Sort::Int)
            }
            Expr::Arith { left, right, .. } => {
                self.expect(left, &format!("{path}/left"), next, Sort::Int);
                self.expect(right, &format!("{path}/right"), next, Sort::Int);
                Some(Sort::Int)
            }
            Expr::Compare { cmp, left, right } => {
                self.compare(*cmp, left, right, path, next);
                Some(Sort::Bool)
            }
            Expr::Not { of } => {
                self.expect(of, &format!("{path}/of"), next, Sort::Bool);
                Some(Sort::Bool)
            }
            Expr::And { of } | Expr::Or { of } => {
                if of.len() < 2 {
                    self.push(
                        DiagnosticCode::TooFewOperands,
                        path,
                        String::from("This needs at least two operands."),
                        String::from("此处至少需要两个操作数。"),
                    );
                }
                for (index, operand) in of.iter().enumerate() {
                    self.expect(operand, &format!("{path}/of/{index}"), next, Sort::Bool);
                }
                Some(Sort::Bool)
            }
        }
    }

    fn name(&mut self, name: &str, path: &str) {
        if !is_name(name) {
            self.push(
                DiagnosticCode::InvalidName,
                path,
                String::from(
                    "A fact or group name is 1 to 64 letters, digits, hyphens, underscores and full stops.",
                ),
                String::from("事实或玩家组的名称由 1 至 64 个字母、数字、连字符、下划线和句点组成。"),
            );
        }
    }

    fn lookup(
        &mut self,
        player: &Expr,
        basis: &Basis,
        at: Option<TimeRef>,
        path: &str,
        depth: usize,
    ) {
        self.expect(player, &format!("{path}/player"), depth, Sort::Player);
        self.basis(basis, path);
        match basis {
            Basis::Actual | Basis::Perceived => self.time(at, path),
            Basis::Registered { .. } => {
                if at.is_some() {
                    self.push(
                        DiagnosticCode::InvalidTime,
                        &format!("{path}/at"),
                        String::from(
                            "A registration belongs to its determination and takes no time reference.",
                        ),
                        String::from("“被当作”属于它所针对的判定，不带时间引用。"),
                    );
                }
            }
        }
    }

    fn compare(&mut self, cmp: Cmp, left: &Expr, right: &Expr, path: &str, depth: usize) {
        let (left_path, right_path) = (format!("{path}/left"), format!("{path}/right"));
        match cmp {
            Cmp::Lt | Cmp::Le | Cmp::Gt | Cmp::Ge => {
                self.expect(left, &left_path, depth, Sort::Int);
                self.expect(right, &right_path, depth, Sort::Int);
            }
            Cmp::Eq | Cmp::Ne => {
                let left = self.check(left, &left_path, depth);
                let right = self.check(right, &right_path, depth);
                for (sort, at) in [(left, &left_path), (right, &right_path)] {
                    if let Some(sort @ (Sort::Bool | Sort::Players)) = sort {
                        let name = sort.name();
                        self.push(
                            DiagnosticCode::TypeMismatch,
                            at,
                            format!("Equality is not defined for {}.", name.en),
                            format!("{}不能比较是否相等。", name.zh),
                        );
                    }
                }
                if let (Some(left), Some(right)) = (left, right)
                    && left != right
                    && !matches!(left, Sort::Bool | Sort::Players)
                    && !matches!(right, Sort::Bool | Sort::Players)
                {
                    self.mismatch(&right_path, left, right);
                }
            }
        }
    }
}
