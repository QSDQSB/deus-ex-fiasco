//! Phases of a day and a night: rules GEN-PHASE-* in
//! `specs/ruleset-registry/rules/general/phases-of-a-day-and-a-night.yaml`.
//!
//! Night N begins at dusk and ends at dawn; day N follows it and ends with
//! `executions::ExecutionEvent::DayEnded`. Dusk, dawn and the end of a day are
//! separate events. Nights and days are numbered from 1.

use super::common::{CharacterId, PlayerId};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum PhaseEvent {
    /// Night `night` began: the players have closed their eyes (GEN-PHASE-DUSK).
    /// Effects that last "until dusk" end here.
    Dusk { night: u32 },
    /// Night `night` ended (GEN-PHASE-DAWN); day `night` begins just after.
    Dawn { night: u32 },
    /// The players were told that nobody died during night `night`
    /// (GEN-PHASE-DAWN-NOBODY-DIED). Deaths are announced with
    /// `DeathEvent::DeathAnnounced` (GEN-PHASE-DAWN-ANNOUNCE).
    NobodyDiedAnnounced { night: u32 },
    /// The Storyteller confirmed that the Minions were shown `minions` and
    /// `demon` (GEN-PHASE-MINION-INFO). Information delivered.
    MinionInfoShown {
        minions: Vec<PlayerId>,
        demon: PlayerId,
    },
    /// The Storyteller confirmed that the Demon `demon` was shown `minions` and
    /// the three characters `bluffs` (GEN-PHASE-DEMON-INFO). Information
    /// delivered.
    DemonInfoShown {
        demon: PlayerId,
        minions: Vec<PlayerId>,
        bluffs: Vec<CharacterId>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum PhasePrompt {
    /// A `PhaseControl` decision: say when the players have closed their eyes
    /// for night `night` (GEN-PHASE-DUSK).
    CloseEyes { night: u32 },
    /// A `DeliveryConfirmation`: confirm the Minions were shown who the Minions
    /// and the Demon are (GEN-PHASE-MINION-INFO).
    ShowMinionInfo {
        minions: Vec<PlayerId>,
        demon: PlayerId,
    },
    /// A `StorytellerDecision`: choose the three characters to show the Demon,
    /// and confirm the Demon was shown them and `minions`
    /// (GEN-PHASE-DEMON-INFO). `options` are the good characters of the script
    /// not in play.
    ShowDemonInfo {
        demon: PlayerId,
        minions: Vec<PlayerId>,
        options: Vec<CharacterId>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum PhaseAnswer {
    /// The players have closed their eyes.
    EyesClosed,
    MinionInfoShown,
    /// The three characters shown, each one of the prompt's `options`.
    DemonInfoShown {
        bluffs: Vec<CharacterId>,
    },
}
