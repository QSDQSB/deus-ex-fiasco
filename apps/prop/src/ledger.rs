//! The review records of the evaluation fixtures and the status they give
//! each subject (`specs/phase2/testing.md`, "Review of the evaluation
//! fixtures"). A record is a reviewer's; this only reads it, checks that it is
//! well formed, stamps the files it names, and works out the status. It
//! decides nothing about whether a fixture is right.

use crate::fixtures::{CaseReport, Run, yaml_files};
use clocktower_propositions::ast::OPS;
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// The sections of `proposition-language.md` a review may speak for, and the
/// Trouble Brewing context of `integration-contract.md` §7.
pub const SECTIONS: [&str; 12] = [
    "section.2.2",
    "section.2.3",
    "section.4",
    "section.5.1",
    "section.5.2",
    "section.5.3",
    "section.5.4",
    "section.5.5",
    "section.5.6",
    "section.5.7",
    "section.6",
    "section.7",
];
pub const CONTEXTS: [&str; 1] = ["context.tb"];

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ReviewerKind {
    Agent,
    Human,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reviewer {
    pub kind: ReviewerKind,
    pub name: String,
}

/// A file the review read, with the digest of its bytes once stamped.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Read {
    pub path: String,
    pub fnv: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum FindingKind {
    Wrong,
    Unsupported,
    UnclearSpec,
    Weak,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub case: String,
    pub kind: FindingKind,
    pub note: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Judgement {
    Agrees,
    Disagrees,
    Insufficient,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubjectVerdict {
    pub subject: String,
    pub verdict: Judgement,
    #[serde(default)]
    pub cases: Vec<String>,
    pub note: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    pub id: String,
    pub reviewer: Reviewer,
    pub date: String,
    pub documents: Vec<Read>,
    pub files: Vec<Read>,
    #[serde(default)]
    pub findings: Vec<Finding>,
    pub subjects: Vec<SubjectVerdict>,
}

impl Review {
    fn reads(&self) -> impl Iterator<Item = &Read> {
        self.documents.iter().chain(&self.files)
    }
}

/// Every subject, in the order the ledger prints them.
#[must_use]
pub fn subjects() -> Vec<String> {
    OPS.iter()
        .map(|op| format!("op.{op}"))
        .chain(SECTIONS.iter().map(|section| String::from(*section)))
        .chain(CONTEXTS.iter().map(|context| String::from(*context)))
        .collect()
}

/// The 64-bit FNV-1a digest of a file's bytes, as 16 hex digits.
#[must_use]
pub fn fnv(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

fn digest(root: &Path, path: &str) -> Option<String> {
    fs::read(root.join(path)).ok().map(|bytes| fnv(&bytes))
}

/// Every record under `dir`, in name order; none if the directory is absent.
pub fn load_reviews(dir: &Path) -> Result<Vec<Review>, Vec<String>> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let files = yaml_files(dir).map_err(|error| vec![error])?;
    let mut reviews = Vec::new();
    let mut errors = Vec::new();
    for path in files {
        match fs::read_to_string(&path)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                serde_saphyr::from_str::<Review>(&text).map_err(|error| error.to_string())
            }) {
            Ok(review) => reviews.push(review),
            Err(error) => errors.push(format!("{}: {error}", path.display())),
        }
    }
    if errors.is_empty() {
        Ok(reviews)
    } else {
        Err(errors)
    }
}

fn key(report: &CaseReport) -> String {
    format!("{}/{}", report.fixture, report.case)
}

/// The `op` of every node of a valid case's tree.
fn ops(report: &CaseReport) -> BTreeSet<String> {
    fn walk(value: &Value, found: &mut BTreeSet<String>) {
        match value {
            Value::Object(fields) => {
                if let Some(Value::String(op)) = fields.get("op") {
                    found.insert(op.clone());
                }
                fields.values().for_each(|field| walk(field, found));
            }
            Value::Array(items) => items.iter().for_each(|item| walk(item, found)),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }
    let mut found = BTreeSet::new();
    if let Some((tree, _)) = &report.rendered
        && let Ok(value) = serde_json::from_str::<Value>(tree)
    {
        walk(&value, &mut found);
    }
    found
}

/// What is wrong with the records as records: unknown subjects or cases,
/// missing stamps, ids used twice. Empty means well formed.
#[must_use]
pub fn check(reviews: &[Review], run: &Run, root: &Path) -> Vec<String> {
    let cases: BTreeSet<String> = run.reports.iter().map(key).collect();
    let known: BTreeSet<String> = subjects().into_iter().collect();
    let mut ids = BTreeSet::new();
    let mut errors = Vec::new();
    for review in reviews {
        let at = &review.id;
        if !ids.insert(at.clone()) {
            errors.push(format!("{at}: the review id is used twice"));
        }
        if !at.starts_with("review.") {
            errors.push(format!("{at}: a review id begins with review."));
        }
        if review.reviewer.name.trim().is_empty() {
            errors.push(format!("{at}: the reviewer has no name"));
        }
        if review.files.is_empty() {
            errors.push(format!("{at}: the review names no fixture file"));
        }
        for read in review.reads() {
            if !root.join(&read.path).is_file() {
                errors.push(format!("{at}: {} is not a file", read.path));
            }
            if read.fnv.is_none() {
                errors.push(format!(
                    "{at}: {} is not stamped (cargo prop ledger --stamp)",
                    read.path
                ));
            }
        }
        for finding in &review.findings {
            if !cases.contains(&finding.case) {
                errors.push(format!("{at}: no case {}", finding.case));
            }
        }
        for verdict in &review.subjects {
            if !known.contains(&verdict.subject) {
                errors.push(format!("{at}: no subject {}", verdict.subject));
            }
            for case in &verdict.cases {
                if !cases.contains(case) {
                    errors.push(format!("{at}: {}: no case {case}", verdict.subject));
                }
            }
            if verdict.verdict == Judgement::Agrees && verdict.cases.is_empty() {
                errors.push(format!(
                    "{at}: {} agrees and cites no case",
                    verdict.subject
                ));
            }
        }
    }
    errors
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Untested,
    Unreviewed,
    Verified,
    Stale,
    Disputed,
}

impl Status {
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Untested => "UNTESTED",
            Self::Unreviewed => "UNREVIEWED",
            Self::Verified => "VERIFIED",
            Self::Stale => "STALE",
            Self::Disputed => "DISPUTED",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Line {
    pub subject: String,
    pub status: Status,
    /// Independent valid cases that bear on the subject.
    pub cases: usize,
    /// The reviews behind the status.
    pub reviews: Vec<String>,
}

/// Whether a file or document a review names has changed since it was
/// stamped. An unstamped review counts as changed: it names nothing yet.
fn stale(review: &Review, root: &Path) -> bool {
    review
        .reads()
        .any(|read| read.fnv.is_none() || read.fnv != digest(root, &read.path))
}

fn stamped(review: &Review) -> bool {
    review.reads().all(|read| read.fnv.is_some())
}

/// The status of every subject. An unstamped review counts for nothing.
#[must_use]
pub fn ledger(reviews: &[Review], run: &Run, root: &Path) -> Vec<Line> {
    let by_key: BTreeMap<String, &CaseReport> = run
        .reports
        .iter()
        .map(|report| (key(report), report))
        .collect();
    let fresh: Vec<&Review> = reviews
        .iter()
        .filter(|review| !stale(review, root))
        .collect();
    subjects()
        .into_iter()
        .map(|subject| {
            // The cases that bear on it: for an operator, every independent
            // valid case that uses it; otherwise the cases reviews cite.
            let bearing: BTreeSet<String> = match subject.strip_prefix("op.") {
                Some(op) => run
                    .reports
                    .iter()
                    .filter(|report| report.independent && ops(report).contains(op))
                    .map(key)
                    .collect(),
                None => reviews
                    .iter()
                    .flat_map(|review| &review.subjects)
                    .filter(|verdict| verdict.subject == subject)
                    .flat_map(|verdict| verdict.cases.iter().cloned())
                    .filter(|case| by_key.get(case).is_some_and(|report| report.independent))
                    .collect(),
            };
            let verdicts = |review: &Review| -> Vec<Judgement> {
                review
                    .subjects
                    .iter()
                    .filter(|verdict| verdict.subject == subject)
                    .map(|verdict| verdict.verdict)
                    .collect()
            };
            let disputing: Vec<String> = fresh
                .iter()
                .filter(|review| {
                    verdicts(review).contains(&Judgement::Disagrees)
                        || review.findings.iter().any(|finding| {
                            matches!(finding.kind, FindingKind::Wrong | FindingKind::Unsupported)
                                && bearing.contains(&finding.case)
                        })
                })
                .map(|review| review.id.clone())
                .collect();
            let verifying: Vec<String> = fresh
                .iter()
                .filter(|review| {
                    review.subjects.iter().any(|verdict| {
                        verdict.subject == subject
                            && verdict.verdict == Judgement::Agrees
                            && !verdict.cases.is_empty()
                            && verdict.cases.iter().all(|case| {
                                by_key.get(case).is_some_and(|report| {
                                    report.independent && report.failures.is_empty()
                                })
                            })
                    })
                })
                .map(|review| review.id.clone())
                .collect();
            let stale_agreeing: Vec<String> = reviews
                .iter()
                .filter(|review| {
                    stamped(review)
                        && stale(review, root)
                        && verdicts(review).contains(&Judgement::Agrees)
                })
                .map(|review| review.id.clone())
                .collect();
            let (status, behind) = if !disputing.is_empty() {
                (Status::Disputed, disputing)
            } else if !verifying.is_empty() {
                (Status::Verified, verifying)
            } else if !stale_agreeing.is_empty() {
                (Status::Stale, stale_agreeing)
            } else if bearing.is_empty() {
                (Status::Untested, Vec::new())
            } else {
                (Status::Unreviewed, Vec::new())
            };
            Line {
                subject,
                status,
                cases: bearing.len(),
                reviews: behind,
            }
        })
        .collect()
}

/// Replace every `fnv: null` of a record with the digest of the file named
/// by the nearest `path:` before it, and check that the result is a stamped
/// record. Returns the new text; the caller writes it.
pub fn stamp(text: &str, root: &Path) -> Result<String, String> {
    let mut path: Option<String> = None;
    let mut out = String::new();
    for line in text.lines() {
        if let Some(start) = line.find("path:") {
            let rest = &line[start + "path:".len()..];
            let end = rest.find([',', '}']).unwrap_or(rest.len());
            path = Some(
                rest[..end]
                    .trim()
                    .trim_matches(|c| c == '"' || c == '\'')
                    .to_owned(),
            );
        }
        let mut line = line.to_owned();
        if let Some(at) = line.find("fnv: null") {
            let named = path
                .as_deref()
                .ok_or_else(|| String::from("an fnv with no path before it"))?;
            let hex = digest(root, named).ok_or_else(|| format!("{named} cannot be read"))?;
            line.replace_range(at..at + "fnv: null".len(), &format!("fnv: \"{hex}\""));
        }
        out.push_str(&line);
        out.push('\n');
    }
    let review: Review = serde_saphyr::from_str(&out).map_err(|error| error.to_string())?;
    if stale(&review, root) {
        return Err(String::from(
            "the stamped record does not match the files it names",
        ));
    }
    Ok(out)
}
