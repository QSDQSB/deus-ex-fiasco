//! How abilities work and when they stop working: rules GEN-ABILITY-* in
//! `specs/ruleset-registry/rules/general/how-abilities-work-and-when-they-stop-working.yaml`.
//!
//! An ability malfunctioning and an ability being lost are different events,
//! and neither is here: a player made drunk or poisoned is the acting
//! character's event (`PoisonerEvent::PoisonedByPoisoner`), and an ability is
//! lost by a death (`DeathEvent::Died`) or a change of character (the changing
//! character's event, such as `ImpEvent::BecameTheImp`). These words cover only
//! the Storyteller's choice of when a death-triggered ability is resolved, and
//! the Storyteller's order of the first-night information abilities that act
//! at 信息类角色行动开始 on a later night.
//!
//! 信息类角色行动开始 ("information characters begin to act") is a place in
//! every night's order but the first's (zh-wiki-night-order, 其他夜晚; English
//! inferred in en-inferred-night-order,
//! night-order.other-nights.information-abilities-start). In Trouble Brewing it
//! comes after the Ravenkeeper's place and just before the Empath's. A player
//! made by override the Washerwoman, Librarian, Investigator or Chef, or the
//! Drunk thinking they are one, during a day, or during a night other than the
//! first before that place has passed, has that ability act that night at that
//! place, with the character's own prompts and events, as on night 1
//! (GEN-ABILITY-NEW-CHARACTER-INFORMATION-PLACE,
//! D-rule-first-night-ability-at-information-place). The place has passed once
//! a decision of the ability of a character after it in the other nights' order
//! has been answered, a registration for it included; a decision pending but
//! unanswered does not count. A dead player is not woken there
//! (GEN-DEATH-NOT-WOKEN). The ability acts there on that night only.
//!
//! At that place, in order: when two or more such players are still to act and
//! no order covers them all, `AbilityPrompt::OrderInformationAbilities`, then
//! `AbilityEvent::InformationAbilitiesOrdered`; then each player's ability in
//! that order (for the Chef: `ChefPrompt::ChefLearns`, then
//! `ChefEvent::ChefShown`, and so on). With one still to act, it acts with no
//! question. Then the Empath's place.

use super::common::{CharacterId, PlayerId};
use alloc::vec::Vec;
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
    /// The Storyteller decided the order in which the players in `order`, each
    /// with a first-night information ability gained during the game, act at
    /// 信息类角色行动开始 on night `night`, first to act first
    /// (GEN-ABILITY-NEW-CHARACTER-INFORMATION-PLACE-ORDER). The decision, not
    /// the abilities' use: each then acts with its own prompts and events.
    InformationAbilitiesOrdered { night: u32, order: Vec<PlayerId> },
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
    /// A `StorytellerDecision`, at 信息类角色行动开始 on night `night` (never
    /// the first): `players`, two or more, in seat order, each made by override
    /// a character whose information ability works only on the first night (or
    /// the Drunk thinking they are one), are still to act here tonight
    /// (GEN-ABILITY-NEW-CHARACTER-INFORMATION-PLACE); choose the order they act
    /// in (GEN-ABILITY-NEW-CHARACTER-INFORMATION-PLACE-ORDER). Asked before the
    /// first of them acts. Not asked when one alone is still to act. Asked
    /// again, among those still to act, when an override adds a player to
    /// them that the order given tonight does not cover.
    OrderInformationAbilities { night: u32, players: Vec<PlayerId> },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum AbilityAnswer {
    DeathTriggerTimingChosen {
        timing: DeathTriggerTiming,
    },
    /// Answers `OrderInformationAbilities`: every player of the prompt exactly
    /// once, first to act first; any other list is refused.
    InformationAbilitiesOrdered {
        order: Vec<PlayerId>,
    },
}
