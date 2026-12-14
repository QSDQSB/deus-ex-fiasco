//! Types every character of the script uses.

use super::drunk::IsTheDrunk;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// A player at the table, as the setup names them.
pub use clocktower_domain::PlayerId;

/// A character, by its id in the script tool's data (`script-tool-roles`),
/// such as `investigator`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CharacterId(pub String);

/// The game as the Storyteller set it up. The players and their seats are the
/// game config's (`GameConfig::players`); the setup gives each of them their
/// actual character, not what they think they are or what they register as.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setup {
    /// Each player's actual character.
    pub characters: BTreeMap<PlayerId, CharacterId>,
    /// For each player whose character is the Drunk, the Townsfolk they think
    /// they are (TB-DRUNK-SETUP).
    #[serde(default)]
    pub drunk: Vec<IsTheDrunk>,
}

/// What a player learns when told that one of two players is a particular
/// character (TB-WASHERWOMAN-LEARNS, TB-LIBRARIAN-LEARNS,
/// TB-INVESTIGATOR-LEARNS). `marked` is the player the Storyteller marked with
/// the character's reminder (TOWNSFOLK, OUTSIDER or MINION) and `wrong` the one
/// marked WRONG; the player told is shown both and `character`, not which of
/// the two is that character.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OneOfTwo {
    pub marked: PlayerId,
    pub wrong: PlayerId,
    pub character: CharacterId,
}

/// A player the Storyteller may mark in a [`OneOfTwo`], with the characters
/// they may be shown as. Any other player may be marked WRONG, except the
/// player told (TB-INVESTIGATOR-YBD-NOT-IN-PAIR and its Librarian and
/// Washerwoman twins, house rule D108).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OneOfTwoOption {
    pub marked: PlayerId,
    pub characters: Vec<CharacterId>,
}

/// A player's actual alignment. Not what they register as to an ability
/// ([`RegisteredAlignment`](super::RegisteredAlignment)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Alignment {
    Good,
    Evil,
}

/// Whether a player is actually alive or dead.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Life {
    Alive,
    Dead,
}

/// The character a player thinks they are, where it is not their character:
/// the Townsfolk the Drunk thinks they are (TB-DRUNK-SETUP).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PerceivedCharacter(pub CharacterId);

/// One player in the Storyteller's ground truth.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayerView {
    pub player: PlayerId,
    /// Their actual character.
    pub character: CharacterId,
    /// What they think they are, when it is not `character`.
    pub thinks: Option<PerceivedCharacter>,
    pub alignment: Alignment,
    pub life: Life,
    /// The Poisoner whose choice poisoned them, while they are poisoned
    /// (TB-POISONER-POISONS).
    pub poisoned_by: Option<PlayerId>,
    /// The reminder tokens beside them in the Grimoire, in the order of
    /// [`StatusKind`].
    pub statuses: Vec<PlayerStatus>,
    /// Their place, counted from 1, in the first night's order and in every
    /// other night's (GEN-PHASE-NIGHT-ORDER, D26), as the character they wake
    /// as (TB-DRUNK-ACTS-AS-TOWNSFOLK); absent when that character has no
    /// entry. Whether they wake at it tonight is not said here.
    pub first_night: Option<u32>,
    pub other_nights: Option<u32>,
}

/// Where the game stands: `{ kind: Night, number: 2 }`. `Setup` is before the
/// dusk of night 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum PhaseView {
    Setup,
    Night { number: u32 },
    Day { number: u32 },
}

/// A reminder token on a player.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatusKind {
    /// Poisoned by a Poisoner (TB-POISONER-POISONS), or by an override
    /// (GEN-OVERRIDE-SET-POISONED); one token for each cause.
    Poisoned,
    /// Protected by a Monk tonight (TB-MONK-PROTECTS), or by an override
    /// (GEN-OVERRIDE-SET-PROTECTED); one token for each cause.
    Protected,
    /// A Fortune Teller's Red Herring (TB-FORTUNETELLER-RED-HERRING-SETUP).
    RedHerring,
    /// A Butler's Master (TB-BUTLER-MASTER).
    Master,
    /// Their once-per-game ability is spent (TB-VIRGIN-LOSES-ABILITY,
    /// TB-SLAYER-SPENT).
    AbilitySpent,
    /// Dead, with their vote token used (GEN-DEATH-ONE-VOTE).
    DeadVoteUsed,
}

/// One reminder token: `character` is the character whose token it is, the
/// one that caused it (the Poisoner for `Poisoned`), or the player's own for
/// `AbilitySpent` and `DeadVoteUsed`; `by` is the player who caused it. Both
/// are absent for a status set by a manual override (GEN-OVERRIDE-SET-POISONED,
/// GEN-OVERRIDE-SET-PROTECTED).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayerStatus {
    pub kind: StatusKind,
    pub by: Option<PlayerId>,
    pub character: Option<CharacterId>,
}

/// Today's nominee about to die, with their votes (GEN-EXEC-ABOUT-TO-DIE).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Block {
    pub player: PlayerId,
    pub votes: u32,
}

/// Information delivered to `recipient` for `character`'s ability or setup
/// step, during `phase`: `event` is the delivery event as committed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Told {
    pub recipient: PlayerId,
    pub character: CharacterId,
    pub phase: PhaseView,
    pub event: crate::tb::Event,
}

/// A ruling the Storyteller recorded at a stop on `rule`: the `question` it
/// answered and the `ruling` (GEN-ST-KEEP-RULING).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ruling {
    pub rule: String,
    pub question: String,
    pub ruling: String,
}

/// The Storyteller's ground truth: every player, in seat order, and the
/// board around them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub players: Vec<PlayerView>,
    pub phase: PhaseView,
    /// How many players are alive.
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
