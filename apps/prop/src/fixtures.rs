//! The evaluation fixtures (`specs/phase2/testing.md`): each file states a
//! scenario and cases worked by hand from the specification, and this runs
//! them. An expectation is compared, never adjusted; the invariants are
//! checked on every case whether or not it asks.

use crate::world::World;
use clocktower_propositions::{
    Bilingual, DiagnosticCode, Evaluation, Expr, Issue, Limits, Scenario, Verdict, evaluate, parse,
    parse_value, render_both,
};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    pub independent: bool,
    pub basis: String,
}

/// A fixture file as written: exactly one of `scenario` and `game`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FixtureFile {
    id: String,
    title: String,
    provenance: Provenance,
    #[serde(default)]
    assumptions: Vec<String>,
    #[serde(default)]
    scenario: Option<Scenario>,
    /// A saved game, by its path from the fixture's own directory.
    #[serde(default)]
    game: Option<String>,
    cases: Vec<Case>,
}

#[derive(Clone, Debug)]
pub struct Fixture {
    pub id: String,
    pub title: String,
    pub provenance: Provenance,
    pub assumptions: Vec<String>,
    /// The scenario, or the recorded game read through the adapter.
    pub world: World,
    pub cases: Vec<Case>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub name: String,
    /// The proposition as a tree.
    #[serde(default)]
    pub proposition: Option<Value>,
    /// Or as text, for what cannot be written as a tree at all.
    #[serde(default)]
    pub raw: Option<String>,
    pub expect: Expect,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expect {
    #[serde(default)]
    pub verdict: Option<Verdict>,
    #[serde(default)]
    pub invalid: Option<Vec<DiagnosticCode>>,
    #[serde(default)]
    pub issues: Option<Vec<Value>>,
    #[serde(default)]
    pub absorbed: Option<Vec<Value>>,
    #[serde(default)]
    pub moments: Option<Vec<Value>>,
    #[serde(default)]
    pub rendering: Option<Bilingual>,
}

/// What one case did, and every way it fell short. Empty `failures` is a pass.
#[derive(Clone, Debug)]
pub struct CaseReport {
    pub fixture: String,
    pub case: String,
    pub independent: bool,
    pub failures: Vec<String>,
    /// The tree and its renderings, when it was a valid proposition.
    pub rendered: Option<(String, Bilingual)>,
}

/// Every `.yaml` file under `dir`, in name order.
pub fn yaml_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    let entries = fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    for entry in entries {
        let path = entry.map_err(|error| error.to_string())?.path();
        if path.is_dir() {
            files.extend(yaml_files(&path)?);
        } else if path
            .extension()
            .is_some_and(|extension| extension == "yaml")
        {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

pub fn load(path: &Path) -> Result<Fixture, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let file: FixtureFile =
        serde_saphyr::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))?;
    let world = match (file.scenario, file.game) {
        (Some(scenario), None) => {
            scenario.check().map_err(|found| {
                format!(
                    "{}: the scenario contradicts itself: {}",
                    path.display(),
                    found.join("; ")
                )
            })?;
            World::Scenario(Box::new(scenario))
        }
        (None, Some(game)) => {
            let saved = path.parent().unwrap_or(Path::new(".")).join(game);
            World::game(&saved).map_err(|error| format!("{}: {error}", path.display()))?
        }
        (Some(_), Some(_)) | (None, None) => {
            return Err(format!(
                "{}: a fixture needs exactly one of scenario and game",
                path.display()
            ));
        }
    };
    let fixture = Fixture {
        id: file.id,
        title: file.title,
        provenance: file.provenance,
        assumptions: file.assumptions,
        world,
        cases: file.cases,
    };
    for case in &fixture.cases {
        if case.proposition.is_some() == case.raw.is_some() {
            return Err(format!(
                "{}: case {} needs exactly one of proposition and raw",
                path.display(),
                case.name
            ));
        }
        if case.expect.verdict.is_some() == case.expect.invalid.is_some() {
            return Err(format!(
                "{}: case {} needs exactly one of expect.verdict and expect.invalid",
                path.display(),
                case.name
            ));
        }
    }
    Ok(fixture)
}

/// Whether `actual` has every key `expected` lists, with an equal value. A
/// key expected as null matches an absent one.
fn subset(expected: &Value, actual: &Value) -> bool {
    match (expected, actual) {
        (Value::Object(expected), Value::Object(actual)) => {
            expected.iter().all(|(key, value)| match actual.get(key) {
                Some(held) => held == value,
                None => value.is_null(),
            })
        }
        _ => expected == actual,
    }
}

/// Whether each expected item can be paired with a different actual one it
/// is a subset of, leaving none over.
fn pairs(expected: &[Value], actual: &[Value]) -> bool {
    fn go(expected: &[Value], actual: &[Value], used: &mut Vec<bool>) -> bool {
        let Some((first, rest)) = expected.split_first() else {
            return true;
        };
        for (index, candidate) in actual.iter().enumerate() {
            if used.get(index) == Some(&false) && subset(first, candidate) {
                if let Some(slot) = used.get_mut(index) {
                    *slot = true;
                }
                if go(rest, actual, used) {
                    return true;
                }
                if let Some(slot) = used.get_mut(index) {
                    *slot = false;
                }
            }
        }
        false
    }
    expected.len() == actual.len() && go(expected, actual, &mut vec![false; actual.len()])
}

fn issues_json(issues: &[Issue]) -> Vec<Value> {
    issues
        .iter()
        .map(|issue| serde_json::to_value(issue).unwrap_or(Value::Null))
        .collect()
}

fn brief(issues: &[Issue]) -> String {
    let shown: Vec<Value> = issues
        .iter()
        .map(|issue| {
            let mut value = serde_json::to_value(issue).unwrap_or(Value::Null);
            if let Some(fields) = value.as_object_mut() {
                fields.remove("message");
                fields.remove("path");
            }
            value
        })
        .collect();
    Value::Array(shown).to_string()
}

fn compare_issues(
    what: &str,
    expected: Option<&Vec<Value>>,
    actual: &[Issue],
    failures: &mut Vec<String>,
) {
    if let Some(expected) = expected
        && !pairs(expected, &issues_json(actual))
    {
        failures.push(format!(
            "{what}: expected {}, got {}",
            Value::Array(expected.clone()),
            brief(actual)
        ));
    }
}

fn codes(found: &[clocktower_propositions::Diagnostic]) -> BTreeSet<DiagnosticCode> {
    found.iter().map(|diagnostic| diagnostic.code).collect()
}

/// The checks every case gets without asking (`testing.md`).
fn invariants(
    world: &World,
    expr: &Expr,
    first: &Evaluation,
    limits: &Limits,
    failures: &mut Vec<String>,
) {
    let before = world.clone();
    match serde_json::to_string(expr) {
        Ok(text) => match parse(&text, limits) {
            Ok(back) => {
                if &back != expr {
                    failures.push(String::from(
                        "invariant: the proposition changed in a JSON round trip",
                    ));
                } else if render_both(&back) != render_both(expr) {
                    failures.push(String::from(
                        "invariant: the rendering changed in a JSON round trip",
                    ));
                }
            }
            Err(_) => failures.push(String::from(
                "invariant: the serialised proposition does not read back",
            )),
        },
        Err(error) => failures.push(format!(
            "invariant: the proposition does not serialise: {error}"
        )),
    }
    match evaluate(world.context(), expr, limits) {
        Ok(second) => {
            let same = serde_json::to_string(first).ok() == serde_json::to_string(&second).ok();
            if !same {
                failures.push(String::from(
                    "invariant: two evaluations gave different results",
                ));
            }
        }
        Err(_) => failures.push(String::from("invariant: the second evaluation was refused")),
    }
    if &before != world {
        failures.push(String::from("invariant: evaluation changed the context"));
    }
    if matches!(first.verdict, Verdict::True | Verdict::False) && !first.issues.is_empty() {
        failures.push(String::from("invariant: a determinate verdict has issues"));
    }
    if matches!(
        first.verdict,
        Verdict::Unknown | Verdict::DecisionRequired | Verdict::Undefined
    ) && first.issues.is_empty()
    {
        failures.push(String::from(
            "invariant: an unresolved verdict names no issue",
        ));
    }
    if first
        .issues
        .iter()
        .any(|issue| first.absorbed.iter().any(|absorbed| absorbed.same(issue)))
    {
        failures.push(String::from(
            "invariant: an issue is both reached and absorbed",
        ));
    }
}

pub fn run_case(fixture: &Fixture, case: &Case, limits: &Limits) -> CaseReport {
    let mut failures = Vec::new();
    let mut rendered = None;
    let parsed = match (&case.raw, &case.proposition) {
        (Some(raw), _) => parse(raw, limits),
        (None, Some(tree)) => parse_value(tree.clone()),
        (None, None) => Err(Vec::new()),
    };
    let outcome = parsed.and_then(|expr| {
        evaluate(fixture.world.context(), &expr, limits).map(|evaluation| (expr, evaluation))
    });
    match (outcome, &case.expect.invalid, case.expect.verdict) {
        (Err(found), Some(expected), _) => {
            let (expected, actual) = (
                expected.iter().copied().collect::<BTreeSet<_>>(),
                codes(&found),
            );
            if expected != actual {
                failures.push(format!("invalid: expected {expected:?}, got {actual:?}"));
            }
        }
        (Err(found), None, _) => failures.push(format!(
            "expected a verdict, and the proposition was refused: {:?}",
            found
                .iter()
                .map(|diagnostic| format!("{:?} at {}", diagnostic.code, diagnostic.path))
                .collect::<Vec<_>>()
        )),
        (Ok((_, evaluation)), Some(expected), _) => failures.push(format!(
            "expected the proposition to be refused with {expected:?}, and it evaluated to {:?}",
            evaluation.verdict
        )),
        (Ok((expr, evaluation)), None, verdict) => {
            if verdict != Some(evaluation.verdict) {
                failures.push(format!(
                    "verdict: expected {verdict:?}, got {:?} (issues {}, absorbed {})",
                    evaluation.verdict,
                    brief(&evaluation.issues),
                    brief(&evaluation.absorbed)
                ));
            }
            compare_issues(
                "issues",
                case.expect.issues.as_ref(),
                &evaluation.issues,
                &mut failures,
            );
            compare_issues(
                "absorbed",
                case.expect.absorbed.as_ref(),
                &evaluation.absorbed,
                &mut failures,
            );
            if let Some(expected) = &case.expect.moments {
                let actual: BTreeSet<String> = evaluation
                    .moments
                    .iter()
                    .map(|moment| {
                        serde_json::to_value(moment)
                            .unwrap_or(Value::Null)
                            .to_string()
                    })
                    .collect();
                let expected: BTreeSet<String> = expected.iter().map(Value::to_string).collect();
                if expected != actual {
                    failures.push(format!("moments: expected {expected:?}, got {actual:?}"));
                }
            }
            let rendering = render_both(&expr);
            if let Some(expected) = &case.expect.rendering
                && expected != &rendering
            {
                failures.push(format!(
                    "rendering: expected {:?} / {:?}, got {:?} / {:?}",
                    expected.en, expected.zh, rendering.en, rendering.zh
                ));
            }
            invariants(&fixture.world, &expr, &evaluation, limits, &mut failures);
            rendered = Some((serde_json::to_string(&expr).unwrap_or_default(), rendering));
        }
    }
    CaseReport {
        fixture: fixture.id.clone(),
        case: case.name.clone(),
        independent: fixture.provenance.independent,
        failures,
        rendered,
    }
}

/// The result of running a directory of fixtures.
#[derive(Clone, Debug, Default)]
pub struct Run {
    pub files: usize,
    pub reports: Vec<CaseReport>,
    /// Files that could not be read, ids used twice, and renderings shared by
    /// different trees.
    pub errors: Vec<String>,
}

impl Run {
    #[must_use]
    pub fn failed(&self) -> Vec<&CaseReport> {
        self.reports
            .iter()
            .filter(|report| !report.failures.is_empty())
            .collect()
    }

    #[must_use]
    pub fn passed(&self) -> bool {
        self.errors.is_empty() && self.failed().is_empty()
    }
}

/// Two valid propositions with different trees must not render alike
/// (`proposition-language.md` §7).
fn shared_renderings(reports: &[CaseReport]) -> Vec<String> {
    let mut errors = Vec::new();
    for english in [true, false] {
        let mut seen: BTreeMap<&str, (&str, &CaseReport)> = BTreeMap::new();
        for report in reports {
            let Some((tree, rendering)) = &report.rendered else {
                continue;
            };
            let text = if english {
                &rendering.en
            } else {
                &rendering.zh
            };
            match seen.get(text.as_str()) {
                Some((earlier, first)) if earlier != tree => errors.push(format!(
                    "two different propositions render as {text:?}: {}/{} and {}/{}",
                    first.fixture, first.case, report.fixture, report.case
                )),
                Some(_) => {}
                None => {
                    seen.insert(text, (tree, report));
                }
            }
        }
    }
    errors
}

pub fn run_dir(dir: &Path, limits: &Limits) -> Run {
    let mut run = Run::default();
    let files = match yaml_files(dir) {
        Ok(files) => files,
        Err(error) => {
            run.errors.push(error);
            return run;
        }
    };
    let mut ids = BTreeSet::new();
    for path in files {
        run.files += 1;
        match load(&path) {
            Ok(fixture) => {
                if !ids.insert(fixture.id.clone()) {
                    run.errors
                        .push(format!("the fixture id {} is used twice", fixture.id));
                }
                let mut names = BTreeSet::new();
                for case in &fixture.cases {
                    if !names.insert(case.name.clone()) {
                        run.errors.push(format!(
                            "{}: the case name {} is used twice",
                            fixture.id, case.name
                        ));
                    }
                    run.reports.push(run_case(&fixture, case, limits));
                }
            }
            Err(error) => run.errors.push(error),
        }
    }
    run.errors.extend(shared_renderings(&run.reports));
    run
}
