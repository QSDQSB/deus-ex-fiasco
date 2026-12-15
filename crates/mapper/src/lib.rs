//! The mapper boundary (Phase II): turning a sentence into candidate
//! propositions is a separate, optional step from deciding what is true.
//!
//! A mapper is given the sentence and what may be named (the public
//! vocabulary, the facts and groups the Storyteller declared, the
//! determinations the caller chooses to disclose). It is never given a fact
//! of the game, so it cannot answer the sentence and has nothing to invent an
//! answer from. What it returns is untrusted: [`check`] validates every tree
//! and renders it, and only a tree that passes may be shown to the
//! Storyteller, who confirms the reading. Nothing here evaluates anything.
//!
//! No provider is assumed here. [`PhrasebookMapper`] is the reference mapper: it
//! knows the sentences it was built from and declines every other one. It
//! exists to exercise the boundary and the benchmark without a model.

use clocktower_propositions::{
    Bilingual, CharacterId, Determination, Diagnostic, Expr, Language, Limits, PublicVocabulary,
    Vocabulary, parse_value, render_both, validate,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// A fact or a group the Storyteller declared: its name and what it means.
/// Never its value or its members.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Declared {
    pub name: String,
    pub description: Bilingual,
}

/// The public phase of the game, for words such as "yesterday". It is what
/// every player at the table knows, and not a moment of the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PublicPhase {
    Day(u32),
    Night(u32),
}

/// Everything a mapper is given. There is no field for a fact of the game.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapRequest {
    pub language: Language,
    pub text: String,
    pub vocabulary: PublicVocabulary,
    /// The display names of the script's characters.
    #[serde(default)]
    pub names: BTreeMap<CharacterId, Bilingual>,
    #[serde(default)]
    pub facts: Vec<Declared>,
    #[serde(default)]
    pub groups: Vec<Declared>,
    /// The determinations the caller chooses to disclose. A label may reveal
    /// who holds an ability, so none is disclosed by default.
    #[serde(default)]
    pub determinations: Vec<Determination>,
    #[serde(default)]
    pub now: Option<PublicPhase>,
}

/// What a mapper returns. The trees are JSON it produced and are untrusted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "camelCase", deny_unknown_fields)]
pub enum MapOutcome {
    /// One reading.
    Mapped { proposition: Value },
    /// Materially different readings. The Storyteller chooses; the mapper
    /// does not.
    Ambiguous { readings: Vec<Value> },
    /// The sentence is outside the language, or is not a statement about the
    /// state of the game.
    Unsupported {
        reason: String,
        /// What the language would need, where that is the reason.
        #[serde(default)]
        lacks: Vec<String>,
    },
    /// A phrase that could not be bound to a player, character, group, fact
    /// or determination.
    UnresolvedReference { references: Vec<String> },
}

/// A mapper that has no outcome to give.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MapError {
    /// No answer was obtained (the service could not be reached, refused the
    /// request, or no credentials were set). Nothing is scored for it: a run
    /// stops here rather than count it as anything.
    Failed { reason: String },
    /// An answer came back that is not one of the four outcomes (not JSON,
    /// another shape, or cut off or refused by the model). It is scored as an
    /// invalid answer, never as declining.
    Malformed { reason: String, output: String },
}

pub trait Mapper {
    /// # Errors
    /// [`MapError`] when the mapper has no outcome to give.
    fn map(&self, request: &MapRequest) -> Result<MapOutcome, MapError>;
}

/// A returned tree that passed validation, with the text the Storyteller
/// reads to confirm it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Candidate {
    pub proposition: Expr,
    pub rendering: Bilingual,
}

/// A mapper's answer after its trees were validated.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "outcome", rename_all = "camelCase")]
pub enum Checked {
    Mapped {
        candidate: Candidate,
    },
    Ambiguous {
        candidates: Vec<Candidate>,
    },
    Unsupported {
        reason: String,
        lacks: Vec<String>,
    },
    UnresolvedReference {
        references: Vec<String>,
    },
    /// A returned tree is not a valid proposition. Such an answer is never
    /// shown as a reading and never counts as a match.
    Invalid {
        diagnostics: Vec<Diagnostic>,
    },
}

/// The vocabulary a mapper's trees are validated against: what it was given.
#[must_use]
pub fn request_vocabulary(request: &MapRequest) -> Vocabulary {
    Vocabulary {
        players: request.vocabulary.players.clone(),
        script: request.vocabulary.script.clone(),
        determinations: request.determinations.clone(),
    }
}

fn candidate(
    tree: Value,
    vocabulary: &Vocabulary,
    limits: &Limits,
) -> Result<Candidate, Vec<Diagnostic>> {
    let proposition = parse_value(tree)?;
    let found = validate(&proposition, vocabulary, limits);
    if found.is_empty() {
        Ok(Candidate {
            rendering: render_both(&proposition),
            proposition,
        })
    } else {
        Err(found)
    }
}

/// Validate what a mapper returned. An ambiguous answer needs at least two
/// readings, and all of them valid.
#[must_use]
pub fn check(outcome: MapOutcome, request: &MapRequest, limits: &Limits) -> Checked {
    let vocabulary = request_vocabulary(request);
    match outcome {
        MapOutcome::Mapped { proposition } => match candidate(proposition, &vocabulary, limits) {
            Ok(candidate) => Checked::Mapped { candidate },
            Err(diagnostics) => Checked::Invalid { diagnostics },
        },
        MapOutcome::Ambiguous { readings } => {
            let mut candidates = Vec::new();
            for reading in readings {
                match candidate(reading, &vocabulary, limits) {
                    Ok(candidate) => candidates.push(candidate),
                    Err(diagnostics) => return Checked::Invalid { diagnostics },
                }
            }
            if candidates.len() < 2 {
                return Checked::Invalid {
                    diagnostics: Vec::new(),
                };
            }
            Checked::Ambiguous { candidates }
        }
        MapOutcome::Unsupported { reason, lacks } => Checked::Unsupported { reason, lacks },
        MapOutcome::UnresolvedReference { references } => {
            Checked::UnresolvedReference { references }
        }
    }
}

/// A sentence as the phrasebook compares it: trimmed, ASCII letters in lower
/// case, runs of white space as one space, and closing punctuation dropped.
#[must_use]
pub fn normalise(text: &str) -> String {
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    joined
        .trim_end_matches(['.', '!', '?', '。', '！', '？'])
        .trim_end()
        .to_ascii_lowercase()
}

/// One sentence the phrasebook knows, for one vocabulary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Phrase {
    pub language: Language,
    pub text: String,
    pub vocabulary: PublicVocabulary,
    pub outcome: MapOutcome,
}

/// The reference mapper: it answers the sentences it was built from, in the
/// vocabulary they were written for, and declines every other one. It never
/// guesses at a sentence it does not know.
#[derive(Clone, Debug, Default)]
pub struct PhrasebookMapper {
    phrases: Vec<Phrase>,
}

impl PhrasebookMapper {
    #[must_use]
    pub fn new(phrases: Vec<Phrase>) -> Self {
        Self {
            phrases: phrases
                .into_iter()
                .map(|phrase| Phrase {
                    text: normalise(&phrase.text),
                    ..phrase
                })
                .collect(),
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.phrases.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.phrases.is_empty()
    }
}

impl Mapper for PhrasebookMapper {
    fn map(&self, request: &MapRequest) -> Result<MapOutcome, MapError> {
        let text = normalise(&request.text);
        Ok(self
            .phrases
            .iter()
            .find(|phrase| {
                phrase.language == request.language
                    && phrase.text == text
                    && phrase.vocabulary == request.vocabulary
            })
            .map_or_else(
                || MapOutcome::Unsupported {
                    reason: String::from("The sentence is not in the phrasebook."),
                    lacks: Vec::new(),
                },
                |phrase| phrase.outcome.clone(),
            ))
    }
}
