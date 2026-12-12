//! The Librarian: rules TB-LIBRARIAN-* in
//! `specs/ruleset-registry/rules/tb/librarian.yaml`.

use super::common::{OneOfTwo, OneOfTwoOption, PlayerId};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum LibrarianEvent {
    /// The Storyteller showed the Librarian `shown` (TB-LIBRARIAN-LEARNS).
    /// Information delivered, as the Storyteller confirmed it.
    LibrarianShown {
        librarian: PlayerId,
        shown: OneOfTwo,
    },
    /// The Storyteller showed the Librarian "0" (TB-LIBRARIAN-ZERO,
    /// TB-LIBRARIAN-MALFUNCTION-ZERO).
    LibrarianShownZero { librarian: PlayerId },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum LibrarianPrompt {
    /// Choose and confirm what the Librarian is shown. `options` are the
    /// players who may be marked OUTSIDER, each with the Outsiders they may be
    /// shown as; `zero` is whether "0" may be shown.
    LibrarianLearns {
        librarian: PlayerId,
        options: Vec<OneOfTwoOption>,
        zero: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum LibrarianAnswer {
    LibrarianShown { shown: OneOfTwo },
    LibrarianShownZero,
}
