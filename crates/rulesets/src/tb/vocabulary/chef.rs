//! The Chef: rules TB-CHEF-* in `specs/ruleset-registry/rules/tb/chef.yaml`.
//!
//! What alignment a player registers as to the Chef is asked with the
//! registering character's own prompts (such as the Spy's), once per player per
//! reading unless the players were told beforehand
//! (TB-CHEF-ONE-ALIGNMENT-PER-READING).

use super::common::PlayerId;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum ChefEvent {
    /// The Storyteller showed the Chef `number` (TB-CHEF-PAIRS). Information
    /// delivered, as the Storyteller confirmed it.
    ChefShown { chef: PlayerId, number: u8 },
    /// The Storyteller stated whether the players were told beforehand that a
    /// player may register differently in each pair
    /// (TB-CHEF-PER-PAIR-IF-TOLD-BEFOREHAND).
    ChefToldBeforehand { chef: PlayerId, told: bool },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum ChefPrompt {
    /// State whether the players were told beforehand that a player may
    /// register differently in each pair. Asked when a player who may register
    /// falsely sits between two players who are evil to the Chef.
    ChefToldBeforehand { chef: PlayerId },
    /// Confirm the number shown to the Chef. `options` are the numbers the
    /// rules allow the Storyteller to show, one when only the true count is
    /// legal.
    ChefLearns { chef: PlayerId, options: Vec<u8> },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum ChefAnswer {
    ChefToldBeforehand { told: bool },
    ChefShown { number: u8 },
}
