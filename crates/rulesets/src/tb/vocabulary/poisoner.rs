//! The Poisoner: rules TB-POISONER-* in
//! `specs/ruleset-registry/rules/tb/poisoner.yaml`.

use super::common::PlayerId;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum PoisonerEvent {
    /// The Poisoner's player chose `target` (TB-POISONER-CHOICE). Recorded
    /// whether or not the choice has an effect.
    PoisonerChose {
        poisoner: PlayerId,
        target: PlayerId,
    },
    /// `player` became poisoned by the Poisoner's choice (TB-POISONER-POISONS).
    PoisonedByPoisoner {
        player: PlayerId,
        poisoner: PlayerId,
    },
    /// `player`, poisoned by the Poisoner, became healthy (TB-POISONER-ENDS).
    PoisonEnded {
        player: PlayerId,
        reason: PoisonEndReason,
    },
}

/// Why a poisoning by the Poisoner ended (TB-POISONER-ENDS).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PoisonEndReason {
    Dusk,
    PoisonerDied,
    /// The Poisoner is no longer in play, for example after becoming the Imp.
    /// Distinct from dying: a dead Poisoner is still in play.
    PoisonerLeftPlay,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum PoisonerPrompt {
    /// Record which player the Poisoner's player chose. `options` are the legal
    /// targets. A drunk or poisoned Poisoner is asked the same way.
    PoisonerChooses {
        poisoner: PlayerId,
        options: Vec<PlayerId>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum PoisonerAnswer {
    PoisonerChose { target: PlayerId },
}
