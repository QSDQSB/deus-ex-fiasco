use crate::load::{SuiteLocation, load_suite};
use crate::run::{FixtureRun, run_fixture};
use crate::schema::{
    Authority, Citation, Language, ReachKind, ReviewerKind, Rule, RuleSource, SourceDoc,
};
use clocktower_domain::{FixtureResult, RuleStatus};
use clocktower_runtime::Playable;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;

#[derive(Clone, Debug)]
pub struct FixtureReport {
    pub id: String,
    pub file: String,
    /// The ruleset it runs against; it is evidence only for that ruleset's
    /// rules (D-arch-general-rules-per-script).
    pub ruleset: String,
    pub rules: Vec<String>,
    pub independent: bool,
    /// True once every rule the fixture is evidence for claims an
    /// implementation. Only then must it pass; before that it documents
    /// expected behaviour.
    pub gating: bool,
    pub run: FixtureRun,
}

/// Which texts a rule rests on. The Chinese passage is added once it has been
/// compared with the English one, so `English` marks a rule still to compare.
/// `InferredEnglish` marks a rule the official English text is silent on: its
/// English wording was inferred from the Chinese passage it also cites.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cites {
    English,
    EnglishAndChinese,
    InferredEnglish,
    HouseRule,
}

#[derive(Clone, Debug)]
pub struct LedgerRow {
    pub id: String,
    pub ruleset: String,
    pub title: String,
    pub status: RuleStatus,
    /// Which pinned texts the rule cites.
    pub cites: Cites,
    /// Who promoted the rule to verified, if anyone has.
    pub reviewed_by: Option<ReviewerKind>,
    /// The worst result among the rule's fixtures, or `Untested` if it has none.
    pub evidence: FixtureResult,
    /// Ids of the fixtures that are evidence for this rule.
    pub fixtures: Vec<String>,
    /// The ruleset cannot reach the rule's situation, and why (D-proc-out-of-reach-rules).
    /// Not evidence: `evidence` is unchanged by it.
    pub out_of_reach: Option<ReachKind>,
    /// The row of a general rule in a script of its `alsoIn`
    /// (D-arch-general-rules-per-script): the id is then shared with the row
    /// of the rule's own `ruleset`, and only the pair of ruleset and id is unique.
    pub also: bool,
}

impl LedgerRow {
    /// The row's name: its id, and its script too where the id has a row in
    /// more than one script.
    pub fn label(&self) -> String {
        if self.also {
            format!("{} in {}", self.id, self.ruleset)
        } else {
            self.id.clone()
        }
    }
}

/// A rule as the ledger keys it: by ruleset, then id
/// (D-arch-general-rules-per-script).
type Key<'a> = (&'a String, &'a String);

#[derive(Clone, Debug)]
pub struct ConformanceReport {
    pub ruleset_version: Option<String>,
    pub rows: Vec<LedgerRow>,
    pub fixtures: Vec<FixtureReport>,
    /// Reasons the registry, the fixtures and the code disagree. Any violation fails the build.
    pub violations: Vec<String>,
    /// Things a reviewer should look at. These never fail the build.
    pub notes: Vec<String>,
}

fn claims_implementation(status: RuleStatus) -> bool {
    match status {
        RuleStatus::ImplementedUnverified | RuleStatus::VerifiedAgainstCases => true,
        RuleStatus::Unimplemented | RuleStatus::UnresolvedRuling => false,
    }
}

fn duplicates<'a>(ids: impl Iterator<Item = &'a String>) -> BTreeSet<&'a String> {
    let mut seen = BTreeSet::new();
    ids.filter(|id| !seen.insert(*id)).collect()
}

fn shown<T: serde::Serialize>(value: T) -> String {
    json!(value).as_str().unwrap_or("?").to_string()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// What is wrong with a pinned source's committed text, if anything.
fn source_text_problem(location: &SuiteLocation, source: &SourceDoc) -> Option<String> {
    let id = &source.id;
    match (&source.file, &source.sha256) {
        (None, None) => None,
        (Some(_), None) => Some(format!("source {id} names a file but records no sha256")),
        (None, Some(_)) => Some(format!("source {id} records a sha256 but names no file")),
        (Some(file), Some(expected)) => match fs::read(location.root.join(file)) {
            Err(_) => Some(format!(
                "source {id} names a file that does not exist: {file}"
            )),
            Ok(bytes) if hex(&Sha256::digest(&bytes)) != *expected => Some(format!(
                "source {id}: {file} does not match the recorded sha256; the pinned text was changed"
            )),
            Ok(_) => None,
        },
    }
}

/// Why `citation` cannot stand as a rule's passage in `language`, if it cannot.
fn citation_problem(
    sources: &BTreeMap<&String, &SourceDoc>,
    citation: &Citation,
    language: Language,
) -> Option<String> {
    let name = &citation.r#ref;
    match sources
        .get(name)
        .map(|source| (source.authority, source.language))
    {
        None => Some(format!(
            "cites source \"{name}\", which is not in sources.yaml"
        )),
        Some((Authority::Guidance, _)) => Some(format!(
            "cites source \"{name}\", which is guidance and cannot justify a rule"
        )),
        Some((Authority::Crosscheck, _)) => Some(format!(
            "cites source \"{name}\", which is a cross-check copy and cannot justify a rule"
        )),
        Some((Authority::Official | Authority::Inferred, pinned)) => match (language, pinned) {
            (Language::En, Language::En) | (Language::Zh, Language::Zh) => None,
            (Language::En, Language::Zh) => Some(format!(
                "cites \"{name}\" as its source, but that text is Chinese; the Chinese passage goes in sourceZh"
            )),
            (Language::Zh, Language::En) => Some(format!(
                "cites \"{name}\" as its Chinese source, but that text is English"
            )),
        },
    }
}

/// Run every fixture and hold the registry to its own claims. A rule's status
/// is a claim about evidence, and this is where the claim is checked: a status
/// the fixtures do not support is a violation, not a warning.
pub fn run_conformance(
    location: &SuiteLocation,
    rulesets: &[Box<dyn Playable>],
) -> ConformanceReport {
    let suite = load_suite(location);
    let mut violations = suite.problems.clone();
    let mut notes = Vec::new();
    let rules: BTreeMap<Key, &Rule> = suite
        .rules
        .iter()
        .map(|(_, r)| ((&r.ruleset, &r.id), r))
        .collect();
    let sources: BTreeMap<&String, &SourceDoc> = suite
        .sources
        .sources
        .iter()
        .map(|source| (&source.id, source))
        .collect();
    // The official Chinese source an inferred English text renders, by the
    // inferred text's id.
    let rendered = |name: &String| {
        sources
            .get(name)
            .filter(|source| source.authority == Authority::Inferred)
            .map(|source| source.inferred_from.as_ref())
    };
    for source in &suite.sources.sources {
        let id = &source.id;
        match (source.authority, &source.inferred_from) {
            (Authority::Inferred, None) => violations.push(format!(
                "source {id} is inferred but does not say which Chinese source it is inferredFrom"
            )),
            (Authority::Inferred, Some(origin)) => {
                let official_chinese = sources.get(origin).is_some_and(|origin| {
                    origin.authority == Authority::Official && origin.language == Language::Zh
                });
                if !official_chinese {
                    violations.push(format!(
                        "source {id} is inferredFrom \"{origin}\", which is not an official Chinese source"
                    ));
                }
                if source.language != Language::En {
                    violations.push(format!("source {id} is inferred, so it must be English"));
                }
            }
            (Authority::Official | Authority::Guidance | Authority::Crosscheck, Some(_)) => {
                violations.push(format!(
                    "source {id} says inferredFrom but is not an inferred text"
                ))
            }
            (Authority::Official | Authority::Guidance | Authority::Crosscheck, None) => {}
        }
    }

    for id in duplicates(suite.sources.sources.iter().map(|source| &source.id)) {
        violations.push(format!("source {id} is pinned more than once"));
    }
    violations.extend(
        suite
            .sources
            .sources
            .iter()
            .filter_map(|source| source_text_problem(location, source)),
    );

    let mut seen = BTreeSet::new();
    for (_, rule) in &suite.rules {
        if !seen.insert((&rule.ruleset, &rule.id)) {
            violations.push(format!(
                "rule {} is registered more than once",
                rule.label()
            ));
        }
    }
    for id in duplicates(suite.fixtures.iter().map(|(_, fixture)| &fixture.id)) {
        violations.push(format!("fixture id {id} is used more than once"));
    }
    if !suite.rules.is_empty() && suite.sources.ruleset_version.is_none() {
        violations.push(String::from(
            "rules are registered but sources.yaml pins no rulesetVersion",
        ));
    }

    // A script of `alsoIn` must be a ruleset: one that can be played, or one some
    // entry is registered for (D-arch-general-rules-per-script).
    let known: BTreeSet<&str> = rulesets
        .iter()
        .map(|r| r.id())
        .chain(
            suite
                .rules
                .iter()
                .filter(|(_, r)| !r.also)
                .map(|(_, r)| r.ruleset.as_str()),
        )
        .collect();
    for (_, rule) in suite.rules.iter().filter(|(_, r)| r.also) {
        if !known.contains(rule.ruleset.as_str()) {
            violations.push(format!(
                "rule {} lists alsoIn {}, which is no ruleset",
                rule.id, rule.ruleset
            ));
        }
    }
    for (_, rule) in &suite.rules {
        let (id, status) = (rule.label(), shown(rule.status));
        let english = match &rule.source {
            RuleSource::Cited(citation) => citation_problem(&sources, citation, Language::En),
            RuleSource::Local(_) => None,
        };
        // An inferred English text stands only beside the Chinese passage it renders.
        let unanchored = match &rule.source {
            RuleSource::Cited(citation) => match rendered(&citation.r#ref) {
                Some(origin) => {
                    let cited = rule.source_zh.as_ref().map(|zh| &zh.r#ref);
                    (cited != origin).then(|| {
                        format!(
                            "rests on \"{}\", which is inferred from the Chinese text, so its sourceZh must cite \"{}\"",
                            citation.r#ref,
                            origin.map_or("?", String::as_str)
                        )
                    })
                }
                None => None,
            },
            RuleSource::Local(_) => None,
        };
        let chinese = rule
            .source_zh
            .as_ref()
            .and_then(|citation| citation_problem(&sources, citation, Language::Zh));
        // The text is shared by every script's copy, so it is checked once.
        if !rule.also {
            violations.extend(
                [english, chinese, unanchored]
                    .into_iter()
                    .flatten()
                    .map(|problem| format!("rule {id} {problem}")),
            );
        }
        if claims_implementation(rule.status) {
            match &rule.implementation {
                None => {
                    violations.push(format!("rule {id} is {status} but names no implementation"))
                }
                Some(path) if !location.root.join(path).is_file() => violations.push(format!(
                    "rule {id} names an implementation that does not exist: {path}"
                )),
                Some(_) => {}
            }
        }
        if rule.status == RuleStatus::UnresolvedRuling && rule.unresolved.is_none() {
            violations.push(format!(
                "rule {id} is UNRESOLVED_RULING but does not say what is unresolved"
            ));
        }
        match (rule.status, &rule.review) {
            (RuleStatus::VerifiedAgainstCases, None) => violations.push(format!(
                "rule {id} is VERIFIED_AGAINST_CASES but records no review"
            )),
            (RuleStatus::VerifiedAgainstCases, Some(_)) => {}
            (
                RuleStatus::Unimplemented
                | RuleStatus::ImplementedUnverified
                | RuleStatus::UnresolvedRuling,
                Some(_),
            ) => violations.push(format!(
                "rule {id} records a review but is {status}; a review belongs to a verified rule"
            )),
            (
                RuleStatus::Unimplemented
                | RuleStatus::ImplementedUnverified
                | RuleStatus::UnresolvedRuling,
                None,
            ) => {}
        }
    }

    // The rules a fixture of each ruleset may cite: those that apply to it.
    let mut registered: BTreeMap<&String, BTreeSet<String>> = BTreeMap::new();
    for (ruleset, id) in rules.keys() {
        registered.entry(ruleset).or_default().insert((*id).clone());
    }
    let none = BTreeSet::new();
    let fixtures: Vec<FixtureReport> = suite
        .fixtures
        .iter()
        .map(|(file, fixture)| {
            for id in &fixture.rules {
                if rules.contains_key(&(&fixture.ruleset, id)) {
                    continue;
                }
                let elsewhere: Vec<&str> = rules
                    .keys()
                    .filter(|(_, other)| *other == id)
                    .map(|(ruleset, _)| ruleset.as_str())
                    .collect();
                violations.push(if elsewhere.is_empty() {
                    format!(
                        "fixture {} cites rule {id}, which is not registered",
                        fixture.id
                    )
                } else {
                    format!(
                        "fixture {} is for {} but cites {id} of {}",
                        fixture.id,
                        fixture.ruleset,
                        elsewhere.join(", ")
                    )
                });
            }
            let ruleset = rulesets.iter().find(|r| r.id() == fixture.ruleset);
            let cited = registered.get(&fixture.ruleset).unwrap_or(&none);
            FixtureReport {
                id: fixture.id.clone(),
                file: file.clone(),
                ruleset: fixture.ruleset.clone(),
                rules: fixture.rules.clone(),
                independent: fixture.provenance.independent,
                gating: fixture.rules.iter().all(|id| {
                    rules
                        .get(&(&fixture.ruleset, id))
                        .is_some_and(|rule| claims_implementation(rule.status))
                }),
                run: run_fixture(fixture, ruleset.map(|r| r.as_ref()), cited),
            }
        })
        .collect();

    let rows = suite
        .rules
        .iter()
        .map(|(_, rule)| {
            let (id, status) = (rule.label(), shown(rule.status));
            let own: Vec<&FixtureReport> = fixtures
                .iter()
                .filter(|f| f.ruleset == rule.ruleset && f.rules.contains(&rule.id))
                .collect();
            let has = |result| own.iter().any(|f| f.run.result == result);
            let evidence = if own.is_empty() {
                FixtureResult::Untested
            } else if has(FixtureResult::Fail) {
                FixtureResult::Fail
            } else if has(FixtureResult::Unsupported) {
                FixtureResult::Unsupported
            } else {
                FixtureResult::Pass
            };

            if claims_implementation(rule.status) {
                for fixture in &own {
                    if fixture.gating && fixture.run.result != FixtureResult::Pass {
                        violations.push(format!(
                            "rule {id} is {status} but fixture {} is {}",
                            fixture.id,
                            shown(fixture.run.result)
                        ));
                    }
                }
            }
            let independent_pass = own
                .iter()
                .any(|f| f.gating && f.independent && f.run.result == FixtureResult::Pass);
            let all_pass = !own.is_empty() && evidence == FixtureResult::Pass;
            match rule.status {
                RuleStatus::VerifiedAgainstCases if !independent_pass => violations.push(format!(
                    "rule {id} is VERIFIED_AGAINST_CASES without a passing independent fixture"
                )),
                RuleStatus::ImplementedUnverified if independent_pass => notes.push(format!(
                    "rule {id} has passing independent evidence and can be reviewed for VERIFIED_AGAINST_CASES"
                )),
                RuleStatus::Unimplemented if all_pass => notes.push(format!(
                    "rule {id} is UNIMPLEMENTED yet all its fixtures pass; its status may be out of date"
                )),
                RuleStatus::Unimplemented
                | RuleStatus::ImplementedUnverified
                | RuleStatus::VerifiedAgainstCases
                | RuleStatus::UnresolvedRuling => {}
            }
            LedgerRow {
                id: rule.id.clone(),
                ruleset: rule.ruleset.clone(),
                title: rule.title.clone(),
                status: rule.status,
                cites: match (&rule.source, &rule.source_zh) {
                    (RuleSource::Local(_), _) => Cites::HouseRule,
                    (RuleSource::Cited(citation), _) if rendered(&citation.r#ref).is_some() => {
                        Cites::InferredEnglish
                    }
                    (RuleSource::Cited(_), Some(_)) => Cites::EnglishAndChinese,
                    (RuleSource::Cited(_), None) => Cites::English,
                },
                reviewed_by: rule.review.as_ref().map(|review| review.by),
                evidence,
                fixtures: own.iter().map(|f| f.id.clone()).collect(),
                out_of_reach: rule.out_of_reach.as_ref().map(|o| o.kind),
                also: rule.also,
            }
        })
        .collect();
    violations.extend(reach_problems(&rules, &fixtures));

    ConformanceReport {
        ruleset_version: suite.sources.ruleset_version,
        rows,
        fixtures,
        violations,
        notes,
    }
}

/// What is wrong with the out-of-reach claims (D-proc-out-of-reach-rules): a
/// claim is never evidence, so it may not sit on a rule that claims code or
/// that a fixture tests, and what it rests on must itself be built and passing.
fn reach_problems(rules: &BTreeMap<Key, &Rule>, fixtures: &[FixtureReport]) -> Vec<String> {
    let mut found = Vec::new();
    for ((ruleset, _), rule) in rules {
        let Some(claim) = &rule.out_of_reach else {
            continue;
        };
        let id = rule.label();
        if claims_implementation(rule.status) {
            found.push(format!(
                "rule {id} is {} but marked out of reach; an out-of-reach rule claims no implementation",
                shown(rule.status)
            ));
        }
        if claim.because.trim().is_empty() {
            found.push(format!(
                "rule {id} is out of reach but says nothing in \"because\""
            ));
        }
        if claim.closed_by.is_empty() {
            found.push(format!(
                "rule {id} is out of reach but names no rule in \"closedBy\""
            ));
        }
        for closer in &claim.closed_by {
            match rules.get(&(ruleset, closer)) {
                None => found.push(format!(
                    "rule {id} is closed off by {closer}, which is not registered"
                )),
                Some(other)
                    if other.out_of_reach.is_some() || !claims_implementation(other.status) =>
                {
                    found.push(format!(
                        "rule {id} is closed off by {closer}, which is not implemented or is itself out of reach"
                    ));
                }
                Some(_) => {}
            }
        }
        if claim.kind == ReachKind::Refused && claim.witnesses.is_empty() {
            found.push(format!(
                "rule {id} is out of reach as refused but names no witness fixture showing the refusal"
            ));
        }
        for witness in &claim.witnesses {
            match fixtures.iter().find(|f| &f.id == witness) {
                None => found.push(format!(
                    "rule {id} names witness {witness}, which is not a fixture"
                )),
                Some(f) => {
                    let same_ruleset = &f.ruleset == *ruleset
                        && f.rules.iter().all(|r| rules.contains_key(&(ruleset, r)));
                    if !(f.independent
                        && f.gating
                        && same_ruleset
                        && f.run.result == FixtureResult::Pass)
                    {
                        found.push(format!(
                            "rule {id} names witness {witness}, which is not an independent, gating, passing fixture of {}",
                            rule.ruleset
                        ));
                    }
                }
            }
        }
        for fixture in fixtures
            .iter()
            .filter(|f| &f.ruleset == *ruleset && f.rules.contains(&rule.id))
        {
            found.push(format!(
                "fixture {} cites {id}, which is marked out of reach; a case would show it can be reached",
                fixture.id
            ));
        }
    }
    found
}

fn tally(values: impl Iterator<Item = String>) -> String {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for value in values {
        match counts.iter_mut().find(|(seen, _)| *seen == value) {
            Some((_, count)) => *count += 1,
            None => counts.push((value, 1)),
        }
    }
    let parts: Vec<String> = counts.iter().map(|(v, n)| format!("{v} {n}")).collect();
    parts.join(", ")
}

fn reach(kind: ReachKind) -> &'static str {
    match kind {
        ReachKind::Script => "script",
        ReachKind::Refused => "refused",
    }
}

/// The coverage ledger as plain text.
pub fn format_ledger(report: &ConformanceReport) -> String {
    let mut out = vec![
        format!(
            "Ruleset version: {}",
            report.ruleset_version.as_deref().unwrap_or("not pinned")
        ),
        String::new(),
    ];
    if report.rows.is_empty() {
        out.push(String::from("No rules are registered."));
    } else {
        let status = |row: &LedgerRow| {
            let status = match row.reviewed_by {
                Some(ReviewerKind::Human) => format!("{} (human)", shown(row.status)),
                Some(ReviewerKind::Agent) => format!("{} (agent)", shown(row.status)),
                None => shown(row.status),
            };
            match row.out_of_reach {
                Some(kind) => format!("{status}, out of reach ({})", reach(kind)),
                None => status,
            }
        };
        let cites = |row: &LedgerRow| {
            String::from(match row.cites {
                Cites::English => "en only",
                Cites::EnglishAndChinese => "en+zh",
                Cites::InferredEnglish => "zh (en inferred)",
                Cites::HouseRule => "house rule",
            })
        };
        let width = |pick: &dyn Fn(&LedgerRow) -> String| {
            report.rows.iter().map(|r| pick(r).len()).max().unwrap_or(0)
        };
        let (ids, statuses, cited) = (width(&LedgerRow::label), width(&status), width(&cites));
        for row in &report.rows {
            out.push(format!(
                "{:ids$}  {:statuses$}  {:11}  {} fixture(s)  {:cited$}  {}",
                row.label(),
                status(row),
                shown(row.evidence),
                row.fixtures.len(),
                cites(row),
                row.title
            ));
        }
        out.push(String::new());
        out.push(format!(
            "Status:   {}",
            tally(report.rows.iter().map(status))
        ));
        out.push(format!(
            "Evidence: {}",
            tally(report.rows.iter().map(|row| shown(row.evidence)))
        ));
        out.push(format!(
            "Sources:  {}",
            tally(report.rows.iter().map(cites))
        ));
        let marked: Vec<String> = report
            .rows
            .iter()
            .filter_map(|row| row.out_of_reach.map(|kind| String::from(reach(kind))))
            .collect();
        if !marked.is_empty() {
            // Not evidence: these rules are counted UNTESTED above as well.
            out.push(format!(
                "Out of reach (not evidence): {}",
                tally(marked.into_iter())
            ));
        }
    }

    let not_passing: Vec<&FixtureReport> = report
        .fixtures
        .iter()
        .filter(|f| f.run.result != FixtureResult::Pass)
        .collect();
    if !not_passing.is_empty() {
        out.extend([String::new(), String::from("Fixtures not passing:")]);
        for fixture in not_passing {
            out.push(format!(
                "  {}  {}{}",
                shown(fixture.run.result),
                fixture.id,
                if fixture.gating { "" } else { "  (not gating)" }
            ));
            out.extend(fixture.run.failures.iter().map(|f| format!("      {f}")));
        }
    }
    for (title, items) in [("Notes", &report.notes), ("Violations", &report.violations)] {
        if !items.is_empty() {
            out.extend([String::new(), format!("{title}:")]);
            out.extend(items.iter().map(|item| format!("  {item}")));
        }
    }
    out.join("\n")
}

/// For use in a test: fail, printing the ledger, unless the registry, the
/// fixtures and the code agree.
pub fn assert_conformance(
    location: &SuiteLocation,
    rulesets: &[Box<dyn Playable>],
) -> ConformanceReport {
    let report = run_conformance(location, rulesets);
    assert!(
        report.violations.is_empty(),
        "the registry, the fixtures and the code disagree\n\n{}\n",
        format_ledger(&report)
    );
    report
}
