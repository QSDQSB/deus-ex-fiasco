//! Types every character of Bad Moon Rising uses: the setup, the view and the
//! Grimoire's reminders. The words of the general rules are `general.rs`.

use super::general::{Alignment, Block, CharacterId, Life, PhaseView, PlayerId, Ruling};
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// The game as the Storyteller set it up. The players and their seats are the
/// game config's (`GameConfig::players`); the setup gives each of them their
/// actual character, not what they think they are or what they register as.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setup {
    /// Each player's actual character.
    pub characters: BTreeMap<PlayerId, CharacterId>,
}

/// A reminder token on a player in the Grimoire. A reminder can outlast the
/// effect it marks: the Pukka's victim keeps the Pukka's POISONED reminder
/// while the Pukka is drunk or poisoned, though they are not poisoned then
/// (BMR-PUKKA-DRUNK-SUSPENDS). Whether an effect is in force is the
/// [`PlayerView`]'s `poisoned`, `drunk` and `protected`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatusKind {
    /// Poisoned by the Pukka's choice (BMR-PUKKA-POISONS), or by an override
    /// (GEN-OVERRIDE-SET-POISONED); one token for each cause.
    Poisoned,
    /// Made drunk by the Innkeeper (BMR-INNKEEPER-DRUNK).
    Drunk,
    /// Cannot die tonight by the Innkeeper's choice (BMR-INNKEEPER-PROTECTS),
    /// or protected by an override (GEN-OVERRIDE-SET-PROTECTED); one token for
    /// each cause.
    Protected,
    /// Their once-per-game ability is spent (BMR-FOOL-SPENT).
    AbilitySpent,
    /// Dead, or registering as dead, with their vote token used
    /// (GEN-DEATH-ONE-VOTE).
    DeadVoteUsed,
}

/// One reminder token: `character` is the character whose token it is, the
/// one that caused it (the Pukka for `Poisoned`), or the player's own for
/// `AbilitySpent` and `DeadVoteUsed`; `by` is the player who caused it. Both
/// are absent for a status set by a manual override.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayerStatus {
    pub kind: StatusKind,
    pub by: Option<PlayerId>,
    pub character: Option<CharacterId>,
}

/// One player in the Storyteller's ground truth.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayerView {
    pub player: PlayerId,
    /// Their actual character.
    pub character: CharacterId,
    pub alignment: Alignment,
    /// Whether they are actually alive or dead.
    pub life: Life,
    /// Their life token on the Town Square: what the players are shown.
    /// Differs from `life` only for a Zombuul who only looks dead
    /// (BMR-ZOMBUUL-FIRST-DEATH-LIVES): `life` Alive, `shown` Dead. Not what
    /// they register as to the rules or to an ability.
    pub shown: TownSquareLife,
    /// Whether they are drunk now, from any cause in force.
    pub drunk: bool,
    /// Whether they are poisoned now, from any cause in force.
    pub poisoned: bool,
    /// Whether a protection is in force on them now that stops them dying by
    /// any cause (BMR-INNKEEPER-PROTECTS). Unlike Trouble Brewing's Monk,
    /// whose protection is from the Demon only.
    pub protected: bool,
    /// The reminder tokens beside them in the Grimoire, in the order of
    /// [`StatusKind`].
    pub statuses: Vec<PlayerStatus>,
}

/// A player's life token on the Town Square, as the players see it: alive, or
/// flipped to show a death. Not their actual life ([`Life`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TownSquareLife {
    Alive,
    Dead,
}

/// Information delivered to `recipient` for `character`'s ability or setup
/// step, during `phase`: `event` is the delivery event as committed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Told {
    pub recipient: PlayerId,
    pub character: CharacterId,
    pub phase: PhaseView,
    pub event: crate::bmr::Event,
}

/// The Storyteller's ground truth: every player, in seat order, and the
/// board around them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub players: Vec<PlayerView>,
    pub phase: PhaseView,
    /// How many players are actually alive.
    pub alive: u32,
    /// Half the alive players, rounded up, as `VoteTallied.needed` counts it.
    pub votes_needed: u32,
    /// By day, the nominee about to die, if any.
    pub block: Option<Block>,
    /// Every piece of information delivered so far, in order.
    pub told: Vec<Told>,
    /// Every ruling recorded so far, in order (GEN-ST-KEEP-RULING).
    pub rulings: Vec<Ruling>,
}
