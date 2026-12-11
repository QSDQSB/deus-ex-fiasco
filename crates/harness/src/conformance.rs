use crate::load::{SuiteLocation, load_suite};
use crate::run::{FixtureRun, run_fixture};
use crate::schema::{Authority, ReviewerKind, Rule, RuleSource};
use clocktower_domain::{FixtureResult, RuleStatus};
use clocktower_runtime::Playable;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub struct FixtureReport {
    pub id: String,
    pub file: String,
    pub rules: Vec<String>,
    pub independent: bool,
    /// True once every rule the fixture is evidence for claims an
    /// implementation. Only then must it pass; before that it documents
    /// expected behaviour.
    pub gating: bool,
    pub run: FixtureRun,
}

#[derive(Clone, Debug)]
pub struct LedgerRow {
    pub id: String,
    pub ruleset: String,
    pub title: String,
    pub status: RuleStatus,
    /// Who promoted the rule to verified, if anyone has.
    pub reviewed_by: Option<ReviewerKind>,
    /// The worst result among the rule's fixtures, or `Untested` if it has none.
    pub evidence: FixtureResult,
    /// Ids of the fixtures that are evidence for this rule.
    pub fixtures: Vec<String>,
}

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
    let rules: BTreeMap<&String, &Rule> = suite.rules.iter().map(|(_, r)| (&r.id, r)).collect();
    let sources: BTreeMap<&String, Authority> = suite
        .sources
        .sources
        .iter()
        .map(|source| (&source.id, source.authority))
        .collect();

    for id in duplicates(suite.rules.iter().map(|(_, rule)| &rule.id)) {
        violations.push(format!("rule {id} is registered more than once"));
    }
    for id in duplicates(suite.fixtures.iter().map(|(_, fixture)| &fixture.id)) {
        violations.push(format!("fixture id {id} is used more than once"));
    }
    if !suite.rules.is_empty() && suite.sources.ruleset_version.is_none() {
        violations.push(String::from(
            "rules are registered but sources.yaml pins no rulesetVersion",
        ));
    }

    for (_, rule) in &suite.rules {
        let (id, status) = (&rule.id, shown(rule.status));
        if let RuleSource::Cited(citation) = &rule.source {
            match sources.get(&citation.r#ref) {
                None => violations.push(format!(
                    "rule {id} cites source \"{}\", which is not in sources.yaml",
                    citation.r#ref
                )),
                Some(Authority::Guidance) => violations.push(format!(
                    "rule {id} cites source \"{}\", which is guidance and cannot justify a rule",
                    citation.r#ref
                )),
                Some(Authority::Crosscheck) => violations.push(format!(
                    "rule {id} cites source \"{}\", which is a cross-check copy and cannot justify a rule",
                    citation.r#ref
                )),
                Some(Authority::Official) => {}
            }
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

    let registered: BTreeSet<String> = rules.keys().map(|id| (*id).clone()).collect();
    let fixtures: Vec<FixtureReport> = suite
        .fixtures
        .iter()
        .map(|(file, fixture)| {
            for id in &fixture.rules {
                match rules.get(id) {
                    None => violations.push(format!(
                        "fixture {} cites rule {id}, which is not registered",
                        fixture.id
                    )),
                    Some(rule) if rule.ruleset != fixture.ruleset => violations.push(format!(
                        "fixture {} is for {} but cites {id} of {}",
                        fixture.id, fixture.ruleset, rule.ruleset
                    )),
                    Some(_) => {}
                }
            }
            let ruleset = rulesets.iter().find(|r| r.id() == fixture.ruleset);
            FixtureReport {
                id: fixture.id.clone(),
                file: file.clone(),
                rules: fixture.rules.clone(),
                independent: fixture.provenance.independent,
                gating: fixture.rules.iter().all(|id| {
                    rules
                        .get(id)
                        .is_some_and(|rule| claims_implementation(rule.status))
                }),
                run: run_fixture(fixture, ruleset.map(|r| r.as_ref()), &registered),
            }
        })
        .collect();

    let rows = suite
        .rules
        .iter()
        .map(|(_, rule)| {
            let (id, status) = (&rule.id, shown(rule.status));
            let own: Vec<&FixtureReport> =
                fixtures.iter().filter(|f| f.rules.contains(id)).collect();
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
                id: id.clone(),
                ruleset: rule.ruleset.clone(),
                title: rule.title.clone(),
                status: rule.status,
                reviewed_by: rule.review.as_ref().map(|review| review.by),
                evidence,
                fixtures: own.iter().map(|f| f.id.clone()).collect(),
            }
        })
        .collect();

    ConformanceReport {
        ruleset_version: suite.sources.ruleset_version,
        rows,
        fixtures,
        violations,
        notes,
    }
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
        let status = |row: &LedgerRow| match row.reviewed_by {
            Some(ReviewerKind::Human) => format!("{} (human)", shown(row.status)),
            Some(ReviewerKind::Agent) => format!("{} (agent)", shown(row.status)),
            None => shown(row.status),
        };
        let width = |pick: &dyn Fn(&LedgerRow) -> String| {
            report.rows.iter().map(|r| pick(r).len()).max().unwrap_or(0)
        };
        let (ids, statuses) = (width(&|row| row.id.clone()), width(&status));
        for row in &report.rows {
            out.push(format!(
                "{:ids$}  {:statuses$}  {:11}  {} fixture(s)  {}",
                row.id,
                status(row),
                shown(row.evidence),
                row.fixtures.len(),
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
