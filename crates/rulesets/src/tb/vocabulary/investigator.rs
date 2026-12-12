//! The Investigator: rules TB-INVESTIGATOR-* in
//! `specs/ruleset-registry/rules/tb/investigator.yaml`.

use super::common::{OneOfTwo, OneOfTwoOption, PlayerId};
use super::spy::RegistrationContext;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// Whether the Spy registers as a Minion for one determination of the
/// Investigator's ability (TB-INVESTIGATOR-SPY-AS-NON-MINION). Not the Spy's
/// actual character, which registering never changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MinionRegistration {
    Minion,
    NotAMinion,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum InvestigatorEvent {
    /// The Storyteller showed the Investigator `shown`
    /// (TB-INVESTIGATOR-LEARNS). Information delivered, as the Storyteller
    /// confirmed it.
    InvestigatorShown {
        investigator: PlayerId,
        shown: OneOfTwo,
    },
    /// The Storyteller told the Investigator that no Minions are in play
    /// (TB-INVESTIGATOR-ZERO).
    InvestigatorShownNoMinions { investigator: PlayerId },
    /// For `context`, the Spy registered as `registered`
    /// (TB-INVESTIGATOR-SPY-AS-NON-MINION).
    SpyRegisteredMinion {
        spy: PlayerId,
        context: RegistrationContext,
        registered: MinionRegistration,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum InvestigatorPrompt {
    /// Choose and confirm what the Investigator is shown. `options` are the
    /// players who may be marked MINION, each with the Minions they may be
    /// shown as; `no_minions` is whether "no Minions are in play" may be told.
    InvestigatorLearns {
        investigator: PlayerId,
        options: Vec<OneOfTwoOption>,
        no_minions: bool,
    },
    /// Choose whether the Spy registers as a Minion for `context`, whether
    /// or not another Minion is in play (D79).
    SpyMinionRegistration {
        spy: PlayerId,
        context: RegistrationContext,
        options: Vec<MinionRegistration>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum InvestigatorAnswer {
    InvestigatorShown { shown: OneOfTwo },
    InvestigatorShownNoMinions,
    SpyRegisteredMinion { registered: MinionRegistration },
}
