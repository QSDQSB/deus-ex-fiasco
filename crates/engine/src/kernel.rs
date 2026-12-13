use crate::ruleset::{Ruleset, Step};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use clocktower_domain::{
    Branch, Decision, DecisionDraft, DecisionId, Diagnostic, DiagnosticCode, EventDraft,
    EventEntry, GameConfig, Input, LogEntry, ManualOverride, RuleId, Seq, Status,
};
use core::fmt;

/// A log entry in the vocabulary of ruleset `R`.
pub type Entry<R> = LogEntry<
    <R as Ruleset>::Event,
    <R as Ruleset>::Prompt,
    <R as Ruleset>::Answer,
    <R as Ruleset>::Change,
>;

/// What a human does to a game: answer a pending decision, go back to an
/// earlier point and continue from there (D40), or change the state by a
/// manual override (D38). [`replay`] re-executes these.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act<A, C> {
    Input(Input<A>),
    Branch(Branch),
    Override(ManualOverride<C>),
}

/// The state and pending decisions where the active branch ends.
type Resting<R> = (<R as Ruleset>::State, Vec<Decision<<R as Ruleset>::Prompt>>);

/// A legal input: the decision it answers and the events that follow from it.
type Checked<R> = (DecisionId, Vec<EventDraft<<R as Ruleset>::Event>>);

/// Automatic steps allowed in one transition before the kernel stops and reports.
pub const STEP_LIMIT: usize = 10_000;

/// An immutable game value. Its fields are private and every transition
/// returns a new value, so a rejected input cannot leave anything half-changed
/// and any earlier value stays usable.
pub struct Game<R: Ruleset> {
    config: GameConfig,
    setup: R::Setup,
    log: Vec<Entry<R>>,
    state: R::State,
    pending: Vec<Decision<R::Prompt>>,
}

/// The result of one call to [`Game::advance`].
pub struct Transition<R: Ruleset> {
    pub game: Game<R>,
    /// False when nothing was applied; `game` then equals the game that was advanced.
    pub accepted: bool,
    pub status: Status,
    /// Events committed by this transition, in order.
    pub events: Vec<EventEntry<R::Event>>,
    pub outcome: Option<R::Outcome>,
    pub diagnostics: Vec<Diagnostic>,
}

/// Why [`replay`] stopped early.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayFailure {
    /// Index of the act that was not accepted, or `None` if setup was refused.
    pub at: Option<usize>,
    pub diagnostics: Vec<Diagnostic>,
}

impl<R: Ruleset> Game<R> {
    /// Start a game. Nothing is resolved until the first [`Game::advance`].
    pub fn create(config: GameConfig, setup: R::Setup) -> Result<Self, Vec<Diagnostic>> {
        if config.ruleset != R::ID || config.ruleset_version != R::VERSION {
            return Err(vec![Diagnostic::new(
                DiagnosticCode::InvalidSetup,
                format!(
                    "config is for {}@{}, not {}@{}",
                    config.ruleset,
                    config.ruleset_version,
                    R::ID,
                    R::VERSION
                ),
            )]);
        }
        let state = R::init(&config, &setup).map_err(|messages| {
            messages
                .into_iter()
                .map(|message| Diagnostic::new(DiagnosticCode::InvalidSetup, message))
                .collect::<Vec<_>>()
        })?;
        Ok(Self {
            config,
            setup,
            log: Vec::new(),
            state,
            pending: Vec::new(),
        })
    }

    pub fn config(&self) -> &GameConfig {
        &self.config
    }
    pub fn setup(&self) -> &R::Setup {
        &self.setup
    }
    pub fn log(&self) -> &[Entry<R>] {
        &self.log
    }
    pub fn state(&self) -> &R::State {
        &self.state
    }
    pub fn pending(&self) -> &[Decision<R::Prompt>] {
        &self.pending
    }
    pub fn view(&self) -> R::View {
        R::view(&self.state)
    }

    /// The entries of the active branch, first to last. Every other entry of
    /// the log is left: kept, and still a point that can be returned to.
    pub fn active(&self) -> Vec<Seq> {
        active_path(&self.log)
    }

    /// Every human act in the log, in order: what [`replay`] re-executes to
    /// reproduce the whole history, left branches included.
    pub fn acts(&self) -> Vec<Act<R::Answer, R::Change>> {
        self.log
            .iter()
            .filter_map(|entry| match entry {
                LogEntry::Input { input, .. } => Some(Act::Input(input.clone())),
                LogEntry::Branch { branch, .. } => Some(Act::Branch(branch.clone())),
                LogEntry::Override { manual, .. } => Some(Act::Override(manual.clone())),
                LogEntry::Event(_) | LogEntry::Decision { .. } => None,
            })
            .collect()
    }

    /// The version an input or a branch must quote: the length of the log, so
    /// every accepted act, a branch included, makes earlier inputs stale.
    pub fn state_version(&self) -> Seq {
        self.log.len() as Seq
    }

    /// Why `input` would be rejected right now; empty when it would be accepted.
    pub fn validate_input(&self, input: &Input<R::Answer>) -> Vec<Diagnostic> {
        self.check(input).err().unwrap_or_default()
    }

    /// Apply `input` if given, then resolve automatically until a human is
    /// needed, the game ends, or the ruleset reports that it cannot continue.
    pub fn advance(&self, input: Option<Input<R::Answer>>) -> Transition<R> {
        let mut work = Work::<R>::new(self.log.clone(), self.state.clone(), self.pending.clone());

        if let Some(input) = input {
            let (decision, drafts) = match self.check(&input) {
                Ok(checked) => checked,
                Err(diagnostics) => return self.unchanged(diagnostics),
            };
            let seq = work.next_seq();
            work.push(LogEntry::Input { seq, input });
            work.pending.retain(|candidate| candidate.id != decision);
            if let Err(fault) = work.commit(drafts, Some(seq)) {
                return self.unchanged(vec![fault]);
            }
        }
        self.settle(work)
    }

    /// Go back to the point where the game rested at entry `branch.to`, and
    /// resolve from there as [`Game::advance`] does (D40). The entries after
    /// that point stay in the log, left. A refused branch applies nothing.
    pub fn branch(&self, branch: Branch) -> Transition<R> {
        if let Err(diagnostics) = self.check_branch(&branch) {
            return self.unchanged(diagnostics);
        }
        let mut log = self.log.clone();
        let seq = log.len() as Seq;
        log.push(LogEntry::Branch { seq, branch });
        match resting::<R>(&self.config, &self.setup, &log) {
            Ok((state, pending)) => self.settle(Work::new(log, state, pending)),
            Err(diagnostics) => self.unchanged(diagnostics),
        }
    }

    /// Change the actual state as the Storyteller says (D35, D37, D38), at any
    /// point, then resolve from the changed state as [`Game::advance`] does.
    /// Every pending decision is withdrawn first: it was asked of the state
    /// before the change. The events cite the override, not a rule. A refused
    /// override applies nothing.
    pub fn manual_override(&self, manual: ManualOverride<R::Change>) -> Transition<R> {
        let events = match self.check_manual_override(&manual) {
            Ok(events) => events,
            Err(diagnostics) => return self.unchanged(diagnostics),
        };
        let mut work = Work::<R>::new(self.log.clone(), self.state.clone(), Vec::new());
        let seq = work.next_seq();
        work.push(LogEntry::Override { seq, manual });
        // The ruleset does not know the override's place in the log.
        let drafts = events
            .into_iter()
            .map(|draft| EventDraft {
                caused_by: Some(seq),
                ..draft
            })
            .collect();
        if let Err(fault) = work.commit(drafts, None) {
            return self.unchanged(vec![fault]);
        }
        self.settle(work)
    }

    /// Resolve automatically until a human is needed, the game ends, or the
    /// ruleset reports that it cannot continue.
    fn settle(&self, mut work: Work<R>) -> Transition<R> {
        let mut steps = 0;
        while work.pending.is_empty() {
            if steps == STEP_LIMIT {
                let diagnostic = Diagnostic::new(
                    DiagnosticCode::StepLimit,
                    format!("no suspension or end after {STEP_LIMIT} automatic steps"),
                );
                return self.finish(work, Status::Blocked, None, vec![diagnostic]);
            }
            steps += 1;
            match R::step(&work.state) {
                Step::Commit(drafts) => {
                    if drafts.is_empty() {
                        return self.unchanged(vec![fault("a step committed no events")]);
                    }
                    if let Err(fault) = work.commit(drafts, None) {
                        return self.unchanged(vec![fault]);
                    }
                }
                Step::Suspend(drafts) => {
                    if drafts.is_empty() {
                        return self.unchanged(vec![fault("a step suspended on no decision")]);
                    }
                    for draft in drafts {
                        work.issue(draft);
                    }
                }
                Step::Terminal(outcome) => {
                    return self.finish(work, Status::Terminal, Some(outcome), Vec::new());
                }
                Step::Unsupported { rule, message } => {
                    let diagnostic = Diagnostic {
                        code: DiagnosticCode::Unsupported,
                        message,
                        rule,
                    };
                    return self.finish(work, Status::Blocked, None, vec![diagnostic]);
                }
            }
        }
        self.finish(work, Status::Suspended, None, Vec::new())
    }

    /// Rebuild a game from its log alone: state is the fold of the events,
    /// pending the decisions no later input answers.
    pub fn rebuild(
        config: GameConfig,
        setup: R::Setup,
        log: Vec<Entry<R>>,
    ) -> Result<Self, Vec<Diagnostic>> {
        let mut game = Self::create(config, setup)?;
        for (index, entry) in log.iter().enumerate() {
            let invalid =
                |message| Err(vec![Diagnostic::new(DiagnosticCode::InvalidSetup, message)]);
            if entry.seq() != index as Seq {
                return invalid(format!(
                    "log entry {index} carries sequence number {}",
                    entry.seq()
                ));
            }
            if let LogEntry::Branch { branch, .. } = entry
                && !log
                    .get(..index)
                    .is_some_and(|before| rested_at(before, branch.to))
            {
                return invalid(format!(
                    "log entry {index} branches to {}, not a point where the game rested before it",
                    branch.to
                ));
            }
        }
        (game.state, game.pending) = resting::<R>(&game.config, &game.setup, &log)?;
        game.log = log;
        Ok(game)
    }

    /// The causal chain behind a log entry, from the entry back to its root
    /// cause. Empty if there is no such entry.
    pub fn explain(&self, seq: Seq) -> Vec<&Entry<R>> {
        let mut chain = Vec::new();
        let mut cursor = Some(seq);
        while let Some(at) = cursor {
            let Some(entry) = usize::try_from(at).ok().and_then(|i| self.log.get(i)) else {
                break;
            };
            chain.push(entry);
            cursor = match entry {
                LogEntry::Event(event) => event.caused_by,
                LogEntry::Decision { .. }
                | LogEntry::Input { .. }
                | LogEntry::Branch { .. }
                | LogEntry::Override { .. } => None,
            };
        }
        chain
    }

    /// The decision `input` answers and the events that follow, or why it is rejected.
    fn check(&self, input: &Input<R::Answer>) -> Result<Checked<R>, Vec<Diagnostic>> {
        let reject = |code, message: String| Err(vec![Diagnostic::new(code, message)]);
        let version = self.state_version();
        if input.state_version != version {
            return reject(
                DiagnosticCode::StaleInput,
                format!(
                    "input is for state version {}; the game is at {version}",
                    input.state_version
                ),
            );
        }
        let Some(decision) = self.pending.iter().find(|d| d.id == input.decision) else {
            return reject(
                DiagnosticCode::UnknownDecision,
                format!("no pending decision {}", input.decision.0),
            );
        };
        match R::answer(&self.state, decision, &input.answer) {
            Ok(drafts) => Ok((decision.id, drafts)),
            Err(message) => Err(vec![Diagnostic {
                code: DiagnosticCode::InvalidInput,
                message,
                rule: Some(decision.rule.clone()),
            }]),
        }
    }

    /// The events that carry out `manual`, or why it is refused.
    fn check_manual_override(
        &self,
        manual: &ManualOverride<R::Change>,
    ) -> Result<Vec<EventDraft<R::Event>>, Vec<Diagnostic>> {
        let reject = |code, message: String| Err(vec![Diagnostic::new(code, message)]);
        let version = self.state_version();
        if manual.state_version != version {
            return reject(
                DiagnosticCode::StaleInput,
                format!(
                    "override is for state version {}; the game is at {version}",
                    manual.state_version
                ),
            );
        }
        if manual.reason.trim().is_empty() {
            return reject(
                DiagnosticCode::InvalidInput,
                String::from("an override needs a reason"),
            );
        }
        // A replaced outcome exists only where a rule was cited (D38): by an
        // event or a decision on the active branch.
        let cited = |rule: &RuleId| {
            self.active().iter().any(|seq| {
                match usize::try_from(*seq).ok().and_then(|i| self.log.get(i)) {
                    Some(LogEntry::Event(event)) => event.rules.contains(rule),
                    Some(LogEntry::Decision { decision, .. }) => &decision.rule == rule,
                    Some(
                        LogEntry::Input { .. }
                        | LogEntry::Branch { .. }
                        | LogEntry::Override { .. },
                    )
                    | None => false,
                }
            })
        };
        if let Some(rule) = manual.replaces.iter().find(|rule| !cited(rule)) {
            return reject(
                DiagnosticCode::InvalidInput,
                format!(
                    "the override names {} as replaced, but no event or decision of this game cites it",
                    rule.as_str()
                ),
            );
        }
        match R::manual_override(&self.state, self.status(), &manual.change) {
            Ok(events) if events.iter().all(|draft| !draft.rules.is_empty()) => reject(
                DiagnosticCode::InvalidInput,
                String::from("the override changes nothing"),
            ),
            Ok(events) => Ok(events),
            Err(message) => reject(DiagnosticCode::InvalidInput, message),
        }
    }

    /// Why `branch` would be refused right now.
    fn check_branch(&self, branch: &Branch) -> Result<(), Vec<Diagnostic>> {
        let reject = |code, message: String| Err(vec![Diagnostic::new(code, message)]);
        let version = self.state_version();
        if branch.state_version != version {
            return reject(
                DiagnosticCode::StaleInput,
                format!(
                    "branch is for state version {}; the game is at {version}",
                    branch.state_version
                ),
            );
        }
        let to = branch.to;
        if to.checked_add(1) == Some(version) {
            return reject(
                DiagnosticCode::InvalidInput,
                format!("the game already rests at entry {to}"),
            );
        }
        if to >= version {
            return reject(
                DiagnosticCode::InvalidInput,
                format!("there is no entry {to}"),
            );
        }
        if !rested_at(&self.log, to) {
            return reject(
                DiagnosticCode::InvalidInput,
                format!(
                    "the game did not rest at entry {to}; branch to the last entry before an input, a branch or an override"
                ),
            );
        }
        Ok(())
    }

    fn finish(
        &self,
        work: Work<R>,
        status: Status,
        outcome: Option<R::Outcome>,
        diagnostics: Vec<Diagnostic>,
    ) -> Transition<R> {
        Transition {
            game: Self {
                config: self.config.clone(),
                setup: self.setup.clone(),
                log: work.log,
                state: work.state,
                pending: work.pending,
            },
            accepted: true,
            status,
            events: work.events,
            outcome,
            diagnostics,
        }
    }

    /// Where the game rests: waiting on a decision, ended, or blocked.
    pub fn status(&self) -> Status {
        self.resting().0
    }

    fn resting(&self) -> (Status, Option<R::Outcome>) {
        if !self.pending.is_empty() {
            (Status::Suspended, None)
        } else if let Step::Terminal(outcome) = R::step(&self.state) {
            (Status::Terminal, Some(outcome))
        } else {
            (Status::Blocked, None)
        }
    }

    /// A transition that applied nothing, describing where the game rests.
    fn unchanged(&self, diagnostics: Vec<Diagnostic>) -> Transition<R> {
        let (status, outcome) = self.resting();
        Transition {
            game: self.clone(),
            accepted: false,
            status,
            events: Vec::new(),
            outcome,
            diagnostics,
        }
    }
}

/// Re-execute recorded acts from the initial state. Stops at the first act
/// that is not accepted.
pub fn replay<R: Ruleset>(
    config: GameConfig,
    setup: R::Setup,
    acts: impl IntoIterator<Item = Act<R::Answer, R::Change>>,
) -> Result<Transition<R>, ReplayFailure> {
    let game = Game::<R>::create(config, setup).map_err(|diagnostics| ReplayFailure {
        at: None,
        diagnostics,
    })?;
    let mut transition = game.advance(None);
    for (index, act) in acts.into_iter().enumerate() {
        transition = match act {
            Act::Input(input) => transition.game.advance(Some(input)),
            Act::Branch(branch) => transition.game.branch(branch),
            Act::Override(manual) => transition.game.manual_override(manual),
        };
        if !transition.accepted {
            return Err(ReplayFailure {
                at: Some(index),
                diagnostics: transition.diagnostics,
            });
        }
    }
    Ok(transition)
}

/// The mutable workspace of one transition. It becomes the next game only if
/// the transition completes.
struct Work<R: Ruleset> {
    log: Vec<Entry<R>>,
    /// The active branch, ascending; everything appended joins it.
    active: Vec<Seq>,
    state: R::State,
    pending: Vec<Decision<R::Prompt>>,
    events: Vec<EventEntry<R::Event>>,
}

impl<R: Ruleset> Work<R> {
    fn new(log: Vec<Entry<R>>, state: R::State, pending: Vec<Decision<R::Prompt>>) -> Self {
        Self {
            active: active_path(&log),
            log,
            state,
            pending,
            events: Vec::new(),
        }
    }

    fn next_seq(&self) -> Seq {
        self.log.len() as Seq
    }

    fn push(&mut self, entry: Entry<R>) {
        self.active.push(entry.seq());
        self.log.push(entry);
    }

    fn commit(
        &mut self,
        drafts: Vec<EventDraft<R::Event>>,
        default_cause: Option<Seq>,
    ) -> Result<(), Diagnostic> {
        for draft in drafts {
            let caused_by = draft.caused_by.or(default_cause);
            if caused_by.is_some_and(|cause| self.active.binary_search(&cause).is_err()) {
                return Err(fault(&format!(
                    "event {:?} names a cause that is not an earlier entry on the active branch",
                    draft.event
                )));
            }
            // An event cites a rule, or the manual override that caused it (D38).
            let by_override = caused_by
                .and_then(|cause| usize::try_from(cause).ok())
                .and_then(|cause| self.log.get(cause))
                .is_some_and(|cause| matches!(cause, LogEntry::Override { .. }));
            if draft.rules.is_empty() && !by_override {
                return Err(fault(&format!(
                    "event {:?} cites neither a rule nor a manual override",
                    draft.event
                )));
            }
            let entry = EventEntry {
                seq: self.next_seq(),
                rules: draft.rules,
                caused_by,
                event: draft.event,
            };
            R::apply(&mut self.state, &entry);
            self.events.push(entry.clone());
            self.push(LogEntry::Event(entry));
        }
        Ok(())
    }

    fn issue(&mut self, draft: DecisionDraft<R::Prompt>) {
        let seq = self.next_seq();
        let decision = Decision {
            id: DecisionId(seq),
            kind: draft.kind,
            owner: draft.owner,
            rule: draft.rule,
            visibility: draft.visibility,
            prompt: draft.prompt,
        };
        self.pending.push(decision.clone());
        self.push(LogEntry::Decision { seq, decision });
    }
}

/// The active branch of `log`: from the last entry back through each entry's
/// parent (a branch's target, otherwise the entry before), in ascending order.
fn active_path<E, P, A, C>(log: &[LogEntry<E, P, A, C>]) -> Vec<Seq> {
    let mut path = Vec::new();
    let mut cursor = (log.len() as Seq).checked_sub(1);
    while let Some(at) = cursor {
        path.push(at);
        cursor = match usize::try_from(at).ok().and_then(|i| log.get(i)) {
            // A target is always earlier (checked before it is logged), so this ends.
            Some(LogEntry::Branch { branch, .. }) => (branch.to < at).then_some(branch.to),
            Some(
                LogEntry::Event(_)
                | LogEntry::Decision { .. }
                | LogEntry::Input { .. }
                | LogEntry::Override { .. },
            ) => at.checked_sub(1),
            None => None,
        };
    }
    path.reverse();
    path
}

/// Whether the game rested at entry `to` of `log`: a human act (an input, a
/// branch or an override) followed it.
/// Every other point lies inside an automatic resolution, whose state was
/// never one the game waited in.
fn rested_at<E, P, A, C>(log: &[LogEntry<E, P, A, C>], to: Seq) -> bool {
    to.checked_add(1)
        .and_then(|next| usize::try_from(next).ok())
        .and_then(|next| log.get(next))
        .is_some_and(|next| {
            matches!(
                next,
                LogEntry::Input { .. } | LogEntry::Branch { .. } | LogEntry::Override { .. }
            )
        })
}

/// The state and pending decisions at the end of the active branch of `log`:
/// the fold of its events, and its decisions that no input on it answers.
fn resting<R: Ruleset>(
    config: &GameConfig,
    setup: &R::Setup,
    log: &[Entry<R>],
) -> Result<Resting<R>, Vec<Diagnostic>> {
    let mut state = R::init(config, setup).map_err(|messages| {
        messages
            .into_iter()
            .map(|message| Diagnostic::new(DiagnosticCode::InvalidSetup, message))
            .collect::<Vec<_>>()
    })?;
    let mut pending: Vec<Decision<R::Prompt>> = Vec::new();
    for seq in active_path(log) {
        match usize::try_from(seq).ok().and_then(|i| log.get(i)) {
            Some(LogEntry::Event(event)) => R::apply(&mut state, event),
            Some(LogEntry::Decision { decision, .. }) => pending.push(decision.clone()),
            Some(LogEntry::Input { input, .. }) => {
                pending.retain(|candidate| candidate.id != input.decision);
            }
            // An override withdraws every decision pending before it.
            Some(LogEntry::Override { .. }) => pending.clear(),
            Some(LogEntry::Branch { .. }) | None => {}
        }
    }
    Ok((state, pending))
}

fn fault(message: &str) -> Diagnostic {
    Diagnostic::new(
        DiagnosticCode::RulesetFault,
        format!("the ruleset broke the kernel contract: {message}"),
    )
}

// Written by hand because deriving would demand the same traits of `R` itself,
// which is only ever a marker type.
impl<R: Ruleset> Clone for Game<R> {
    fn clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            setup: self.setup.clone(),
            log: self.log.clone(),
            state: self.state.clone(),
            pending: self.pending.clone(),
        }
    }
}

impl<R: Ruleset> PartialEq for Game<R> {
    fn eq(&self, other: &Self) -> bool {
        self.config == other.config
            && self.setup == other.setup
            && self.log == other.log
            && self.state == other.state
            && self.pending == other.pending
    }
}

impl<R: Ruleset> fmt::Debug for Game<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Game")
            .field("ruleset", &R::ID)
            .field("state", &self.state)
            .field("pending", &self.pending)
            .field("log", &self.log)
            .finish_non_exhaustive()
    }
}
