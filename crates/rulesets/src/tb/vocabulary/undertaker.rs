//! The Undertaker: rules TB-UNDERTAKER-* in
//! `specs/ruleset-registry/rules/tb/undertaker.yaml`.
//!
//! The execution and the death it caused are the general rules' events; the
//! Undertaker's words only name the player who died by execution today.

use super::common::{CharacterId, PlayerId};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum UndertakerEvent {
    /// The Storyteller showed the Undertaker the character token `character`
    /// for `executed`, the player who died by execution today
    /// (TB-UNDERTAKER-LEARNS). Information delivered, as the Storyteller
    /// confirmed it; not necessarily `executed`'s actual character.
    UndertakerShown {
        undertaker: PlayerId,
        executed: PlayerId,
        character: CharacterId,
    },
    /// Nobody died by execution today: the Undertaker was woken and shown no
    /// token (TB-UNDERTAKER-NOTHING-TO-LEARN).
    UndertakerShownNothing { undertaker: PlayerId },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum UndertakerPrompt {
    /// Confirm the character token shown to the Undertaker for `executed`.
    /// `options` are the characters the rules allow the Storyteller to show,
    /// one when only the true character is legal.
    UndertakerLearns {
        undertaker: PlayerId,
        executed: PlayerId,
        options: Vec<CharacterId>,
    },
    /// Confirm that the Undertaker was woken and shown no token.
    UndertakerShowNothing { undertaker: PlayerId },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum UndertakerAnswer {
    UndertakerShown { character: CharacterId },
    UndertakerShownNothing,
}
