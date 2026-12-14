//! What a proposition may name (`specs/phase2/proposition-language.md` §3),
//! and the two languages every text shown to the Storyteller exists in (D31).

use crate::ast::{CharacterId, CharacterType, DeterminationId};
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use clocktower_domain::{Player, PlayerId};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Zh,
}

/// One text in English and in Chinese. Neither is a translation to be added
/// later: a text without both does not exist.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bilingual {
    pub en: String,
    pub zh: String,
}

impl Bilingual {
    pub fn new(en: impl Into<String>, zh: impl Into<String>) -> Self {
        Self {
            en: en.into(),
            zh: zh.into(),
        }
    }

    pub fn get(&self, language: Language) -> &str {
        match language {
            Language::En => &self.en,
            Language::Zh => &self.zh,
        }
    }
}

/// A script as the language needs it: its characters and the type of each.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Script {
    pub id: String,
    pub characters: BTreeMap<CharacterId, CharacterType>,
}

/// A determination that exists in the game. Its label may reveal who holds an
/// ability, so it is not part of the public vocabulary.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Determination {
    pub id: DeterminationId,
    pub label: Bilingual,
}

/// The players and the script: what every player at the table knows, and all
/// a mapper is given.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicVocabulary {
    pub players: Vec<Player>,
    pub script: Script,
}

/// Everything a proposition may name in one game.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vocabulary {
    pub players: Vec<Player>,
    pub script: Script,
    pub determinations: Vec<Determination>,
}

impl Vocabulary {
    /// The part that holds no hidden truth.
    #[must_use]
    pub fn public(&self) -> PublicVocabulary {
        PublicVocabulary {
            players: self.players.clone(),
            script: self.script.clone(),
        }
    }

    #[must_use]
    pub fn has_player(&self, id: &PlayerId) -> bool {
        self.players.iter().any(|player| &player.id == id)
    }

    #[must_use]
    pub fn has_determination(&self, id: &DeterminationId) -> bool {
        self.determinations.iter().any(|d| &d.id == id)
    }

    /// The players in the order of their seat numbers (D61).
    #[must_use]
    pub fn seat_order(&self) -> Vec<PlayerId> {
        let mut seated: Vec<&Player> = self.players.iter().collect();
        seated.sort_by(|a, b| a.seat.cmp(&b.seat).then_with(|| a.id.cmp(&b.id)));
        seated.into_iter().map(|player| player.id.clone()).collect()
    }
}

impl From<PublicVocabulary> for Vocabulary {
    fn from(public: PublicVocabulary) -> Self {
        Self {
            players: public.players,
            script: public.script,
            determinations: Vec::new(),
        }
    }
}
