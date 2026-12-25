//! The Innkeeper: rules BMR-INNKEEPER-* in
//! `specs/ruleset-registry/rules/bmr/innkeeper.yaml`.
//!
//! The choice, the protection it gives, the drunkenness of one chosen player
//! and the end of each are separate events. A kill the protection stops is
//! still recorded as the attacker's attempt; what the protection removes is
//! the death. While the Innkeeper is drunk or poisoned, their protection and
//! drunkenness stop without ending (BMR-INNKEEPER-LOSES-ABILITY): that shows
//! in the view's `protected` and `drunk`, and only the end of an effect is an
//! event here.

use super::general::PlayerId;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum InnkeeperEvent {
    /// The Innkeeper's player chose the two `players` (BMR-INNKEEPER-CHOICE).
    /// Recorded whether or not the choice has an effect.
    InnkeeperChose {
        innkeeper: PlayerId,
        players: Vec<PlayerId>,
    },
    /// `player` cannot die tonight by the Innkeeper's choice
    /// (BMR-INNKEEPER-PROTECTS).
    ProtectedByInnkeeper {
        player: PlayerId,
        innkeeper: PlayerId,
    },
    /// `player`, one of the two chosen, became drunk by the Innkeeper's
    /// ability, as the Storyteller chose (BMR-INNKEEPER-DRUNK).
    DrunkByInnkeeper {
        player: PlayerId,
        innkeeper: PlayerId,
    },
    /// `player`'s protection by the Innkeeper ended
    /// (BMR-INNKEEPER-PROTECTION-ENDS).
    InnkeeperProtectionEnded {
        player: PlayerId,
        reason: InnkeeperProtectionEndReason,
    },
    /// `player`, made drunk by the Innkeeper, became sober
    /// (BMR-INNKEEPER-DRUNK-ENDS).
    InnkeeperDrunkEnded {
        player: PlayerId,
        reason: InnkeeperDrunkEndReason,
    },
}

/// Why a protection by the Innkeeper ended (BMR-INNKEEPER-PROTECTION-ENDS).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InnkeeperProtectionEndReason {
    Dawn,
    InnkeeperDied,
    /// The Innkeeper is no longer in play. Distinct from dying: a dead
    /// Innkeeper is still in play.
    InnkeeperLeftPlay,
}

/// Why a drunkenness caused by the Innkeeper ended
/// (BMR-INNKEEPER-DRUNK-ENDS).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InnkeeperDrunkEndReason {
    Dusk,
    InnkeeperDied,
    /// The Innkeeper is no longer in play. Distinct from dying: a dead
    /// Innkeeper is still in play.
    InnkeeperLeftPlay,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum InnkeeperPrompt {
    /// Record which two players the Innkeeper's player chose. `options` are
    /// the players who may be chosen. A drunk or poisoned Innkeeper is asked
    /// the same way.
    InnkeeperChooses {
        innkeeper: PlayerId,
        options: Vec<PlayerId>,
    },
    /// A `StorytellerDecision`: choose which of the two `players` the
    /// Innkeeper protected becomes drunk (BMR-INNKEEPER-DRUNK).
    ChooseInnkeeperDrunk {
        innkeeper: PlayerId,
        players: Vec<PlayerId>,
    },
    /// A `StorytellerDecision`: one action of `attacker`'s ability attacks
    /// every player in `targets`, the Innkeeper `innkeeper` and a player the
    /// Innkeeper protects tonight among them; choose the order in which those
    /// attacks resolve, one after another (BMR-INNKEEPER-DIES-WITH-PROTECTED).
    OrderAttacksOnInnkeeperAndProtected {
        attacker: PlayerId,
        innkeeper: PlayerId,
        targets: Vec<PlayerId>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum InnkeeperAnswer {
    /// Two different players.
    InnkeeperChose { players: Vec<PlayerId> },
    /// One of the prompt's two `players`.
    InnkeeperDrunkChosen { player: PlayerId },
    /// The prompt's `targets`, each once, in the order their attacks resolve:
    /// the first resolves first.
    AttacksOrdered { targets: Vec<PlayerId> },
}
