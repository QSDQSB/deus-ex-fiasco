//! Shared vocabulary of the mechanical runtime: the records that cross the
//! boundary between the engine, the rulesets and anything that drives a game.
//!
//! Only the protocol-level records live here so far. Player state, abilities
//! and effects (architecture §4) are deliberately absent: their shape is to be
//! derived from the M1 vertical slice, not guessed in advance.
//!
//! Records are generic over what a ruleset defines for itself: its events `E`,
//! the prompts `P` of its decisions and the answers `A` it accepts.
#![no_std]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented,
    clippy::unreachable,
    clippy::indexing_slicing,
    clippy::wildcard_enum_match_arm
)]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use serde::{Deserialize, Serialize};

/// Position of an entry on the game's single timeline.
pub type Seq = u64;

macro_rules! text_id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub String);

        impl $name {
            pub fn new(id: &str) -> Self {
                Self(String::from(id))
            }
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

text_id!(
    /// Id of an entry in the rule registry, such as `SYN-AUTO`.
    RuleId
);
text_id!(PlayerId);

/// Id of a decision: the sequence number of the log entry that issued it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DecisionId(pub Seq);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Player {
    pub id: PlayerId,
    pub seat: u32,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GameConfig {
    pub ruleset: String,
    pub ruleset_version: String,
    pub players: Vec<Player>,
}

/// The kind of human input a decision waits for (architecture §5).
///
/// The sixth input category, corrections and overrides, is not the answer to a
/// decision. A correction is a [`Branch`] (D40), an override a [`ManualOverride`] (D38).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DecisionKind {
    /// A human records what a player did.
    PlayerAction,
    /// The Storyteller selects among permitted alternatives.
    StorytellerDecision,
    /// A human supplies meaning, behaviour or a fact the engine cannot observe.
    HumanAdjudication,
    /// A human signals real-world phase progression.
    PhaseControl,
    /// A human records what was actually communicated or performed offline.
    DeliveryConfirmation,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "role", rename_all = "lowercase")]
pub enum Owner {
    Storyteller,
    Player { player: PlayerId },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
    Storyteller,
    Public,
}

/// A point where the engine has stopped because only a human can supply what
/// comes next. The prompt states the legal answers and carries whatever the
/// rule needs to resume. It is data, never a closure, so a suspended game can
/// be stored.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decision<P> {
    pub id: DecisionId,
    pub kind: DecisionKind,
    pub owner: Owner,
    pub rule: RuleId,
    pub visibility: Visibility,
    pub prompt: P,
}

/// A decision before the kernel has given it an id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionDraft<P> {
    pub kind: DecisionKind,
    pub owner: Owner,
    pub rule: RuleId,
    pub visibility: Visibility,
    pub prompt: P,
}

/// A human input: the answer to one pending decision.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Input<A> {
    pub decision: DecisionId,
    /// The state version the answer was given against. Any other is stale.
    pub state_version: Seq,
    pub answer: A,
}

/// The Storyteller's return to an earlier point of the timeline, to continue
/// from there (D40). What came after that point stays in the log, left.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Branch {
    /// The state version the branch was asked for against. Any other is stale.
    pub state_version: Seq,
    /// The entry after which play continues. It must be a point where the game
    /// rested: the last entry before an input or a branch.
    pub to: Seq,
}

/// The Storyteller's explicit change to the actual state of the game, at any
/// point (D35, D37, D38). `change` is the ruleset's own vocabulary of what may
/// be changed. The events that carry it out cite this entry, not a rule.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ManualOverride<C> {
    /// The state version the override was made against. Any other is stale.
    pub state_version: Seq,
    /// Why the Storyteller made it. Required.
    pub reason: String,
    /// The rules whose outcome it replaced, if any.
    pub replaces: Vec<RuleId>,
    pub change: C,
}

/// A mechanical fact a rule wants committed. It must name the rules that justify it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventDraft<E> {
    pub event: E,
    pub rules: Vec<RuleId>,
    /// The earlier log entry that caused this one, when the rule knows it.
    pub caused_by: Option<Seq>,
}

impl<E> EventDraft<E> {
    pub fn new(event: E, rule: &str) -> Self {
        Self {
            event,
            rules: alloc::vec![RuleId::new(rule)],
            caused_by: None,
        }
    }
}

/// A committed mechanical fact.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventEntry<E> {
    pub seq: Seq,
    pub rules: Vec<RuleId>,
    pub caused_by: Option<Seq>,
    pub event: E,
}

/// One entry of the single ordered timeline: a committed event, an issued
/// decision, an accepted input, a branch back to an earlier point, or a
/// manual override.
///
/// Entries are only ever appended. Each has a parent: a branch's parent is the
/// entry it returns to, any other entry's parent is the entry before it. The
/// active branch is the path from the last entry back to the first; every
/// other entry is left, kept and never rewritten.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum LogEntry<E, P, A, C> {
    Event(EventEntry<E>),
    Decision { seq: Seq, decision: Decision<P> },
    Input { seq: Seq, input: Input<A> },
    Branch { seq: Seq, branch: Branch },
    Override { seq: Seq, manual: ManualOverride<C> },
}

impl<E, P, A, C> LogEntry<E, P, A, C> {
    pub fn seq(&self) -> Seq {
        match self {
            Self::Event(entry) => entry.seq,
            Self::Decision { seq, .. }
            | Self::Input { seq, .. }
            | Self::Branch { seq, .. }
            | Self::Override { seq, .. } => *seq,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DiagnosticCode {
    InvalidSetup,
    InvalidInput,
    StaleInput,
    UnknownDecision,
    /// The situation is in scope but no rule handles it. The engine stops instead of guessing.
    Unsupported,
    /// Automatic resolution did not settle; surfaced instead of looping or inventing a fixed point.
    StepLimit,
    /// A ruleset broke the kernel contract. This is a defect in the code, not a game situation.
    RulesetFault,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
    pub code: DiagnosticCode,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<RuleId>,
}

impl Diagnostic {
    pub fn new(code: DiagnosticCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            rule: None,
        }
    }
}

/// Where a game rests after a transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Status {
    /// Waiting on at least one pending decision.
    Suspended,
    Terminal,
    /// Stopped without a decision to answer; the diagnostics say why.
    Blocked,
}

/// Rule registry statuses (architecture §6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RuleStatus {
    Unimplemented,
    ImplementedUnverified,
    VerifiedAgainstCases,
    UnresolvedRuling,
}

/// Fixture results (architecture §11). `Unsupported` and `Untested` are never passes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FixtureResult {
    Pass,
    Fail,
    Unsupported,
    Untested,
}
