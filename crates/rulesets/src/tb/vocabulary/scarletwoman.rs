//! The Scarlet Woman: rules TB-SCARLETWOMAN-* in
//! `specs/ruleset-registry/rules/tb/scarletwoman.yaml`.

use super::common::{CharacterId, PlayerId};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum ScarletWomanEvent {
    /// The Demon died with five or more players alive, and `scarlet_woman`'s
    /// character became `demon`, the Demon that died
    /// (TB-SCARLETWOMAN-BECOMES-DEMON, TB-SCARLETWOMAN-IMP-KILLS-SELF). A change
    /// of character only; her alignment is unchanged, and she has not yet
    /// been told.
    ScarletWomanBecameDemon {
        scarlet_woman: PlayerId,
        demon: CharacterId,
    },
    /// `player`, the Scarlet Woman who became `demon`, was shown the YOU ARE
    /// token and then `demon`'s token (TB-SCARLETWOMAN-TOLD-NEW-DEMON).
    /// Information delivered, separate from the change of character.
    ScarletWomanShownDemon {
        player: PlayerId,
        demon: CharacterId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum ScarletWomanPrompt {
    /// Wake `player`, the Scarlet Woman who became `demon`, show them the
    /// YOU ARE token and then `demon`'s token, and confirm it.
    ShowScarletWomanDemon {
        player: PlayerId,
        demon: CharacterId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum ScarletWomanAnswer {
    ScarletWomanShownDemon,
}
