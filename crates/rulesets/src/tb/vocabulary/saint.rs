//! The Saint: rules TB-SAINT-* in
//! `specs/ruleset-registry/rules/tb/saint.yaml`.
//!
//! The Saint's ability adds one event, the loss. The execution, the death and
//! the win it causes are the general rules' (`ExecutionEvent::Executed`,
//! `DeathEvent::Died`, `GameEndEvent::GameWon`). A death other than by
//! execution adds nothing (TB-SAINT-OTHER-DEATH-CONTINUES).

use super::common::PlayerId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum SaintEvent {
    /// `saint` died by execution, so the team of the Saint's actual alignment
    /// loses and the game ends (TB-SAINT-EXECUTED-TEAM-LOSES).
    SaintTeamLost { saint: PlayerId },
}
