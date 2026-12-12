//! The Empath: rules TB-EMPATH-* in
//! `specs/ruleset-registry/rules/tb/empath.yaml`.

use super::common::PlayerId;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum EmpathEvent {
    /// The Storyteller showed the Empath `number`, 0, 1 or 2 (TB-EMPATH-COUNT).
    /// Information delivered, as the Storyteller confirmed it.
    EmpathShown { empath: PlayerId, number: u8 },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum EmpathPrompt {
    /// Confirm the number shown to the Empath. `clockwise` and
    /// `counterclockwise` are the Empath's alive neighbors
    /// (TB-EMPATH-ALIVE-NEIGHBORS); `options` are the numbers the rules allow
    /// the Storyteller to show, one when only the true count is legal.
    EmpathLearns {
        empath: PlayerId,
        clockwise: PlayerId,
        counterclockwise: PlayerId,
        options: Vec<u8>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum EmpathAnswer {
    EmpathShown { number: u8 },
}
