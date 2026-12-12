//! The Monk: rules TB-MONK-* in `specs/ruleset-registry/rules/tb/monk.yaml`.
//!
//! The protection is a state of the protected player. A Demon's attack it
//! stops is still recorded as an attack; what the protection removes is the
//! death.

use super::common::PlayerId;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum MonkEvent {
    /// The Monk's player chose `target` (TB-MONK-CHOICE). Recorded whether or
    /// not the choice has an effect.
    MonkChose { monk: PlayerId, target: PlayerId },
    /// `player` became safe from the Demon by the Monk's choice
    /// (TB-MONK-PROTECTS).
    ProtectedByMonk { player: PlayerId, monk: PlayerId },
    /// `player`'s protection by the Monk ended (TB-MONK-ENDS).
    ProtectionEnded {
        player: PlayerId,
        reason: ProtectionEndReason,
    },
}

/// Why a protection by the Monk ended (TB-MONK-ENDS).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProtectionEndReason {
    Dawn,
    MonkDied,
    /// The Monk is no longer in play. Distinct from dying: a dead Monk is
    /// still in play.
    MonkLeftPlay,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum MonkPrompt {
    /// Record which player the Monk's player chose. `options` are the legal
    /// targets, never the Monk. A drunk or poisoned Monk is asked the same way.
    MonkChooses {
        monk: PlayerId,
        options: Vec<PlayerId>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum MonkAnswer {
    MonkChose { target: PlayerId },
}
