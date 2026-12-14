//! The Drunk: rules TB-DRUNK-* in
//! `specs/ruleset-registry/rules/tb/drunk.yaml`.
//!
//! The Drunk's player has a character, the Drunk, and a Townsfolk they think
//! they are. The Drunk wakes and is asked with the prompts of that Townsfolk
//! (TB-DRUNK-ACTS-AS-TOWNSFOLK), so the Drunk has no prompt or answer of its own.
//! Nor an event: the change of what the Drunk thinks they are, when they are
//! told they have become another Townsfolk, has one record, the
//! `CharacterOverridden` of `overrides.rs`, from the Drunk to the Drunk with the
//! new `thinks` (D101). The Storyteller tells them by the character override
//! (GEN-OVERRIDE-SET-CHARACTER, TB-DRUNK-BELIEF-SCOPE), or, where the Drunk's
//! information is their own character, by showing them another Townsfolk with
//! that Townsfolk's answer, such as `RavenkeeperShown`
//! (TB-DRUNK-SELF-SHOWN-OTHER-TOWNSFOLK, D-rule-drunk-shown-any-townsfolk).

use super::common::{CharacterId, PlayerId};
use serde::{Deserialize, Serialize};

/// The setup's record of the Drunk (TB-DRUNK-SETUP): `player` drew the
/// Townsfolk token `townsfolk` that went in the bag in place of the Drunk's.
/// Their character is the Drunk; `townsfolk` is only what they think they are.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IsTheDrunk {
    pub player: PlayerId,
    pub townsfolk: CharacterId,
}
