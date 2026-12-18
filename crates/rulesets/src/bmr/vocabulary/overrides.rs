//! Manual overrides in Bad Moon Rising: GEN-OVERRIDE-ACT and GEN-ST-KEEP-RULING
//! in `specs/ruleset-registry/rules/general/storyteller-authority-and-general-principles.yaml`.
//!
//! Only a ruling can be recorded here. The general rules that set a character,
//! an alignment, a life, a poisoning or a protection (GEN-OVERRIDE-SET-*) are
//! written for Trouble Brewing's characters and do not apply to this script
//! as written (D-arch-bmr-foundation), so they have no words here.

use alloc::string::String;
use serde::{Deserialize, Serialize};

/// What a manual override may change: the one record that changes no status,
/// a ruling (GEN-ST-KEEP-RULING).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum Change {
    /// Records the Storyteller's `ruling` on `question` while the engine is
    /// stopped on `rule` (a rule id), so that it is shown with every later
    /// stop on that rule (GEN-ST-KEEP-RULING). It changes no status, and the
    /// engine never applies it.
    RecordRuling {
        rule: String,
        question: String,
        ruling: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum OverrideEvent {
    /// The Storyteller's `ruling` on `question`, given while the engine was
    /// stopped on `rule`, was recorded (GEN-ST-KEEP-RULING). Nothing else
    /// changed.
    Ruled {
        rule: String,
        question: String,
        ruling: String,
    },
}
