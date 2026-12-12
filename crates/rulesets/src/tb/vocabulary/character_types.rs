//! Character types: rules GEN-TYPE-* in
//! `specs/ruleset-registry/rules/general/character-types.yaml`.
//!
//! A type belongs to a character, not to a player: a player's alignment is
//! [`Alignment`](super::Alignment), which the type sets only at the start
//! (GEN-TYPE-STARTING-ALIGNMENT) and which then changes on its own
//! (GEN-TYPE-KEPT-ON-ALIGNMENT-CHANGE).

use serde::{Deserialize, Serialize};

/// The type of a character (GEN-TYPE-SIX-TYPES), as the script tool's `team`
/// gives it (GEN-TYPE-TB-CHARACTERS).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CharacterType {
    Townsfolk,
    Outsider,
    Minion,
    Demon,
    Traveller,
    Fabled,
}
