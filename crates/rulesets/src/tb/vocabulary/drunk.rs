//! The Drunk: rules TB-DRUNK-* in
//! `specs/ruleset-registry/rules/tb/drunk.yaml`.
//!
//! The Drunk's player has a character, the Drunk, and a Townsfolk they think
//! they are. The Drunk wakes and is asked with the prompts of that Townsfolk
//! (TB-DRUNK-ACTS-AS-TOWNSFOLK), so the Drunk has no prompt or answer of its own.

use super::common::PlayerId;
use alloc::string::String;
use serde::{Deserialize, Serialize};

/// A character, by its id in the script tool's data (`script-tool-roles`),
/// such as `investigator`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CharacterId(pub String);

/// The setup's record of the Drunk (TB-DRUNK-SETUP): `player` drew the
/// Townsfolk token `townsfolk` that went in the bag in place of the Drunk's.
/// Their character is the Drunk; `townsfolk` is only what they think they are.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IsTheDrunk {
    pub player: PlayerId,
    pub townsfolk: CharacterId,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum DrunkEvent {
    /// The Storyteller told the Drunk `player` that they have become the
    /// Townsfolk `townsfolk` (TB-DRUNK-BELIEF-SCOPE). What they think they are
    /// changes; their character is still the Drunk.
    DrunkToldTheyBecame {
        player: PlayerId,
        townsfolk: CharacterId,
    },
}
