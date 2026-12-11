use crate::ruleset::{Ruleset, Step};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use clocktower_domain::{
    Decision, DecisionDraft, DecisionId, Diagnostic, DiagnosticCode, EventDraft, EventEntry,
    GameConfig, Input, LogEntry, Seq, Status,
};
use core::fmt;

/// A log entry in the vocabulary of ruleset `R`.
pub type Entry<R> = LogEntry<<R as Ruleset>::Event, <R as Ruleset>::Prompt, <R as Ruleset>::Answer>;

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
    /// Index of the input that was not accepted, or `None` if setup was refused.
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

    /// The version an input must quote: the length of the log.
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
        let mut work = Work::<R> {
            log: self.log.clone(),
            state: self.state.clone(),
            pending: self.pending.clone(),
            events: Vec::new(),
        };

        if let Some(input) = input {
            let (decision, drafts) = match self.check(&input) {
                Ok(checked) => checked,
                Err(diagnostics) => return self.unchanged(diagnostics),
            };
            let seq = work.next_seq();
            work.log.push(LogEntry::Input { seq, input });
            work.pending.retain(|candidate| candidate.id != decision);
            if let Err(fault) = work.commit(drafts, Some(seq)) {
                return self.unchanged(vec![fault]);
            }
        }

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
            if entry.seq() != index as Seq {
                return Err(vec![Diagnostic::new(
                    DiagnosticCode::InvalidSetup,
                    format!("log entry {index} carries sequence number {}", entry.seq()),
                )]);
            }
            match entry {
                LogEntry::Event(event) => R::apply(&mut game.state, event),
                LogEntry::Decision { decision, .. } => game.pending.push(decision.clone()),
                LogEntry::Input { input, .. } => {
                    game.pending
                        .retain(|candidate| candidate.id != input.decision);
                }
            }
        }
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
                LogEntry::Decision { .. } | LogEntry::Input { .. } => None,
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

    /// A transition that applied nothing, describing where the game rests.
    fn unchanged(&self, diagnostics: Vec<Diagnostic>) -> Transition<R> {
        let (status, outcome) = if !self.pending.is_empty() {
            (Status::Suspended, None)
        } else if let Step::Terminal(outcome) = R::step(&self.state) {
            (Status::Terminal, Some(outcome))
        } else {
            (Status::Blocked, None)
        };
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

/// Re-execute recorded inputs from the initial state. Stops at the first input
/// that is not accepted.
pub fn replay<R: Ruleset>(
    config: GameConfig,
    setup: R::Setup,
    inputs: impl IntoIterator<Item = Input<R::Answer>>,
) -> Result<Transition<R>, ReplayFailure> {
    let game = Game::<R>::create(config, setup).map_err(|diagnostics| ReplayFailure {
        at: None,
        diagnostics,
    })?;
    let mut transition = game.advance(None);
    for (index, input) in inputs.into_iter().enumerate() {
        transition = transition.game.advance(Some(input));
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
    state: R::State,
    pending: Vec<Decision<R::Prompt>>,
    events: Vec<EventEntry<R::Event>>,
}

impl<R: Ruleset> Work<R> {
    fn next_seq(&self) -> Seq {
        self.log.len() as Seq
    }

    fn commit(
        &mut self,
        drafts: Vec<EventDraft<R::Event>>,
        default_cause: Option<Seq>,
    ) -> Result<(), Diagnostic> {
        for draft in drafts {
            if draft.rules.is_empty() {
                return Err(fault(&format!("event {:?} cites no rule", draft.event)));
            }
            let seq = self.next_seq();
            let caused_by = draft.caused_by.or(default_cause);
            if caused_by.is_some_and(|cause| cause >= seq) {
                return Err(fault(&format!(
                    "event {:?} names a cause that is not an earlier entry",
                    draft.event
                )));
            }
            let entry = EventEntry {
                seq,
                rules: draft.rules,
                caused_by,
                event: draft.event,
            };
            R::apply(&mut self.state, &entry);
            self.events.push(entry.clone());
            self.log.push(LogEntry::Event(entry));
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
        self.log.push(LogEntry::Decision { seq, decision });
    }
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
