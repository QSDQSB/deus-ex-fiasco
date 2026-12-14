//! The Ravenkeeper: rules TB-RAVENKEEPER-* in
//! `specs/ruleset-registry/rules/tb/ravenkeeper.yaml`.
//!
//! The Ravenkeeper's death is the general rules' event; these words cover only
//! what the dead Ravenkeeper does when woken that night.

use super::common::{CharacterId, PlayerId};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum RavenkeeperEvent {
    /// The Ravenkeeper's player, woken after dying that night
    /// (TB-RAVENKEEPER-WAKES), chose `target` (TB-RAVENKEEPER-LEARNS).
    /// Recorded whether or not the choice has an effect.
    RavenkeeperChose {
        ravenkeeper: PlayerId,
        target: PlayerId,
    },
    /// The Storyteller showed the Ravenkeeper the character token `character`
    /// for `target` (TB-RAVENKEEPER-LEARNS). Information delivered, as the
    /// Storyteller confirmed it; not necessarily `target`'s actual character.
    RavenkeeperShown {
        ravenkeeper: PlayerId,
        target: PlayerId,
        character: CharacterId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum RavenkeeperPrompt {
    /// Record which player the woken Ravenkeeper's player chose. `options` are
    /// the players they may choose, the dead included.
    RavenkeeperChooses {
        ravenkeeper: PlayerId,
        options: Vec<PlayerId>,
    },
    /// Confirm the character token shown to the Ravenkeeper for `target`.
    /// `options` are the characters the rules allow the Storyteller to show,
    /// one when only the true character is legal. For the Drunk who chose
    /// themself they are the Townsfolk of the script that are not another
    /// player's character (TB-DRUNK-SELF-SHOWN-OTHER-TOWNSFOLK).
    RavenkeeperLearns {
        ravenkeeper: PlayerId,
        target: PlayerId,
        options: Vec<CharacterId>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum RavenkeeperAnswer {
    RavenkeeperChose { target: PlayerId },
    RavenkeeperShown { character: CharacterId },
}
