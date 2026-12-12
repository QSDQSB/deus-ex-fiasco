//! The words this ruleset speaks at its boundary: the setup it takes, the
//! events it commits, what its decisions ask, the answers it accepts, how it
//! ends and what it shows. Types only, no logic.
//!
//! Fixtures are written in exactly these names and fields, so this file is the
//! one part of a ruleset a fixture author may read.

use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setup {
    pub start: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum Event {
    Decremented {
        by: u32,
        to: u32,
    },
    /// The Storyteller set the counter by a manual override.
    Overridden {
        from: u32,
        to: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum Prompt {
    /// The Storyteller picks one of `options` to subtract.
    ChooseDecrement { options: Vec<u32> },
    /// A human says whether the signal was given.
    JudgeSignal,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum Answer {
    Decrement { by: u32 },
    Signal { given: bool },
}

/// What the Storyteller may change by a manual override.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum Change {
    SetCounter { to: u32 },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    pub finished: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    pub counter: u32,
}
