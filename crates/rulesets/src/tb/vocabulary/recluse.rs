//! The Recluse: rules TB-RECLUSE-* in
//! `specs/ruleset-registry/rules/tb/recluse.yaml`.
//!
//! The registration types are the Spy's ([`RegisteredAlignment`],
//! [`RegisteredCharacter`], [`RegistrationContext`]), used here as they are.

use super::common::PlayerId;
use super::spy::{RegisteredAlignment, RegisteredCharacter, RegistrationContext};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum RecluseEvent {
    /// For `context`, the Recluse registered as `alignment`
    /// (TB-RECLUSE-REGISTERS-EVIL).
    RecluseRegisteredAlignment {
        recluse: PlayerId,
        context: RegistrationContext,
        alignment: RegisteredAlignment,
    },
    /// For `context`, the Recluse registered as `character`
    /// (TB-RECLUSE-REGISTERS-MINION-OR-DEMON).
    RecluseRegisteredCharacter {
        recluse: PlayerId,
        context: RegistrationContext,
        character: RegisteredCharacter,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum ReclusePrompt {
    /// Choose the alignment the Recluse registers as for `context`. Asked
    /// whether the Recluse is alive or dead.
    RecluseAlignmentRegistration {
        recluse: PlayerId,
        context: RegistrationContext,
        options: Vec<RegisteredAlignment>,
    },
    /// Choose the character the Recluse registers as for `context`. Asked
    /// whether the Recluse is alive or dead.
    RecluseCharacterRegistration {
        recluse: PlayerId,
        context: RegistrationContext,
        options: Vec<RegisteredCharacter>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum RecluseAnswer {
    RecluseRegisteredAlignment { alignment: RegisteredAlignment },
    RecluseRegisteredCharacter { character: RegisteredCharacter },
}
