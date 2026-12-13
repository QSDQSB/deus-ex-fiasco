//! The Drunk: rules TB-DRUNK-* in
//! `specs/ruleset-registry/rules/tb/drunk.yaml`.
//!
//! The Drunk's player has a character, the Drunk, and a Townsfolk they think
//! they are. The Drunk wakes and is asked with the prompts of that Townsfolk
//! (TB-DRUNK-ACTS-AS-TOWNSFOLK), so the Drunk has no prompt or answer of its own.
//! Nor an event: telling the Drunk they have become another Townsfolk is the
//! character override that changes only what they think they are
//! (GEN-OVERRIDE-SET-CHARACTER, TB-DRUNK-BELIEF-SCOPE, D101).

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
