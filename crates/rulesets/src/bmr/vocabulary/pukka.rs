//! The Pukka: rules BMR-PUKKA-* in
//! `specs/ruleset-registry/rules/bmr/pukka.yaml`.
//!
//! The Pukka's choice is its attack; the poisoning is its effect; on a later
//! night its ability strikes the player it poisoned (an attempt), the death is
//! [`DeathEvent::Died`](super::DeathEvent::Died), and the victim becoming
//! healthy is a later step again. Each is its own event. The player the Pukka
//! last poisoned stays its victim while the Pukka is drunk or poisoned,
//! without being poisoned then (BMR-PUKKA-DRUNK-SUSPENDS): the reminder stays,
//! the view's `poisoned` is false while it is stopped, and its return is
//! [`PukkaEvent::PukkaPoisonResumed`].

use super::general::PlayerId;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum PukkaEvent {
    /// The Pukka's player chose `target`: the Pukka's attack
    /// (BMR-PUKKA-CHOICE). Recorded whether or not it has an effect; it kills
    /// nobody that night.
    PukkaChose { pukka: PlayerId, target: PlayerId },
    /// `player` became poisoned by the Pukka's choice (BMR-PUKKA-POISONS).
    PoisonedByPukka { player: PlayerId, pukka: PlayerId },
    /// The Pukka's ability struck `victim`, the player it poisoned before
    /// tonight's choice (BMR-PUKKA-KILLS): an attempted kill, recorded whether
    /// or not they die of it.
    PukkaKillStruck { pukka: PlayerId, victim: PlayerId },
    /// `player`, the Pukka's victim, is poisoned again because the Pukka is
    /// sober and healthy again (BMR-PUKKA-DRUNK-SUSPENDS).
    PukkaPoisonResumed { player: PlayerId, pukka: PlayerId },
    /// `player`'s poisoning by the Pukka ended: they are healthy, as far as
    /// the Pukka is concerned, and are no longer its victim.
    PukkaPoisonEnded {
        player: PlayerId,
        reason: PukkaPoisonEndReason,
    },
}

/// Why a poisoning by the Pukka ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PukkaPoisonEndReason {
    /// The victim died of it and then became healthy
    /// (BMR-PUKKA-VICTIM-HEALTHY-AFTER-DEATH). Only that poisoning ends: a
    /// victim the Pukka chose again tonight stays poisoned by tonight's
    /// choice, and is its victim for the next night
    /// (BMR-PUKKA-CHOOSES-PREVIOUS-VICTIM).
    DiedOfIt,
    /// At the Pukka's kill the victim was already dead
    /// (BMR-PUKKA-VICTIM-DEAD-OR-UNKILLABLE).
    VictimAlreadyDead,
    /// At the Pukka's kill the victim could not be killed by the Pukka, for
    /// example protected by the Innkeeper (BMR-PUKKA-VICTIM-DEAD-OR-UNKILLABLE,
    /// BMR-PUKKA-INNKEEPER).
    VictimNotKilled,
    PukkaDied,
    /// The Pukka is no longer in play. Distinct from dying: a dead Pukka is
    /// still in play (BMR-PUKKA-ENDS-ON-DEATH-OR-LEAVING).
    PukkaLeftPlay,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum PukkaPrompt {
    /// Record which player the Pukka's player chose. `options` are the players
    /// who may be chosen. A drunk or poisoned Pukka is asked the same way.
    PukkaChooses {
        pukka: PlayerId,
        options: Vec<PlayerId>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum PukkaAnswer {
    PukkaChose { target: PlayerId },
}
