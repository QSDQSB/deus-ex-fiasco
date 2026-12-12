//! The Imp: rules TB-IMP-* in `specs/ruleset-registry/rules/tb/imp.yaml`.
//!
//! The Imp's choice is the Demon's attack, an attempted kill. A death it
//! causes is [`DeathEvent::Died`](super::DeathEvent::Died), a separate event;
//! a Minion becoming the Imp is a character change, not a death.

use super::common::PlayerId;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum ImpEvent {
    /// The Imp's player chose `target`: the Demon's attack (TB-IMP-CHOICE).
    /// Recorded whether or not anyone dies of it.
    ImpAttacked { imp: PlayerId, target: PlayerId },
    /// `player`, a Minion, became the Imp after the Imp died of their own
    /// attack (TB-IMP-SELF-KILL). Their character changed; their alignment
    /// did not.
    BecameTheImp { player: PlayerId },
    /// The new Imp `player` was shown that they are the Imp
    /// (TB-IMP-NEW-IMP-LEARNS). Information delivered, as the Storyteller
    /// confirmed it.
    NewImpShown { player: PlayerId },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum ImpPrompt {
    /// Record which player the Imp's player attacked. `options` are the legal
    /// targets. A drunk or poisoned Imp is asked the same way.
    ImpChooses {
        imp: PlayerId,
        options: Vec<PlayerId>,
    },
    /// The Imp `imp` died of their own attack: choose the alive Minion who
    /// becomes the Imp. `options` are the Minions the rules allow, one when
    /// only one is legal.
    ChooseNewImp {
        imp: PlayerId,
        options: Vec<PlayerId>,
    },
    /// Wake the new Imp, show them that they are the Imp, and confirm it.
    ShowNewImp { player: PlayerId },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum ImpAnswer {
    ImpAttacked { target: PlayerId },
    NewImpChosen { player: PlayerId },
    NewImpShown,
}
