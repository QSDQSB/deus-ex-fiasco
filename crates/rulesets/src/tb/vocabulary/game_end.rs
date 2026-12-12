//! How the game ends and who wins: rules GEN-END-* in
//! `specs/ruleset-registry/rules/general/how-the-game-ends-and-who-wins.yaml`.
//!
//! A win condition being met, the win (which ends the game), and telling the
//! players are kept apart. A character's own win condition is that
//! character's event (`MayorEvent::MayorWon`); the win it causes is
//! [`GameEndEvent::GameWon`].

use super::common::Alignment;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum GameEndEvent {
    /// `team` won and the game is over (GEN-END-TEAM-WINS): every player whose
    /// actual alignment is `team` wins, alive or dead, and every other player
    /// loses. Nothing follows but [`GameEndEvent::WinAnnounced`].
    GameWon { team: Alignment },
    /// The Storyteller declared to the players that `team` won
    /// (GEN-END-TEAM-WINS). Information delivered.
    WinAnnounced { team: Alignment },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum GameEndPrompt {
    /// A `DeliveryConfirmation`: confirm the players were told that `team`
    /// won (GEN-END-TEAM-WINS).
    AnnounceWin { team: Alignment },
    /// A `StorytellerDecision`, from an open question (GEN-END-PENDING-AT-WIN):
    /// `team`'s win condition is met while an effect triggered by the same
    /// event is still to be resolved; say whether it is resolved before the
    /// game ends.
    PendingAtWin { team: Alignment },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum GameEndAnswer {
    WinAnnounced,
    /// The pending effect is resolved first, and the win is checked again.
    ResolvePendingFirst,
    /// The game ends now, and the pending effect is not resolved.
    EndNow,
}
