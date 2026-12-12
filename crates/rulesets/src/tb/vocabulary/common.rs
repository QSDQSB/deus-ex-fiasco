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
/// they may be shown as. Any other player may be marked WRONG.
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
}

/// The Storyteller's ground truth: every player, in seat order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub players: Vec<PlayerView>,
}
