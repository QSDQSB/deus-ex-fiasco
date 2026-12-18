//! The Fool: rules BMR-FOOL-* in `specs/ruleset-registry/rules/bmr/fool.yaml`.
//!
//! What would have killed the Fool (an attack, an execution) is still its own
//! event; the death that does not happen is [`FoolEvent::FoolSurvived`]; the
//! ability being spent is [`FoolEvent::FoolAbilitySpent`], not a change of
//! character. An execution the Fool survives is announced with
//! `ExecutionEvent::ExecutionAnnounced` and `died: false`. The Fool makes no
//! choice and is asked nothing.

use super::general::PlayerId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum FoolEvent {
    /// The Fool `player` would have died and remains alive, by their own
    /// ability (BMR-FOOL-FIRST-DEATH-PREVENTED). Nothing is told to anyone.
    FoolSurvived { player: PlayerId },
    /// The Fool `player`'s ability is spent (BMR-FOOL-SPENT): the next time
    /// they would die, they die. They are still the Fool.
    FoolAbilitySpent { player: PlayerId },
}
