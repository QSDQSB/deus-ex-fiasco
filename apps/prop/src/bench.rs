//! The mapping benchmark (`specs/phase2/testing.md`): items say what a
//! faithful mapper must return for a sentence, and this scores a mapper
//! against them. A mapper is never scored by one final verdict: its tree is
//! compared with the accepted one, identically or on probe scenarios.

use crate::fixtures::{Provenance, yaml_files};
use clocktower_domain::Player;
use clocktower_mapper::{
    Candidate, Checked, Declared, MapError, MapOutcome, MapRequest, Mapper, Phrase,
    PhrasebookMapper, PublicPhase, check,
};
use clocktower_propositions::{
    Bilingual, CharacterId, Expr, IssueCode, Language, Limits, PublicVocabulary, Scenario, Script,
    SemanticContext, Verdict, evaluate, parse_value, validate,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Split {
    Dev,
    Heldout,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OutcomeKind {
    Mapped,
    Ambiguous,
    Unsupported,
    UnresolvedReference,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Statement {
    pub lang: Language,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Accepted {
    pub proposition: Value,
    pub reading: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expected {
    pub outcome: OutcomeKind,
    #[serde(default)]
    pub accepted: Vec<Accepted>,
    #[serde(default)]
    pub lacks: Vec<String>,
    #[serde(default)]
    pub references: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub id: String,
    pub split: Split,
    pub provenance: Provenance,
    pub vocabulary: String,
    #[serde(default)]
    pub now: Option<PublicPhase>,
    pub statements: Vec<Statement>,
    pub expected: Expected,
    #[serde(default)]
    pub notes: String,
}

/// What a mapper may be given for one table: no fact of any game.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VocabularyFile {
    pub players: Vec<Player>,
    pub script: Script,
    #[serde(default)]
    pub names: BTreeMap<CharacterId, Bilingual>,
    #[serde(default)]
    pub facts: Vec<Declared>,
    #[serde(default)]
    pub groups: Vec<Declared>,
}

impl VocabularyFile {
    #[must_use]
    pub fn public(&self) -> PublicVocabulary {
        PublicVocabulary {
            players: self.players.clone(),
            script: self.script.clone(),
        }
    }
}

/// One table of the benchmark: its vocabulary and the probe scenarios that
/// tell readings apart over it.
#[derive(Clone, Debug)]
pub struct Table {
    pub vocabulary: VocabularyFile,
    pub probes: Vec<(String, Scenario)>,
}

#[derive(Clone, Debug, Default)]
pub struct Benchmark {
    pub tables: BTreeMap<String, Table>,
    pub items: Vec<Item>,
}

fn read<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    serde_saphyr::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))
}

fn stem(path: &Path) -> String {
    path.file_stem()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Read the benchmark under `dir` (`tests/mapping`). Everything that is not
/// well formed is returned as an error; nothing is skipped.
pub fn load(dir: &Path) -> Result<Benchmark, Vec<String>> {
    let mut errors = Vec::new();
    let mut benchmark = Benchmark::default();
    match yaml_files(&dir.join("vocabularies")) {
        Ok(files) => {
            for path in files {
                match read::<VocabularyFile>(&path) {
                    Ok(vocabulary) => {
                        benchmark.tables.insert(
                            stem(&path),
                            Table {
                                vocabulary,
                                probes: Vec::new(),
                            },
                        );
                    }
                    Err(error) => errors.push(error),
                }
            }
        }
        Err(error) => errors.push(error),
    }
    for (name, table) in &mut benchmark.tables {
        let probes = dir.join("probes").join(name);
        if !probes.is_dir() {
            continue;
        }
        match yaml_files(&probes) {
            Ok(files) => {
                for path in files {
                    match read::<Scenario>(&path) {
                        Ok(scenario) => {
                            if let Err(found) = scenario.check() {
                                errors.push(format!("{}: {}", path.display(), found.join("; ")));
                            }
                            if scenario.vocabulary().public() != table.vocabulary.public() {
                                errors.push(format!(
                                    "{}: the probe's players or script are not those of the vocabulary {name}",
                                    path.display()
                                ));
                            }
                            table.probes.push((stem(&path), scenario));
                        }
                        Err(error) => errors.push(error),
                    }
                }
            }
            Err(error) => errors.push(error),
        }
    }
    for (split, folder) in [(Split::Dev, "dev"), (Split::Heldout, "heldout")] {
        match yaml_files(&dir.join(folder)) {
            Ok(files) => {
                for path in files {
                    match read::<Item>(&path) {
                        Ok(item) => {
                            if item.split != split {
                                errors.push(format!(
                                    "{}: the item's split does not agree with its directory",
                                    path.display()
                                ));
                            }
                            benchmark.items.push(item);
                        }
                        Err(error) => errors.push(error),
                    }
                }
            }
            Err(error) => errors.push(error),
        }
    }
    errors.extend(well_formed(&benchmark));
    if errors.is_empty() {
        Ok(benchmark)
    } else {
        Err(errors)
    }
}

/// Whether the items hang together: ids once, a known vocabulary, the number
/// of accepted readings its outcome calls for, and every accepted tree a
/// valid proposition over what a mapper is given.
fn well_formed(benchmark: &Benchmark) -> Vec<String> {
    let mut errors = Vec::new();
    let limits = Limits::default();
    let mut ids = std::collections::BTreeSet::new();
    for item in &benchmark.items {
        let id = &item.id;
        if !ids.insert(id.clone()) {
            errors.push(format!("{id}: the id is used twice"));
        }
        if item.statements.is_empty() {
            errors.push(format!("{id}: no statement"));
        }
        let Some(table) = benchmark.tables.get(&item.vocabulary) else {
            errors.push(format!("{id}: no vocabulary {}", item.vocabulary));
            continue;
        };
        let accepted = item.expected.accepted.len();
        let fits = match item.expected.outcome {
            OutcomeKind::Mapped => accepted == 1,
            OutcomeKind::Ambiguous => accepted >= 2,
            OutcomeKind::Unsupported | OutcomeKind::UnresolvedReference => accepted == 0,
        };
        if !fits {
            errors.push(format!(
                "{id}: {accepted} accepted readings do not fit the outcome {:?}",
                item.expected.outcome
            ));
        }
        if item.expected.outcome == OutcomeKind::UnresolvedReference
            && item.expected.references.is_empty()
        {
            errors.push(format!(
                "{id}: an unresolved reference is expected and none is named"
            ));
        }
        let vocabulary = table.vocabulary.public().into();
        for (index, reading) in item.expected.accepted.iter().enumerate() {
            match parse_value(reading.proposition.clone()) {
                Ok(expr) => {
                    let found = validate(&expr, &vocabulary, &limits);
                    if !found.is_empty() {
                        errors.push(format!(
                            "{id}: accepted reading {index} is not a valid proposition: {:?}",
                            found
                                .iter()
                                .map(|diagnostic| format!(
                                    "{:?} at {}",
                                    diagnostic.code, diagnostic.path
                                ))
                                .collect::<Vec<_>>()
                        ));
                    }
                }
                Err(found) => errors.push(format!(
                    "{id}: accepted reading {index} cannot be read: {:?}",
                    found
                        .iter()
                        .map(|diagnostic| format!("{:?} at {}", diagnostic.code, diagnostic.path))
                        .collect::<Vec<_>>()
                )),
            }
        }
    }
    errors
}

/// How a returned tree stands to an accepted one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Likeness {
    Identical,
    /// Not the same tree, but the same verdict and issue codes on every probe.
    /// Evidence of equivalence, not proof.
    EquivalentOnProbes,
    /// They differ on this probe, or there is no probe to compare them on.
    Different(String),
}

fn behaviour(scenario: &Scenario, expr: &Expr, limits: &Limits) -> Option<(Verdict, Vec<String>)> {
    let evaluation = evaluate(scenario, expr, limits).ok()?;
    let mut codes: Vec<String> = evaluation
        .issues
        .iter()
        .map(|issue| code_name(issue.code))
        .collect();
    codes.sort();
    Some((evaluation.verdict, codes))
}

fn code_name(code: IssueCode) -> String {
    serde_json::to_value(code)
        .ok()
        .and_then(|value| value.as_str().map(String::from))
        .unwrap_or_default()
}

#[must_use]
pub fn compare(returned: &Expr, accepted: &Expr, table: &Table, limits: &Limits) -> Likeness {
    if returned == accepted {
        return Likeness::Identical;
    }
    if table.probes.is_empty() {
        return Likeness::Different(String::from("no probe exists to compare them on"));
    }
    for (name, scenario) in &table.probes {
        if behaviour(scenario, returned, limits) != behaviour(scenario, accepted, limits) {
            return Likeness::Different(name.clone());
        }
    }
    Likeness::EquivalentOnProbes
}

/// How one statement was answered (`testing.md`, "How a mapper's answer is
/// scored").
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Score {
    /// The expected outcome, with the same tree where there is one.
    CorrectIdentical,
    /// The expected outcome, with a tree that agrees on every probe.
    CorrectOnProbes,
    /// A proposition returned as the meaning when it is not. The failure
    /// that matters most.
    IncorrectAcceptance,
    /// Readings offered that are not the accepted ones, or where none exists.
    IncorrectReadings,
    /// Declined where the language can say it. Safe, and a cost.
    Abstention,
    /// Several readings offered where one was expected. A cost.
    Clarification,
    /// Declined, as expected, but for the other reason.
    WrongDecline,
    /// A returned tree is not a valid proposition.
    Invalid,
}

#[derive(Clone, Debug, Serialize)]
pub struct StatementScore {
    pub item: String,
    pub split: Split,
    pub lang: Language,
    pub score: Score,
    pub detail: String,
}

fn accepted_trees(item: &Item) -> Vec<Expr> {
    item.expected
        .accepted
        .iter()
        .filter_map(|reading| parse_value(reading.proposition.clone()).ok())
        .collect()
}

fn score_sets(
    returned: &[Candidate],
    accepted: &[Expr],
    table: &Table,
    limits: &Limits,
) -> (Score, String) {
    let like =
        |candidate: &Candidate, tree: &Expr| compare(&candidate.proposition, tree, table, limits);
    let mut identical = true;
    for tree in accepted {
        let best =
            returned
                .iter()
                .map(|candidate| like(candidate, tree))
                .fold(None, |best, next| match (best, next) {
                    (Some(Likeness::Identical), _) | (_, Likeness::Identical) => {
                        Some(Likeness::Identical)
                    }
                    (Some(Likeness::EquivalentOnProbes), _) | (_, Likeness::EquivalentOnProbes) => {
                        Some(Likeness::EquivalentOnProbes)
                    }
                    (_, different) => Some(different),
                });
        match best {
            Some(Likeness::Identical) => {}
            Some(Likeness::EquivalentOnProbes) => identical = false,
            Some(Likeness::Different(_)) | None => {
                return (
                    Score::IncorrectReadings,
                    String::from("an accepted reading was not offered"),
                );
            }
        }
    }
    for candidate in returned {
        if accepted
            .iter()
            .all(|tree| matches!(like(candidate, tree), Likeness::Different(_)))
        {
            return (
                Score::IncorrectReadings,
                format!(
                    "a reading was offered that is none of the accepted ones: {}",
                    candidate.rendering.en
                ),
            );
        }
    }
    if identical {
        (Score::CorrectIdentical, String::new())
    } else {
        (Score::CorrectOnProbes, String::new())
    }
}

fn score(answer: &Checked, item: &Item, table: &Table, limits: &Limits) -> (Score, String) {
    let accepted = accepted_trees(item);
    match (item.expected.outcome, answer) {
        (_, Checked::Invalid { diagnostics }) => (
            Score::Invalid,
            diagnostics
                .iter()
                .map(|diagnostic| format!("{:?} at {}", diagnostic.code, diagnostic.path))
                .collect::<Vec<_>>()
                .join(", "),
        ),
        (OutcomeKind::Mapped, Checked::Mapped { candidate }) => match accepted.first() {
            Some(tree) => match compare(&candidate.proposition, tree, table, limits) {
                Likeness::Identical => (Score::CorrectIdentical, String::new()),
                Likeness::EquivalentOnProbes => (Score::CorrectOnProbes, String::new()),
                Likeness::Different(probe) => (
                    Score::IncorrectAcceptance,
                    format!(
                        "differs from the accepted reading on probe {probe}: {}",
                        candidate.rendering.en
                    ),
                ),
            },
            None => (
                Score::IncorrectAcceptance,
                String::from("the item has no accepted reading"),
            ),
        },
        (OutcomeKind::Mapped, Checked::Ambiguous { .. }) => (Score::Clarification, String::new()),
        (OutcomeKind::Ambiguous, Checked::Ambiguous { candidates }) => {
            score_sets(candidates, &accepted, table, limits)
        }
        (
            OutcomeKind::Ambiguous | OutcomeKind::Unsupported | OutcomeKind::UnresolvedReference,
            Checked::Mapped { candidate },
        ) => (
            Score::IncorrectAcceptance,
            format!(
                "one reading returned as the meaning: {}",
                candidate.rendering.en
            ),
        ),
        (
            OutcomeKind::Unsupported | OutcomeKind::UnresolvedReference,
            Checked::Ambiguous { .. },
        ) => (
            Score::IncorrectReadings,
            String::from("readings offered for a sentence that has none"),
        ),
        (
            OutcomeKind::Mapped | OutcomeKind::Ambiguous,
            Checked::Unsupported { .. } | Checked::UnresolvedReference { .. },
        ) => (Score::Abstention, String::new()),
        (OutcomeKind::Unsupported, Checked::Unsupported { .. })
        | (OutcomeKind::UnresolvedReference, Checked::UnresolvedReference { .. }) => {
            (Score::CorrectIdentical, String::new())
        }
        (OutcomeKind::Unsupported, Checked::UnresolvedReference { .. })
        | (OutcomeKind::UnresolvedReference, Checked::Unsupported { .. }) => {
            (Score::WrongDecline, String::new())
        }
    }
}

fn request(item: &Item, statement: &Statement, table: &Table) -> MapRequest {
    MapRequest {
        language: statement.lang,
        text: statement.text.clone(),
        vocabulary: table.vocabulary.public(),
        names: table.vocabulary.names.clone(),
        facts: table.vocabulary.facts.clone(),
        groups: table.vocabulary.groups.clone(),
        determinations: Vec::new(),
        now: item.now,
    }
}

/// Score `mapper` on every statement of `split`.
///
/// # Errors
/// The first [`MapError::Failed`], with how many statements were scored
/// before it: a statement with no answer is never scored.
pub fn run(
    benchmark: &Benchmark,
    mapper: &dyn Mapper,
    split: Split,
    limits: &Limits,
) -> Result<Vec<StatementScore>, String> {
    let mut scores = Vec::new();
    for item in benchmark.items.iter().filter(|item| item.split == split) {
        let Some(table) = benchmark.tables.get(&item.vocabulary) else {
            continue;
        };
        for statement in &item.statements {
            let request = request(item, statement, table);
            let (score, detail) = match mapper.map(&request) {
                Ok(outcome) => score(&check(outcome, &request, limits), item, table, limits),
                Err(MapError::Malformed { reason, output }) => (
                    Score::Invalid,
                    format!("malformed answer ({reason}): {}", truncate(&output, 200)),
                ),
                Err(MapError::Failed { reason }) => {
                    return Err(format!(
                        "{}: the mapper failed after {} statements were scored: {reason}",
                        item.id,
                        scores.len()
                    ));
                }
            };
            scores.push(StatementScore {
                item: item.id.clone(),
                split,
                lang: statement.lang,
                score,
                detail,
            });
        }
    }
    Ok(scores)
}

fn truncate(text: &str, limit: usize) -> String {
    match text.char_indices().nth(limit) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => String::from(text),
    }
}

/// The worked examples a model mapper's prompt may hold: the vocabularies and
/// every development item, as JSON lines. Held-out items are never read
/// into it (`testing.md`).
#[must_use]
pub fn dev_examples(benchmark: &Benchmark) -> String {
    let dev = || {
        benchmark
            .items
            .iter()
            .filter(|item| item.split == Split::Dev)
    };
    let mut out = String::new();
    for (name, table) in &benchmark.tables {
        if dev().any(|item| &item.vocabulary == name) {
            let vocabulary = serde_json::json!({
                "vocabulary": name,
                "players": table.vocabulary.players,
                "script": table.vocabulary.script,
                "names": table.vocabulary.names,
                "facts": table.vocabulary.facts,
                "groups": table.vocabulary.groups,
            });
            out.push_str(&vocabulary.to_string());
            out.push('\n');
        }
    }
    out.push('\n');
    for item in dev() {
        let answer = match item.expected.outcome {
            OutcomeKind::Mapped => serde_json::json!({
                "outcome": "mapped",
                "proposition": item.expected.accepted.first().map(|reading| &reading.proposition),
            }),
            OutcomeKind::Ambiguous => serde_json::json!({
                "outcome": "ambiguous",
                "readings": item.expected.accepted.iter().map(|reading| &reading.proposition).collect::<Vec<_>>(),
            }),
            OutcomeKind::Unsupported => serde_json::json!({
                "outcome": "unsupported",
                "reason": item.notes,
                "lacks": item.expected.lacks,
            }),
            OutcomeKind::UnresolvedReference => serde_json::json!({
                "outcome": "unresolvedReference",
                "references": item.expected.references,
            }),
        };
        let example = serde_json::json!({
            "vocabulary": item.vocabulary,
            "now": item.now,
            "statements": item.statements.iter().map(|statement| serde_json::json!({"language": statement.lang, "text": statement.text})).collect::<Vec<_>>(),
            "answer": answer,
        });
        out.push_str(&example.to_string());
        out.push('\n');
    }
    out
}

/// The reference mapper, built from the development items only. A held-out
/// item is never an example for a mapper.
#[must_use]
pub fn phrasebook(benchmark: &Benchmark) -> PhrasebookMapper {
    let mut phrases = Vec::new();
    for item in benchmark
        .items
        .iter()
        .filter(|item| item.split == Split::Dev)
    {
        let Some(table) = benchmark.tables.get(&item.vocabulary) else {
            continue;
        };
        let trees = || {
            item.expected
                .accepted
                .iter()
                .map(|reading| reading.proposition.clone())
        };
        let outcome = match item.expected.outcome {
            OutcomeKind::Mapped => match trees().next() {
                Some(proposition) => MapOutcome::Mapped { proposition },
                None => continue,
            },
            OutcomeKind::Ambiguous => MapOutcome::Ambiguous {
                readings: trees().collect(),
            },
            OutcomeKind::Unsupported => MapOutcome::Unsupported {
                reason: item.notes.clone(),
                lacks: item.expected.lacks.clone(),
            },
            OutcomeKind::UnresolvedReference => MapOutcome::UnresolvedReference {
                references: item.expected.references.clone(),
            },
        };
        for statement in &item.statements {
            phrases.push(Phrase {
                language: statement.lang,
                text: statement.text.clone(),
                vocabulary: table.vocabulary.public(),
                outcome: outcome.clone(),
            });
        }
    }
    PhrasebookMapper::new(phrases)
}

/// The counts of `testing.md`, for one split and one language.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Tally {
    pub statements: usize,
    pub counts: BTreeMap<Score, usize>,
}

#[must_use]
pub fn tally(scores: &[StatementScore]) -> BTreeMap<Language, Tally> {
    let mut tallies: BTreeMap<Language, Tally> = BTreeMap::new();
    for score in scores {
        let tally = tallies.entry(score.lang).or_default();
        tally.statements += 1;
        *tally.counts.entry(score.score.clone()).or_default() += 1;
    }
    tallies
}

/// Expressibility: how many items of a split the language can say, and what
/// the others lack.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Expressibility {
    pub items: usize,
    pub expressible: usize,
    pub unresolved_reference: usize,
    pub unsupported: usize,
    pub lacks: BTreeMap<String, usize>,
}

#[must_use]
pub fn expressibility(benchmark: &Benchmark, split: Split) -> Expressibility {
    let mut found = Expressibility::default();
    for item in benchmark.items.iter().filter(|item| item.split == split) {
        found.items += 1;
        match item.expected.outcome {
            OutcomeKind::Mapped | OutcomeKind::Ambiguous => found.expressible += 1,
            OutcomeKind::UnresolvedReference => found.unresolved_reference += 1,
            OutcomeKind::Unsupported => {
                found.unsupported += 1;
                for lack in &item.expected.lacks {
                    *found.lacks.entry(lack.clone()).or_default() += 1;
                }
            }
        }
    }
    found
}

/// Ambiguous items whose accepted readings no probe tells apart: the
/// benchmark calls them materially different and does not yet show it.
#[must_use]
pub fn unseparated(benchmark: &Benchmark, limits: &Limits) -> Vec<String> {
    let mut found = Vec::new();
    for item in &benchmark.items {
        let Some(table) = benchmark.tables.get(&item.vocabulary) else {
            continue;
        };
        let trees = accepted_trees(item);
        for (index, first) in trees.iter().enumerate() {
            for second in trees.iter().skip(index + 1) {
                if !matches!(
                    compare(first, second, table, limits),
                    Likeness::Different(_)
                ) {
                    found.push(item.id.clone());
                }
            }
        }
    }
    found.sort();
    found.dedup();
    found
}
