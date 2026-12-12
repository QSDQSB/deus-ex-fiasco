//! Voting: rules GEN-VOTE-* in
//! `specs/ruleset-registry/rules/general/voting.yaml`.
//!
//! The vote follows a `NominationEvent::Nominated` and ends with its tally. A
//! tally decides nothing by itself: whether the nominee is about to die is
//! `ExecutionEvent::AboutToDie` / `NoLongerAboutToDie` (GEN-EXEC-ABOUT-TO-DIE,
//! GEN-EXEC-TIE), and a dead voter's spent token is
//! `DeathEvent::VoteTokenRemoved` (GEN-DEATH-ONE-VOTE).

use super::common::PlayerId;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum VoteEvent {
    /// The Storyteller counted the vote on `nominee`'s nomination
    /// (GEN-VOTE-COUNT): `voters` raised their hands, each once, and `votes`
    /// is how many they are. `needed` is half the players alive at the count,
    /// rounded up: the fewest votes with which a nominee can be about to die
    /// (GEN-EXEC-ABOUT-TO-DIE), before comparing with today's other nominees.
    /// Public, and the end of the vote.
    VoteTallied {
        nominee: PlayerId,
        voters: Vec<PlayerId>,
        votes: u32,
        needed: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum VotePrompt {
    /// A `PlayerAction`: record who voted on `nominee`'s nomination
    /// (GEN-VOTE-COUNT). `may_vote` are the players whose raised hand counts:
    /// every alive player (GEN-VOTE-ALIVE-ANY-NUMBER), the nominee included
    /// (GEN-VOTE-NOMINEE-MAY-VOTE), and every dead player who still has their
    /// vote token (GEN-DEATH-ONE-VOTE).
    RecordVote {
        nominee: PlayerId,
        may_vote: Vec<PlayerId>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum VoteAnswer {
    /// The players whose hand was up when the Storyteller reached them, each
    /// once, in any order; empty if nobody voted.
    Voted { voters: Vec<PlayerId> },
}
