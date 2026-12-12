//! The Spy: rules TB-SPY-* in `specs/ruleset-registry/rules/tb/spy.yaml`.
//!
//! The registration types ([`CharacterId`], [`RegisteredAlignment`],
//! [`RegisteredCharacter`], [`RegistrationContext`]) are not the Spy's alone;
//! they move to `common.rs` when a second character uses them.

use super::common::PlayerId;
use alloc::{string::String, vec::Vec};
use serde::{Deserialize, Serialize};

/// A character, by its id in the script tool's data (`script-tool-roles`),
/// such as `ravenkeeper`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CharacterId(pub String);

/// The alignment a player registers as for one determination of one ability.
/// Not their actual alignment, which registering never changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RegisteredAlignment {
    Good,
    Evil,
}

/// The character a player registers as for one determination of one ability.
/// Not their actual character, and it gives no ability.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RegisteredCharacter(pub CharacterId);

/// The ability a registration is for: `ability_of`'s ability as `character`.
/// Each determination is asked and recorded on its own, even when one ability
/// makes several.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistrationContext {
    pub ability_of: PlayerId,
    pub character: CharacterId,
}

/// Whether what the Spy was shown was the Grimoire as it stands
/// (TB-SPY-GRIMOIRE-MALFUNCTION).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GrimoireShown {
    True,
    False,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum SpyEvent {
    /// The Spy was shown the Grimoire (TB-SPY-SEES-GRIMOIRE).
    SpyShownGrimoire { spy: PlayerId, shown: GrimoireShown },
    /// For `context`, the Spy registered as `alignment` (TB-SPY-REGISTERS-GOOD).
    SpyRegisteredAlignment {
        spy: PlayerId,
        context: RegistrationContext,
        alignment: RegisteredAlignment,
    },
    /// For `context`, the Spy registered as `character`
    /// (TB-SPY-REGISTERS-TOWNSFOLK-OR-OUTSIDER).
    SpyRegisteredCharacter {
        spy: PlayerId,
        context: RegistrationContext,
        character: RegisteredCharacter,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum SpyPrompt {
    /// Show the Spy the Grimoire and confirm it. `options` are what may be
    /// shown: `False` only for a drunk or poisoned Spy.
    ShowSpyGrimoire {
        spy: PlayerId,
        options: Vec<GrimoireShown>,
    },
    /// Choose the alignment the Spy registers as for `context`. Asked whether
    /// the Spy is alive or dead.
    SpyAlignmentRegistration {
        spy: PlayerId,
        context: RegistrationContext,
        options: Vec<RegisteredAlignment>,
    },
    /// Choose the character the Spy registers as for `context`. Asked whether
    /// the Spy is alive or dead.
    SpyCharacterRegistration {
        spy: PlayerId,
        context: RegistrationContext,
        options: Vec<RegisteredCharacter>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum SpyAnswer {
    SpyShownGrimoire { shown: GrimoireShown },
    SpyRegisteredAlignment { alignment: RegisteredAlignment },
    SpyRegisteredCharacter { character: RegisteredCharacter },
}
