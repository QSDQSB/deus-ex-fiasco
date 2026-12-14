//! Manual overrides (D35, D37, D38, D54, D93): rules GEN-OVERRIDE-* in
//! `specs/ruleset-registry/rules/general/storyteller-authority-and-general-principles.yaml`.
//!
//! The Storyteller sends a `Change` with a reason (`ManualOverride` in the
//! domain). The event that records the change itself cites no rule and is
//! caused by the override entry; what the rules then require of the changed
//! state (a win, the Scarlet Woman, an ability's effect ending, the player
//! learning a new character or alignment) cites those rules. An override death
//! is the ordinary `DeathEvent::Died`.

use super::common::{Alignment, CharacterId, Life, PlayerId};
use alloc::string::String;
use serde::{Deserialize, Serialize};

/// What a manual override may change: a status the grimoire shows (D37), or
/// the one record that changes none, a ruling (D-arch-storyteller-rulings-recorded).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum Change {
    /// `player`'s actual character becomes `character`, a character of the
    /// script (D84) (GEN-OVERRIDE-SET-CHARACTER). `thinks` is the Townsfolk
    /// they think they are: given exactly when `character` is the Drunk.
    SetCharacter {
        player: PlayerId,
        character: CharacterId,
        #[serde(default)]
        thinks: Option<CharacterId>,
    },
    /// `player`'s actual alignment becomes `alignment`
    /// (GEN-OVERRIDE-SET-ALIGNMENT).
    SetAlignment {
        player: PlayerId,
        alignment: Alignment,
    },
    /// `player` dies, or is alive again (GEN-OVERRIDE-SET-LIFE).
    SetLife { player: PlayerId, life: Life },
    /// `player` is poisoned by the override, or no longer poisoned by
    /// anything (GEN-OVERRIDE-SET-POISONED).
    SetPoisoned { player: PlayerId, poisoned: bool },
    /// `player` is protected as the Monk protects, by the override, or no
    /// longer protected by anything (GEN-OVERRIDE-SET-PROTECTED).
    SetProtected { player: PlayerId, protected: bool },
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
    /// `player`'s actual character changed from `from` to `to`, and what they
    /// think they are to `thinks` (GEN-OVERRIDE-SET-CHARACTER). Also the one
    /// record of a Drunk told they have become another Townsfolk without an
    /// override (D101): where the Drunk's information is their own character
    /// and the Storyteller shows them another Townsfolk, `from` and `to` are
    /// the Drunk, and the event cites TB-DRUNK-SELF-SHOWN-OTHER-TOWNSFOLK and
    /// is caused by that answer, not by an override.
    CharacterOverridden {
        player: PlayerId,
        from: CharacterId,
        to: CharacterId,
        thinks: Option<CharacterId>,
    },
    /// `player`'s actual alignment changed (GEN-OVERRIDE-SET-ALIGNMENT).
    AlignmentOverridden {
        player: PlayerId,
        from: Alignment,
        to: Alignment,
    },
    /// The dead `player` is alive again (GEN-OVERRIDE-SET-LIFE).
    Revived { player: PlayerId },
    /// `player` became poisoned by the override (`poisoned: true`), or is no
    /// longer poisoned by anything (`false`) (GEN-OVERRIDE-SET-POISONED).
    PoisonOverridden { player: PlayerId, poisoned: bool },
    /// `player` became protected by the override (`protected: true`), or is no
    /// longer protected by anything (`false`) (GEN-OVERRIDE-SET-PROTECTED).
    ProtectionOverridden { player: PlayerId, protected: bool },
    /// The Storyteller's `ruling` on `question`, given while the engine was
    /// stopped on `rule`, was recorded (GEN-ST-KEEP-RULING). Nothing else
    /// changed.
    Ruled {
        rule: String,
        question: String,
        ruling: String,
    },
    /// `player`, whose character or alignment an override changed, was shown
    /// the character they now think they are and their alignment
    /// (GEN-ALIGN-LEARNS-CHANGE). Information delivered, as the Storyteller
    /// confirmed it.
    ChangeShown {
        player: PlayerId,
        character: CharacterId,
        alignment: Alignment,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum OverridePrompt {
    /// A `DeliveryConfirmation`: show `player`, whose character or alignment
    /// an override changed, `character` (what they now think they are) and
    /// `alignment`, and confirm it (GEN-ALIGN-LEARNS-CHANGE).
    ShowChange {
        player: PlayerId,
        character: CharacterId,
        alignment: Alignment,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum OverrideAnswer {
    ChangeShown,
}
