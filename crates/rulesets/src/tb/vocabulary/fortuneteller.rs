//! The Fortune Teller: rules TB-FORTUNETELLER-* in
//! `specs/ruleset-registry/rules/tb/fortuneteller.yaml`.

use super::common::PlayerId;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// What the Fortune Teller is shown: a nod or a shake of the head
/// (TB-FORTUNETELLER-LEARNS).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FortuneTellerResult {
    Yes,
    No,
}

/// Why a player stopped being the Fortune Teller's Red Herring.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RedHerringEndReason {
    /// The Red Herring turned evil (TB-FORTUNETELLER-RED-HERRING-TURNS-EVIL).
    TurnedEvil,
    /// The Fortune Teller died (TB-FORTUNETELLER-RED-HERRING-ENDS).
    FortuneTellerDied,
    /// The Fortune Teller left play (TB-FORTUNETELLER-RED-HERRING-ENDS).
    /// Distinct from dying: a dead Fortune Teller is still in play.
    FortuneTellerLeftPlay,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum FortuneTellerEvent {
    /// `player` became the Red Herring of `fortune_teller`, at setup
    /// (TB-FORTUNETELLER-RED-HERRING-SETUP) or after the previous one turned
    /// evil (TB-FORTUNETELLER-RED-HERRING-TURNS-EVIL).
    RedHerringChosen {
        fortune_teller: PlayerId,
        player: PlayerId,
    },
    /// `player` is no longer the Red Herring of `fortune_teller`.
    RedHerringEnded {
        fortune_teller: PlayerId,
        player: PlayerId,
        reason: RedHerringEndReason,
    },
    /// After the Red Herring of `fortune_teller` turned evil, no player was
    /// left who could be chosen as the new one, so `fortune_teller` has no
    /// Red Herring from then on, and no new one is asked for
    /// (TB-FORTUNETELLER-RED-HERRING-RECHOICE-OPTIONS,
    /// D-rule-red-herring-rechoice-as-setup).
    NoRedHerringLeft { fortune_teller: PlayerId },
    /// The Fortune Teller's player chose `players` (TB-FORTUNETELLER-CHOICE).
    /// Recorded whether or not the choice has an effect.
    FortuneTellerChose {
        fortune_teller: PlayerId,
        players: [PlayerId; 2],
    },
    /// The Storyteller showed the Fortune Teller `result`
    /// (TB-FORTUNETELLER-LEARNS). Information delivered, as the Storyteller
    /// confirmed it.
    FortuneTellerShown {
        fortune_teller: PlayerId,
        result: FortuneTellerResult,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum FortuneTellerPrompt {
    /// Choose the Red Herring of `fortune_teller`. `options` are the good
    /// players, the Fortune Teller included, and the Spy (D83). When the
    /// previous Red Herring turned evil, the same players other than the
    /// previous Red Herring, alive or dead
    /// (TB-FORTUNETELLER-RED-HERRING-RECHOICE-OPTIONS,
    /// D-rule-red-herring-rechoice-as-setup).
    ChooseRedHerring {
        fortune_teller: PlayerId,
        options: Vec<PlayerId>,
    },
    /// Record which two players the Fortune Teller's player chose. `options`
    /// are the players they may choose from.
    FortuneTellerChooses {
        fortune_teller: PlayerId,
        options: Vec<PlayerId>,
    },
    /// Confirm what the Fortune Teller was shown for `players`. `options` are
    /// the answers the rules allow, one when only the true answer is legal.
    FortuneTellerLearns {
        fortune_teller: PlayerId,
        players: [PlayerId; 2],
        options: Vec<FortuneTellerResult>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum FortuneTellerAnswer {
    RedHerringChosen { player: PlayerId },
    FortuneTellerChose { players: [PlayerId; 2] },
    FortuneTellerShown { result: FortuneTellerResult },
}
