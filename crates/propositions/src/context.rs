//! The semantic context (`specs/phase2/proposition-language.md` §8): the one
//! interface through which the evaluator reads a game. It is read-only and
//! names no ruleset. One context stands for one snapshot of one game, and so
//! for one branch of its history.

use crate::ast::{Alignment, CharacterId, CharacterType, DeterminationId, TimeRef};
use crate::vocabulary::Vocabulary;
use alloc::string::String;
use alloc::vec::Vec;
use clocktower_domain::{PlayerId, Seq};
use serde::{Deserialize, Serialize};

/// The state an evaluation is about: a history and how long its log was. Any
/// later act on the game, a branch or an override included, makes a later
/// state version (D53), and a result does not carry over to it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SnapshotRef {
    pub game: String,
    pub state_version: Seq,
}

/// Where a time reference lands in this snapshot's history (§5.2). A moment is
/// a log entry, never a day or night number alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MomentLookup {
    /// The moment just after this log entry, which is on this snapshot's branch.
    At(Seq),
    /// That moment has not happened in this history.
    NotReached,
    /// The entry exists, on a branch this snapshot is not on.
    NotOnBranch,
    /// More than one moment of this branch fits. The evaluator does not pick.
    Ambiguous,
    /// The context does not hold the history that would answer.
    Unavailable,
}

/// A context's answer about one fact (§5.3). The absence of a fact is said
/// outright, never answered with a default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lookup<T> {
    Known(T),
    /// The context does not hold this fact.
    Unavailable,
    /// The fact depends on a determination the Storyteller has not made;
    /// these are the options.
    Pending(Vec<T>),
    /// There is no such fact: the question does not apply.
    NotApplicable,
}

/// A truth value the Storyteller supplied, with where it came from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExternalFact {
    pub value: bool,
    pub source: String,
}

/// A set of players the Storyteller supplied. Only a group marked complete
/// says anything about a player it does not list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExternalGroup {
    pub members: Vec<PlayerId>,
    #[serde(default)]
    pub non_members: Vec<PlayerId>,
    pub complete: bool,
    pub source: String,
}

/// Read-only access to the facts of one snapshot. No function here can change
/// anything, and none decides a determination.
pub trait SemanticContext {
    fn snapshot(&self) -> SnapshotRef;
    fn vocabulary(&self) -> Vocabulary;
    /// Where `at` lands on this snapshot's branch.
    fn moment(&self, at: TimeRef) -> MomentLookup;

    fn character(&self, player: &PlayerId, moment: Seq) -> Lookup<CharacterId>;
    /// What the player thinks they are. Not their character.
    fn perceived_character(&self, player: &PlayerId, moment: Seq) -> Lookup<CharacterId>;
    fn alignment(&self, player: &PlayerId, moment: Seq) -> Lookup<Alignment>;
    fn alive(&self, player: &PlayerId, moment: Seq) -> Lookup<bool>;
    /// Whether the player appears alive to the table. Not whether they are.
    fn apparently_alive(&self, player: &PlayerId, moment: Seq) -> Lookup<bool>;

    /// What the player registers as, in character, for one determination. A
    /// registration belongs to its determination, so no moment is asked. The
    /// answer is what was settled (`Known`), that a decision is pending
    /// (`Pending`), that nothing was settled yet and may still be
    /// (`Unavailable`), or that the determination settles nothing about this
    /// player in this aspect (`NotApplicable`). It is never the actual value
    /// in place of a registration nobody made (D65, D76).
    fn registered_character(
        &self,
        player: &PlayerId,
        determination: &DeterminationId,
    ) -> Lookup<CharacterId>;
    /// Asked on its own: a player can register as a type without registering
    /// as a particular character.
    fn registered_type(
        &self,
        player: &PlayerId,
        determination: &DeterminationId,
    ) -> Lookup<CharacterType>;
    fn registered_alignment(
        &self,
        player: &PlayerId,
        determination: &DeterminationId,
    ) -> Lookup<Alignment>;

    /// `None` when no fact of that name was supplied, which is not false.
    fn fact(&self, name: &str) -> Option<ExternalFact>;
    /// `None` when no group of that name was supplied.
    fn group(&self, name: &str) -> Option<ExternalGroup>;
}
