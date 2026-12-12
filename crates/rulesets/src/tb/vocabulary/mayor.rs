//! The Mayor: rules TB-MAYOR-* in `specs/ruleset-registry/rules/tb/mayor.yaml`.
//!
//! The Mayor's win is the Mayor's ability; how a game ends in general is not
//! here. A redirected death is the Storyteller's choice of a substitute; the
//! substitute's death, if any, is [`DeathEvent::Died`](super::DeathEvent::Died).

use super::common::PlayerId;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum MayorEvent {
    /// The Mayor would have died at night and the Storyteller chose
    /// `substitute` to die instead; the Mayor stays alive (TB-MAYOR-REDIRECT).
    /// Whether `substitute` dies is a separate event.
    MayorDeathRedirected {
        mayor: PlayerId,
        substitute: PlayerId,
    },
    /// At dusk the Mayor's win condition was met: the game ends and the
    /// Mayor's team wins (TB-MAYOR-WIN).
    MayorWon { mayor: PlayerId },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum MayorPrompt {
    /// The Mayor would die tonight: choose whether the Mayor dies or another
    /// player dies instead. `options` are the players who may be chosen
    /// instead.
    MayorWouldDie {
        mayor: PlayerId,
        options: Vec<PlayerId>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum MayorAnswer {
    MayorDies,
    SubstituteDies { player: PlayerId },
}
