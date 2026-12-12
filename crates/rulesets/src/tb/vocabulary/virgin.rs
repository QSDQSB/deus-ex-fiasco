//! The Virgin: rules TB-VIRGIN-* in
//! `specs/ruleset-registry/rules/tb/virgin.yaml`.
//!
//! The Virgin's ability causes an execution. The nomination it answers, the
//! death an execution may lead to, and the end of the day's nominations are
//! the general rules' events, not the Virgin's.

use super::common::PlayerId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum VirginEvent {
    /// The Virgin's ability executed `nominator`, the Townsfolk who first
    /// nominated `virgin` (TB-VIRGIN-EXECUTES-TOWNSFOLK-NOMINATOR). An
    /// execution, not a death or its announcement.
    NominatorExecutedByVirgin {
        virgin: PlayerId,
        nominator: PlayerId,
    },
    /// `virgin` lost their ability on being nominated for the first time
    /// (TB-VIRGIN-LOSES-ABILITY). Lost for the rest of the game, unlike an
    /// ability that malfunctions while drunk or poisoned.
    VirginLostAbility { virgin: PlayerId },
}
