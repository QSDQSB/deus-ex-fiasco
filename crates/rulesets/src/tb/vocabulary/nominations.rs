//! Nominations: rules GEN-NOM-* in
//! `specs/ruleset-registry/rules/general/nominations.yaml`.
//!
//! A nomination decides nothing by itself: the vote on it is the rules of
//! voting, and being about to die and an execution are `executions.rs`.

use super::common::PlayerId;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum NominationEvent {
    /// The Storyteller called for nominations on day `day` (GEN-NOM-OPEN).
    NominationsOpened { day: u32 },
    /// `nominator` nominated `nominee`, and the Storyteller echoed it
    /// (GEN-NOM-NOMINATION). They may be the same player (GEN-NOM-SELF).
    Nominated {
        nominator: PlayerId,
        nominee: PlayerId,
    },
    /// The Storyteller closed nominations for day `day` (GEN-NOM-CLOSE).
    NominationsClosed { day: u32 },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum NominationPrompt {
    /// A `PhaseControl` decision: say when nominations open on day `day`
    /// (GEN-NOM-OPEN).
    OpenNominations { day: u32 },
    /// A `PhaseControl` decision: say when nominations close on day `day`, or
    /// record a nomination made before then (GEN-NOM-CLOSE). One question with
    /// two kinds of answer (D71): `Nominated`, or `CloseNominations`; a
    /// Slayer shot may answer it too (D81). Asked
    /// only while nominations are open and no vote is under way, as only one
    /// nomination is open at a time; asked again, with fresh options, once a
    /// nomination's vote has ended. `nominators` are the players who may
    /// nominate now, `nominees` those who may be nominated now.
    NominationsOpen {
        day: u32,
        nominators: Vec<PlayerId>,
        nominees: Vec<PlayerId>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum NominationAnswer {
    OpenNominations,
    Nominated {
        nominator: PlayerId,
        nominee: PlayerId,
    },
    CloseNominations,
}
