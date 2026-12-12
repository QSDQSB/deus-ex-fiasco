//! How abilities work and when they stop working: rules GEN-ABILITY-* in
//! `specs/ruleset-registry/rules/general/how-abilities-work-and-when-they-stop-working.yaml`.
//!
//! An ability malfunctioning and an ability being lost are different events,
//! and neither is here: a player made drunk or poisoned is the acting
//! character's event (`PoisonerEvent::PoisonedByPoisoner`), and an ability is
//! lost by a death (`DeathEvent::Died`) or a change of character (the changing
//! character's event, such as `ImpEvent::BecameTheImp`). These words cover only
//! the Storyteller's choice of when a death-triggered ability is resolved.

use super::common::{CharacterId, PlayerId};
use serde::{Deserialize, Serialize};

/// When an ability triggered by its character's death at night is resolved
/// (GEN-ABILITY-DEATH-TRIGGER-TIMING).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeathTriggerTiming {
    /// Now, before anything else in the night order.
    AtOnce,
    /// At the character's own place in the night order that night.
    AtNightOrderPlace,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum AbilityEvent {
    /// The Storyteller chose when `player`'s `character` ability, triggered
    /// by their death tonight, is resolved (GEN-ABILITY-DEATH-TRIGGER-TIMING).
    /// The choice, not the ability's use.
    DeathTriggerTimingChosen {
        player: PlayerId,
        character: CharacterId,
        timing: DeathTriggerTiming,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum AbilityPrompt {
    /// A `StorytellerDecision`: `player` died tonight and their `character`
    /// ability triggers on it; choose when it is resolved
    /// (GEN-ABILITY-DEATH-TRIGGER-TIMING). `night_order_place_open` is false
    /// once that place has passed tonight, when `AtOnce` is the only answer.
    ChooseDeathTriggerTiming {
        player: PlayerId,
        character: CharacterId,
        night_order_place_open: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum AbilityAnswer {
    DeathTriggerTimingChosen { timing: DeathTriggerTiming },
}
