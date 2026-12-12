//! The Slayer: rules TB-SLAYER-* in
//! `specs/ruleset-registry/rules/tb/slayer.yaml`.
//!
//! The Slayer acts by day, when the player chooses to, so nothing prompts for
//! it: [`SlayerAnswer::SlayerShot`] is recorded during the day, by whoever
//! publicly claims the Slayer's ability, as an answer to whichever day
//! decision is pending (`OpenNominations`, `NominationsOpen`, `RecordVote`,
//! or `CloseEyes` after nominations close without an execution; D81), which
//! is asked again unchanged if the shot changed nothing. A death it causes is
//! [`DeathEvent::Died`](super::DeathEvent::Died), a separate event.

use super::common::PlayerId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum SlayerEvent {
    /// The Slayer, with the ability unspent, publicly chose `target`
    /// (TB-SLAYER-CHOICE). Recorded whether or not anyone dies of it.
    SlayerChose { slayer: PlayerId, target: PlayerId },
    /// The Slayer's ability is spent for the rest of the game
    /// (TB-SLAYER-SPENT). Their character is still the Slayer.
    SlayerAbilitySpent { slayer: PlayerId },
    /// `player`, who has no Slayer ability to use, publicly claimed to use it
    /// on `target`; nothing happens (TB-SLAYER-CLAIM-WITHOUT-ABILITY).
    SlayerClaimWithoutAbility { player: PlayerId, target: PlayerId },
    /// The Storyteller publicly said "Nothing happens" after a Slayer shot
    /// (TB-SLAYER-KILLS-DEMON, TB-SLAYER-CLAIM-WITHOUT-ABILITY).
    NothingHappened,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum SlayerAnswer {
    /// During the day, `player` publicly declared using the Slayer's ability
    /// and chose `target`. `player` need not be the Slayer.
    SlayerShot { player: PlayerId, target: PlayerId },
}
