//! The Zombuul: rules BMR-ZOMBUUL-* in
//! `specs/ruleset-registry/rules/bmr/zombuul.yaml`.
//!
//! The Zombuul's choice is the Demon's attack, an attempted kill; a death it
//! causes is [`DeathEvent::Died`](super::DeathEvent::Died). The Zombuul's first
//! death is not a death: it is [`ZombuulEvent::AppearedToDie`], after which the
//! Zombuul is actually alive and their life token on the Town Square shows a
//! death (the view's `life` and `shown`). Its announcement is the same as a death's
//! (`DeathEvent::DeathAnnounced`, or `ExecutionEvent::ExecutionAnnounced` with
//! `died: true`). A death for real is `DeathEvent::Died`. What a Zombuul who
//! only looks dead registers as while drunk or poisoned is not ruled
//! (BMR-ZOMBUUL-DEAD-LOOKING-DRUNK-REGISTRATION) and has no words.

use super::general::PlayerId;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum ZombuulEvent {
    /// At the Zombuul's place, a player had died during the day just ended, so
    /// the Zombuul `zombuul` is not woken and attacks nobody
    /// (BMR-ZOMBUUL-WAKES-ONLY-IF-NO-DEATH-TODAY).
    ZombuulNotWoken { zombuul: PlayerId },
    /// The Zombuul's player chose `target`: the Demon's attack
    /// (BMR-ZOMBUUL-CHOICE). Recorded whether or not anyone dies of it.
    ZombuulAttacked { zombuul: PlayerId, target: PlayerId },
    /// The Zombuul `player` would have died for the first time: an apparent
    /// death, announced as a death, while they stay actually alive
    /// (BMR-ZOMBUUL-FIRST-DEATH-LIVES). Not a death.
    AppearedToDie { player: PlayerId },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum ZombuulPrompt {
    /// Record which player the Zombuul's player attacked. `options` are the
    /// players who may be chosen. A drunk or poisoned Zombuul is asked the
    /// same way.
    ZombuulChooses {
        zombuul: PlayerId,
        options: Vec<PlayerId>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum ZombuulAnswer {
    ZombuulAttacked { target: PlayerId },
}
