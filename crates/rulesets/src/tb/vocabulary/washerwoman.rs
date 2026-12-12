//! The Washerwoman: rules TB-WASHERWOMAN-* in
//! `specs/ruleset-registry/rules/tb/washerwoman.yaml`.

use super::common::{OneOfTwo, OneOfTwoOption, PlayerId};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum WasherwomanEvent {
    /// The Storyteller showed the Washerwoman `shown` (TB-WASHERWOMAN-LEARNS).
    /// Information delivered, as the Storyteller confirmed it.
    WasherwomanShown {
        washerwoman: PlayerId,
        shown: OneOfTwo,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum WasherwomanPrompt {
    /// Choose and confirm what the Washerwoman is shown. `options` are the
    /// players who may be marked TOWNSFOLK, each with the Townsfolk they may be
    /// shown as. There is never an option of no Townsfolk
    /// (TB-WASHERWOMAN-NEVER-NONE).
    WasherwomanLearns {
        washerwoman: PlayerId,
        options: Vec<OneOfTwoOption>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum WasherwomanAnswer {
    WasherwomanShown { shown: OneOfTwo },
}
