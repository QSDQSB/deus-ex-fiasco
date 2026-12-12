//! Executions: rules GEN-EXEC-* in
//! `specs/ruleset-registry/rules/general/executions-and-exile.yaml`.
//!
//! Being about to die, an execution, its announcement and the end of the day
//! are separate events here. A death the execution causes is
//! `DeathEvent::Died` (GEN-EXEC-KILLS). Exile has no words yet: Travellers are
//! outside Phase 1.

use super::common::PlayerId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum ExecutionEvent {
    /// `player`'s nomination got `votes`, enough to be executed and more than
    /// any other today (GEN-EXEC-ABOUT-TO-DIE). Not an execution.
    AboutToDie { player: PlayerId, votes: u32 },
    /// `player` is no longer about to die: another nominee got more votes
    /// (GEN-EXEC-ABOUT-TO-DIE) or tied them (GEN-EXEC-TIE).
    NoLongerAboutToDie { player: PlayerId },
    /// `player` was executed (GEN-EXEC-AT-CLOSE, or a character's ability).
    /// The execution, not a death.
    Executed { player: PlayerId },
    /// The players were told that the executed `player` died, or that they were
    /// executed and did not die (GEN-EXEC-ANNOUNCED). For an executed player
    /// who died, this is the announcement of the death.
    ExecutionAnnounced { player: PlayerId, died: bool },
    /// Day `day` ended (GEN-EXEC-ENDS-DAY). Not dusk.
    DayEnded { day: u32 },
}
