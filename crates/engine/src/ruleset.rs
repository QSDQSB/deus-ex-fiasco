use alloc::string::String;
use alloc::vec::Vec;
use clocktower_domain::{Decision, DecisionDraft, EventDraft, EventEntry, GameConfig, RuleId};
use core::fmt::Debug;

/// What a ruleset wants to happen next when no human input is outstanding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step<E, P, O> {
    /// Commit these facts and ask again.
    Commit(Vec<EventDraft<E>>),
    /// Stop: only a human can supply what comes next.
    Suspend(Vec<DecisionDraft<P>>),
    /// The game is over. Must keep being returned for the same state.
    Terminal(O),
    /// In scope, but no rule covers this situation. The kernel stops and reports it.
    Unsupported {
        rule: Option<RuleId>,
        message: String,
    },
}

/// The contract between the kernel and a set of rules.
///
/// Every function is a pure function of its arguments. There is no `self`, so
/// a ruleset cannot carry state of its own, and only [`Ruleset::apply`] receives
/// the state mutably, so state is always the fold of the committed events and
/// can be rebuilt from the log alone.
pub trait Ruleset {
    const ID: &'static str;
    const VERSION: &'static str;

    type Setup: Clone + Debug + PartialEq;
    type State: Clone + Debug + PartialEq;
    type Event: Clone + Debug + PartialEq;
    type Prompt: Clone + Debug + PartialEq;
    type Answer: Clone + Debug + PartialEq;
    type Outcome: Clone + Debug + PartialEq;
    /// The Storyteller's ground-truth snapshot. This, not `State`, is what
    /// fixtures and interfaces read, so internal state can change shape freely.
    type View;

    /// Check setup legality and produce the state before any event.
    fn init(config: &GameConfig, setup: &Self::Setup) -> Result<Self::State, Vec<String>>;

    /// The only place state changes.
    fn apply(state: &mut Self::State, event: &EventEntry<Self::Event>);

    /// Called only while no decision is pending.
    fn step(state: &Self::State) -> Step<Self::Event, Self::Prompt, Self::Outcome>;

    /// The mechanical consequences of answering `decision` with `answer`, or
    /// why that is not a legal answer. An `Err` changes nothing.
    fn answer(
        state: &Self::State,
        decision: &Decision<Self::Prompt>,
        answer: &Self::Answer,
    ) -> Result<Vec<EventDraft<Self::Event>>, String>;

    fn view(state: &Self::State) -> Self::View;
}
