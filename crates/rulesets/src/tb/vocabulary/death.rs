//! Death, and what a dead player can and cannot do: rules GEN-DEATH-* in
//! `specs/ruleset-registry/rules/general/death-and-what-a-dead-player-can-and-cannot-do.yaml`.
//!
//! An attempt to kill is the acting character's event, and an execution is the
//! rule of executions; neither is a death. A death, a dead player's last vote
//! and a death's announcement are three separate events here.

use super::common::PlayerId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum DeathEvent {
    /// `player` died and is now dead, with one vote token (GEN-DEATH-DIES).
    /// The actual death, not an attempt to kill, an execution or its
    /// announcement.
    Died { player: PlayerId },
    /// The dead `player` voted and removed their vote token (GEN-DEATH-ONE-VOTE).
    VoteTokenRemoved { player: PlayerId },
    /// The players were told that `player` died (GEN-DEATH-ANNOUNCED-NOT-HOW).
    /// It names who died, never how, and never their character
    /// (GEN-DEATH-CHARACTER-NOT-REVEALED).
    DeathAnnounced { player: PlayerId },
}
