//! The Butler: rules TB-BUTLER-* in
//! `specs/ruleset-registry/rules/tb/butler.yaml`.
//!
//! The Butler's choice, the Master it makes and the end of that Master are
//! separate events. The restriction on the Butler's vote is the Butler's
//! player's own and adds no words: the vote is the general rules'
//! (`VotePrompt::RecordVote`, `VoteEvent::VoteTallied`).

use super::common::PlayerId;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum ButlerEvent {
    /// The Butler's player chose `target` (TB-BUTLER-CHOICE). Recorded whether
    /// or not the choice has an effect.
    ButlerChose { butler: PlayerId, target: PlayerId },
    /// `master` became the Butler's Master for the following day
    /// (TB-BUTLER-MASTER).
    MasterChosen { master: PlayerId, butler: PlayerId },
    /// `master` is no longer the Butler's Master (TB-BUTLER-MASTER-ENDS).
    MasterEnded {
        master: PlayerId,
        butler: PlayerId,
        reason: MasterEndReason,
    },
}

/// Why a Butler's Master ended (TB-BUTLER-MASTER-ENDS).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MasterEndReason {
    Dusk,
    ButlerDied,
    /// The Butler is no longer in play. Distinct from dying: a dead Butler is
    /// still in play.
    ButlerLeftPlay,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum ButlerPrompt {
    /// Record which player the Butler's player chose. `options` are the legal
    /// targets, never the Butler. A drunk or poisoned Butler is asked the same
    /// way.
    ButlerChooses {
        butler: PlayerId,
        options: Vec<PlayerId>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum ButlerAnswer {
    ButlerChose { target: PlayerId },
}
