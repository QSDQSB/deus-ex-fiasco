//! Where each character, topic and jinx list stands, read from the repository
//! (the plan of 2026-12-11, D21): one row per rule file.

use crate::dashboard::{STRINGS, findings, missing_language};
use clocktower_domain::{FixtureResult, RuleStatus};
use clocktower_harness::{ConformanceReport, LedgerRow, ReachKind, Suite};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

const DIFFERENCES: &str = "specs/ruleset-registry/language-differences.md";
const ROADMAP: &str = "specs/roadmap.yaml";
const ROLES: &str = "specs/sources/script-tool/roles.json";
const RULES: &str = "specs/ruleset-registry/rules";
/// The script a general rule's own `ruleset` names: the general rules were
/// registered for Trouble Brewing first, and every further script is in their
/// `alsoIn` (D-arch-general-rules-per-script). A general rule of one further
/// script alone names that script, in its id and as its own `ruleset`
/// (GEN-TYPE-BMR-CHARACTERS, D-arch-bmr-foundation).
const GENERAL_HOME: &str = "tb";
/// Script id, the heading of its section in language-differences.md.
const SCRIPTS: [(&str, &str); 3] = [
    ("tb", "Trouble Brewing"),
    ("bmr", "Bad Moon Rising"),
    ("snv", "Sects & Violets"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Character,
    Topic,
    Jinxes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    NotStarted,
    FindingsRuled,
    Registered,
    Fixtures,
    Implemented,
    Reviewed,
}

#[derive(Clone, Debug, Serialize)]
pub struct Row {
    pub id: String,
    pub kind: Kind,
    /// `tb`, `bmr`, `snv`, or `general` for topics.
    pub script: String,
    pub en: String,
    pub zh: String,
    pub step: Step,
    pub waiting_on_owner: bool,
    pub pending_findings: Vec<Value>,
    pub rules: Vec<String>,
    /// Some rule has an independent fixture and is not yet implemented to pass it, so
    /// an implementer can start before every rule has a fixture (D59).
    pub implementable: bool,
    /// Independent fixtures of its rules that a newer decision may have made wrong,
    /// as `fixture (decision)`: a fixture author re-derives them (D-PROC-STABLE-DECISION-IDS).
    pub stale: Vec<String>,
    /// Rules the ruleset cannot reach, as `RULE (script|refused)`
    /// (D-proc-out-of-reach-rules). They neither raise nor lower the step, and
    /// get no fixture, implementer or reviewer work.
    pub out_of_reach: Vec<String>,
    /// Each rule of `rules` as the ledger keys it, `(ruleset, id)`: a general
    /// rule has a ledger row per script it applies to
    /// (D-arch-general-rules-per-script).
    #[serde(skip)]
    pub keys: Vec<(String, String)>,
    /// For a general topic's row in a further script: the findings still
    /// pending on the topic's own row. The text is shared, so this row waits on
    /// them too, though they are queued only once, on the topic's own row.
    #[serde(skip)]
    pub shared_findings: usize,
}

/// The lowest step any rule has reached; a row with no rules waits on its findings.
pub(crate) fn step_of(
    rules: &[&LedgerRow],
    independent_fixture: &dyn Fn(&LedgerRow) -> bool,
    pending_findings: usize,
) -> Step {
    let one = |rule: &&LedgerRow| match rule.status {
        RuleStatus::UnresolvedRuling => Step::FindingsRuled,
        RuleStatus::VerifiedAgainstCases => Step::Reviewed,
        RuleStatus::ImplementedUnverified if rule.evidence == FixtureResult::Pass => {
            Step::Implemented
        }
        RuleStatus::ImplementedUnverified | RuleStatus::Unimplemented => {
            if independent_fixture(rule) {
                Step::Fixtures
            } else {
                Step::Registered
            }
        }
    };
    rules
        .iter()
        .map(one)
        .min()
        .unwrap_or(if pending_findings > 0 {
            Step::NotStarted
        } else {
            Step::FindingsRuled
        })
}

fn slug(text: &str) -> String {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// The rows; a finding links to its line under `blob` (`dashboard::blob`).
pub fn rows(
    root: &Path,
    suite: &Suite,
    report: &ConformanceReport,
    blob: &str,
) -> Result<Vec<Row>, Vec<String>> {
    let read = |path: &str| {
        std::fs::read_to_string(root.join(path)).map_err(|e| vec![format!("{path}: {e}")])
    };
    let roles: Vec<Value> =
        serde_json::from_str(&read(ROLES)?).map_err(|e| vec![format!("{ROLES}: {e}")])?;
    let groups = findings(&read(DIFFERENCES)?, blob);
    let strings: Value = serde_saphyr::from_str(STRINGS)
        .map_err(|e| vec![format!("apps/cli/dashboard/strings.yaml: {e}")])?;
    // Both languages of a catalogue entry, or why it has none (D31).
    let name = |section: &str, key: &str, problems: &mut Vec<String>| {
        let entry = &strings[section][key];
        match (entry["en"].as_str(), entry["zh"].as_str()) {
            (Some(en), Some(zh)) if !en.is_empty() && !zh.is_empty() => {
                (en.to_string(), zh.to_string())
            }
            _ => {
                problems.push(format!(
                    "strings.yaml {section}.{key}: needs non-empty en and zh"
                ));
                (key.to_string(), key.to_string())
            }
        }
    };
    let group = |script: &str, key: &str| {
        groups
            .iter()
            .find(|g| g["script"] == script && g["slug"] == key)
    };
    let pending = |g: Option<&Value>| -> Vec<Value> {
        g.and_then(|g| g["pending"].as_array())
            .cloned()
            .unwrap_or_default()
    };
    let text = |g: Option<&Value>, key: &str, fallback: &str| {
        g.and_then(|g| g[key].as_str())
            .unwrap_or(fallback)
            .to_string()
    };

    let mut problems = Vec::new();
    // (file the row owns, row without its rules)
    let mut skeletons: Vec<(String, Row)> = Vec::new();
    let skeleton = |id: String, kind, script: &str, g: Option<&Value>, fallback: &str| Row {
        id,
        kind,
        script: script.to_string(),
        en: text(g, "en", fallback),
        zh: text(g, "zh", fallback),
        step: Step::NotStarted,
        waiting_on_owner: false,
        pending_findings: pending(g),
        rules: Vec::new(),
        implementable: false,
        stale: Vec::new(),
        out_of_reach: Vec::new(),
        keys: Vec::new(),
        shared_findings: 0,
    };

    for (script, title) in SCRIPTS {
        for role in &roles {
            let (Some(id), Some(name)) = (role["id"].as_str(), role["name"].as_str()) else {
                problems.push(format!("{ROLES}: a role has no id or name"));
                continue;
            };
            let in_scope = role["edition"] == script
                && !matches!(role["team"].as_str(), Some("traveller" | "fabled"));
            if !in_scope {
                continue;
            }
            let g = group(title, id);
            if g.is_none() {
                problems.push(format!("{DIFFERENCES}: no section for {id} under {title}"));
            }
            let file = format!("{RULES}/{script}/{id}.yaml");
            skeletons.push((
                file,
                skeleton(id.to_string(), Kind::Character, script, g, name),
            ));
        }
        let file = format!("{RULES}/{script}/jinxes.yaml");
        let mut row = skeleton(format!("{script}-jinxes"), Kind::Jinxes, script, None, "");
        (row.en, row.zh) = name("rows", "jinxes", &mut problems);
        skeletons.push((file, row));
    }
    for g in groups.iter().filter(|g| g["script"] == "General rules") {
        let Some(heading) = g["slug"].as_str().filter(|h| !h.is_empty()) else {
            problems.push(format!(
                "{DIFFERENCES}: a general-rules section has no heading"
            ));
            continue;
        };
        let id = slug(heading);
        let file = format!("{RULES}/general/{id}.yaml");
        let mut row = skeleton(id, Kind::Topic, "general", Some(g), heading);
        (row.en, row.zh) = name("topics", heading, &mut problems);
        skeletons.push((file, row));
    }

    // A general topic has a row of its own in each further script its rules
    // apply to, `<script>-<topic>`, kept after the topic's own row
    // (D-arch-general-rules-per-script).
    let script_name = |id: &str| {
        strings["scripts"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|s| s["id"] == id)
            .and_then(|s| Some((s["en"].as_str()?, s["zh"].as_str()?)))
    };
    let mut further: Vec<(String, Row)> = Vec::new();
    for (file, rule) in &suite.rules {
        let key = (rule.ruleset.clone(), rule.id.clone());
        let Some((_, base)) = skeletons.iter_mut().find(|(owned, _)| owned == file) else {
            problems.push(format!(
                "{file}: not a row's file ({RULES}/<script>/<character>.yaml, general/<topic>.yaml or <script>/jinxes.yaml)"
            ));
            continue;
        };
        // A topic's own row holds its rules' evidence in the script the general
        // rules were registered for; any other script's goes to that script's row.
        // A general rule of one further script alone (GEN-TYPE-BMR-CHARACTERS)
        // has that script as its own ruleset, names it in its id, and goes to
        // that script's row too (D-arch-bmr-foundation).
        let further_script = file.contains("/general/") && rule.ruleset != GENERAL_HOME;
        let names_its_script = rule
            .id
            .contains(&format!("-{}-", rule.ruleset.to_ascii_uppercase()));
        if further_script && !rule.also && !names_its_script || rule.also && !further_script {
            problems.push(format!(
                "{file}: {}: a general rule's own ruleset is {GENERAL_HOME}, and only alsoIn names another, unless its id names its one script",
                rule.label()
            ));
            continue;
        }
        let row = if further_script {
            let id = format!("{}-{}", rule.ruleset, base.id);
            match further.iter().position(|(_, r)| r.id == id) {
                Some(at) => &mut further[at].1,
                None => {
                    let Some((en, zh)) = script_name(&rule.ruleset) else {
                        problems.push(format!(
                            "{file}: {} applies to {}, which is not a script of strings.yaml",
                            rule.id, rule.ruleset
                        ));
                        continue;
                    };
                    let mut row = base.clone();
                    row.id = id;
                    row.script.clone_from(&rule.ruleset);
                    row.en = format!("{} ({en})", base.en);
                    row.zh = format!("{}（{zh}）", base.zh);
                    // A language finding is about the text, which the scripts share:
                    // it is queued on the topic's own row, and holds this one too.
                    row.shared_findings = base.pending_findings.len();
                    row.pending_findings = Vec::new();
                    row.rules = Vec::new();
                    row.keys = Vec::new();
                    further.push((file.clone(), row));
                    let at = further.len() - 1;
                    &mut further[at].1
                }
            }
        } else {
            base
        };
        row.rules.push(rule.id.clone());
        row.keys.push(key);
    }
    skeletons.extend(further);

    // The decisions must hold before anything is listed from them.
    let (decided, refused) = crate::decisions::load(root, suite);
    problems.extend(refused);
    let stale = crate::decisions::stale(&decided, suite);

    let independent = |rule: &LedgerRow| {
        report.fixtures.iter().any(|f| {
            f.independent && f.ruleset == rule.ruleset && f.rules.iter().any(|r| r == &rule.id)
        })
    };
    let mut out = Vec::new();
    for (_, mut row) in skeletons {
        let mut ledger = Vec::new();
        for (ruleset, id) in &row.keys {
            match report
                .rows
                .iter()
                .find(|r| &r.id == id && &r.ruleset == ruleset)
            {
                Some(found) => ledger.push(found),
                None => problems.push(format!("{id}: a rule of {} has no ledger row", row.id)),
            }
        }
        // An out-of-reach rule is not work for the row (D-proc-out-of-reach-rules);
        // a row with nothing else keeps its marked rules so it is not shown done.
        let reachable: Vec<&LedgerRow> = ledger
            .iter()
            .copied()
            .filter(|r| r.out_of_reach.is_none())
            .collect();
        let counted = if reachable.is_empty() {
            &ledger
        } else {
            &reachable
        };
        let findings = row.pending_findings.len() + row.shared_findings;
        row.step = step_of(counted, &independent, findings);
        row.implementable = reachable
            .iter()
            .any(|r| step_of(&[r], &independent, 0) == Step::Fixtures);
        row.out_of_reach = ledger
            .iter()
            .filter_map(|r| {
                r.out_of_reach.map(|kind| {
                    let kind = match kind {
                        ReachKind::Script => "script",
                        ReachKind::Refused => "refused",
                    };
                    format!("{} ({kind})", r.id)
                })
            })
            .collect();
        let script_of = |fixture: &str| {
            report
                .fixtures
                .iter()
                .find(|f| f.id == fixture)
                .map(|f| f.ruleset.clone())
        };
        row.stale = stale
            .iter()
            .filter(|s| {
                let ruleset = script_of(&s.fixture);
                s.rules.iter().any(|r| {
                    row.keys
                        .iter()
                        .any(|(rs, id)| id == r && Some(rs) == ruleset.as_ref())
                })
            })
            .map(|s| format!("{} ({})", s.fixture, s.decision))
            .collect();
        row.waiting_on_owner = findings > 0
            || ledger
                .iter()
                .any(|r| r.status == RuleStatus::UnresolvedRuling);
        out.push(row);
    }
    if problems.is_empty() {
        Ok(out)
    } else {
        Err(problems)
    }
}

/// The rules of the rows of `stage_ids` below the prototype bar of the M1c exit
/// (D47, D-proc-out-of-reach-rules): each rule is implemented with a passing
/// independent fixture and no failing one, or is UNRESOLVED_RULING (the engine
/// stops and asks), or is marked out of reach. Whether an UNRESOLVED_RULING rule
/// really stops is not read here; the session checks it.
pub fn bar_gaps(
    report: &ConformanceReport,
    rows: &[Row],
    stages: &[Stage],
    stage_ids: &[&str],
) -> Result<Vec<String>, String> {
    let mut gaps = Vec::new();
    for id in stage_ids {
        let stage = stages
            .iter()
            .find(|s| s.id == *id)
            .ok_or_else(|| format!("no stage {id} in {ROADMAP}"))?;
        for row_id in &stage.rows {
            let row = rows
                .iter()
                .find(|r| &r.id == row_id)
                .ok_or_else(|| format!("stage {id} names {row_id}, which is not a row"))?;
            for (ruleset, rule) in &row.keys {
                let ledger = report
                    .rows
                    .iter()
                    .find(|r| &r.id == rule && &r.ruleset == ruleset)
                    .ok_or_else(|| format!("{rule} has no ledger row"))?;
                let independent_pass = report.fixtures.iter().any(|f| {
                    f.independent
                        && f.gating
                        && f.run.result == FixtureResult::Pass
                        && &f.ruleset == ruleset
                        && f.rules.contains(rule)
                });
                let at_bar = ledger.out_of_reach.is_some()
                    || match ledger.status {
                        RuleStatus::UnresolvedRuling => true,
                        RuleStatus::ImplementedUnverified | RuleStatus::VerifiedAgainstCases => {
                            independent_pass && ledger.evidence == FixtureResult::Pass
                        }
                        RuleStatus::Unimplemented => false,
                    };
                if !at_bar {
                    let status = serde_json::to_value(ledger.status)
                        .ok()
                        .and_then(|v| v.as_str().map(String::from))
                        .unwrap_or_default();
                    gaps.push(format!("{id}  {row_id}  {rule}  {status}"));
                }
            }
        }
    }
    Ok(gaps)
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Text {
    pub en: String,
    pub zh: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub id: String,
    pub en: String,
    pub zh: String,
    #[serde(default)]
    pub done: bool,
    #[serde(default)]
    pub needs: Vec<String>,
    /// Row work of its stage and of every later stage waits until it is done
    /// (D-arch-bmr-ruleset).
    #[serde(default)]
    pub first: bool,
    /// Implementing a row's rules, of its stage and of every later stage, waits
    /// until it is done; registration, fixtures and review do not
    /// (D-proc-bmr-play-before-characters).
    #[serde(default)]
    pub hold: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub id: String,
    pub en: String,
    pub zh: String,
    pub delivers: Text,
    pub exit: Text,
    #[serde(default)]
    pub done: bool,
    #[serde(default)]
    pub rows: Vec<String>,
    #[serde(default)]
    pub items: Vec<Item>,
}

#[derive(Deserialize)]
struct Roadmap {
    stages: Vec<Stage>,
}

/// The stages of `specs/roadmap.yaml`, in order, with every text in both
/// languages and every row named in at most one stage (D47).
pub fn roadmap(root: &Path, rows: &[Row]) -> Result<Vec<Stage>, Vec<String>> {
    let text =
        std::fs::read_to_string(root.join(ROADMAP)).map_err(|e| vec![format!("{ROADMAP}: {e}")])?;
    let value: Value =
        serde_saphyr::from_str(&text).map_err(|e| vec![format!("{ROADMAP}: {e}")])?;
    let mut problems = Vec::new();
    missing_language(&value, "roadmap", &mut problems);
    let Roadmap { stages } =
        serde_json::from_value(value).map_err(|e| vec![format!("{ROADMAP}: {e}")])?;
    let mut placed: Vec<(&str, &str)> = Vec::new();
    for (i, stage) in stages.iter().enumerate() {
        if stages[..i].iter().any(|s| s.id == stage.id) {
            problems.push(format!("{ROADMAP}: stage id {} is used twice", stage.id));
        }
        for item in &stage.items {
            if stages
                .iter()
                .flat_map(|s| &s.items)
                .take_while(|other| !std::ptr::eq(*other, item))
                .any(|other| other.id == item.id)
            {
                problems.push(format!("{ROADMAP}: item id {} is used twice", item.id));
            }
            for need in &item.needs {
                if !stages.iter().flat_map(|s| &s.items).any(|o| &o.id == need) {
                    problems.push(format!(
                        "{ROADMAP}: item {} needs unknown item {need}",
                        item.id
                    ));
                }
            }
        }
        for id in &stage.rows {
            if !rows.iter().any(|row| &row.id == id) {
                problems.push(format!(
                    "{ROADMAP}: stage {} names unknown row {id}",
                    stage.id
                ));
            }
            match placed.iter().find(|(row, _)| row == id) {
                Some((_, first)) => problems.push(format!(
                    "{ROADMAP}: row {id} is in stages {first} and {}",
                    stage.id
                )),
                None => placed.push((id, &stage.id)),
            }
        }
    }
    if problems.is_empty() {
        Ok(stages)
    } else {
        Err(problems)
    }
}

/// The current stage is the first one not done (D47).
pub fn current(stages: &[Stage]) -> Option<&Stage> {
    stages.iter().find(|stage| !stage.done)
}

#[cfg(test)]
mod tests {
    use super::*;
    use clocktower_harness::{Cites, SuiteLocation, load_suite, run_conformance};
    use std::path::PathBuf;

    fn ledger_row(status: RuleStatus, evidence: FixtureResult) -> LedgerRow {
        LedgerRow {
            id: "R-1".into(),
            ruleset: "x".into(),
            title: "t".into(),
            status,
            cites: Cites::English,
            reviewed_by: None,
            evidence,
            fixtures: Vec::new(),
            out_of_reach: None,
            also: false,
        }
    }

    fn step(status: RuleStatus, evidence: FixtureResult, independent: bool) -> Step {
        step_of(&[&ledger_row(status, evidence)], &|_| independent, 0)
    }

    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn real() -> (Suite, ConformanceReport) {
        let location = SuiteLocation {
            registry_dir: root().join("specs/ruleset-registry"),
            fixtures_dir: root().join("tests/fixtures"),
            root: root(),
        };
        (
            load_suite(&location),
            run_conformance(&location, &clocktower_rulesets::all()),
        )
    }

    fn rule(file: &str, status: &str) -> (String, clocktower_harness::Rule) {
        let json = serde_json::json!({"id": "R-1", "ruleset": "x", "title": "t",
            "source": {"ref": "a", "locator": "b"}, "status": status});
        (file.into(), serde_json::from_value(json).expect("a rule"))
    }

    #[test]
    fn no_rules_and_pending_findings_is_not_started() {
        assert_eq!(step_of(&[], &|_| false, 2), Step::NotStarted);
    }

    #[test]
    fn no_rules_and_no_pending_findings_is_findings_ruled() {
        assert_eq!(step_of(&[], &|_| false, 0), Step::FindingsRuled);
    }

    #[test]
    fn an_unresolved_rule_keeps_the_row_waiting() {
        let (real_suite, report) = real();
        let unresolved = ledger_row(RuleStatus::UnresolvedRuling, FixtureResult::Untested);
        assert_eq!(step_of(&[&unresolved], &|_| false, 0), Step::FindingsRuled);
        // The real decisions are checked against the suite, so it keeps the
        // real rules and their rows; only the Chef's are replaced by the one here.
        // The real sources too: a derived decision is checked to cite one.
        let mut suite = Suite {
            sources: real_suite.sources,
            rules: real_suite
                .rules
                .into_iter()
                .filter(|(file, _)| !file.ends_with("rules/tb/chef.yaml"))
                .collect(),
            ..Suite::default()
        };
        let kept: Vec<String> = suite.rules.iter().map(|(_, r)| r.id.clone()).collect();
        suite.rules.push(rule(
            "specs/ruleset-registry/rules/tb/chef.yaml",
            "UNRESOLVED_RULING",
        ));
        let mut report = report;
        report.rows.retain(|row| kept.contains(&row.id));
        report.rows.push(unresolved);
        let found = rows(&root(), &suite, &report, "B/").expect("rows");
        let chef = found.iter().find(|r| r.id == "chef").expect("chef");
        assert!(chef.waiting_on_owner);
        assert_eq!(chef.step, Step::FindingsRuled);
    }

    #[test]
    fn a_general_topic_has_a_row_in_each_further_script_with_that_scripts_evidence() {
        let (mut suite, mut report) = real();
        let topic = "phases-of-a-day-and-a-night";
        let (file, first) = suite
            .rules
            .iter()
            .find(|(file, _)| file.ends_with(&format!("general/{topic}.yaml")))
            .cloned()
            .expect("a rule of the topic");
        let mut copy = first.clone();
        copy.ruleset = "snv".into();
        copy.status = RuleStatus::Unimplemented;
        copy.implementation = None;
        copy.review = None;
        copy.also = true;
        suite.rules.push((file, copy));
        let mut row = ledger_row(RuleStatus::Unimplemented, FixtureResult::Untested);
        row.id.clone_from(&first.id);
        row.ruleset = "snv".into();
        row.also = true;
        report.rows.push(row);
        let found = rows(&root(), &suite, &report, "B/").expect("rows");
        let own = found.iter().find(|r| r.id == topic).expect("the topic");
        let further = found
            .iter()
            .find(|r| r.id == format!("snv-{topic}"))
            .expect("the topic in snv");
        assert_eq!(
            (further.kind, further.script.as_str()),
            (Kind::Topic, "snv")
        );
        assert_eq!(further.keys, [("snv".to_string(), first.id.clone())]);
        assert_eq!(further.step, Step::Registered);
        assert!(further.pending_findings.is_empty());
        assert_eq!(further.shared_findings, own.pending_findings.len());
        assert!(further.zh.ends_with("（梦殒春宵）"), "{}", further.zh);
        // The topic's own row keeps only its own script's evidence.
        assert!(own.keys.iter().all(|(ruleset, _)| ruleset == "tb"));
        assert_ne!(own.step, Step::Registered);
    }

    #[test]
    fn a_general_rule_of_one_further_script_goes_to_its_row_and_names_it() {
        let (mut suite, report) = real();
        let found = rows(&root(), &suite, &report, "B/").expect("rows");
        let row = found
            .iter()
            .find(|r| r.id == "bmr-character-types")
            .expect("character types in bmr");
        assert!(
            row.keys
                .contains(&("bmr".to_string(), "GEN-TYPE-BMR-CHARACTERS".to_string()))
        );
        let own = found
            .iter()
            .find(|r| r.id == "character-types")
            .expect("own");
        assert!(own.keys.iter().all(|(ruleset, _)| ruleset == "tb"));
        // One whose id does not name its script is refused.
        let (file, mut stray) = suite
            .rules
            .iter()
            .find(|(_, r)| r.id == "GEN-TYPE-SIX-TYPES" && !r.also)
            .cloned()
            .expect("a general rule");
        stray.ruleset = "bmr".into();
        suite.rules.push((file, stray));
        let problems = rows(&root(), &suite, &report, "B/").expect_err("a problem");
        assert!(problems.iter().any(|p| p.contains("GEN-TYPE-SIX-TYPES")));
    }

    #[test]
    fn steps_follow_the_ledger() {
        use FixtureResult::{Pass, Untested};
        assert_eq!(
            step(RuleStatus::Unimplemented, Untested, false),
            Step::Registered
        );
        assert_eq!(
            step(RuleStatus::Unimplemented, Untested, true),
            Step::Fixtures
        );
        assert_eq!(
            step(RuleStatus::ImplementedUnverified, Pass, true),
            Step::Implemented
        );
        assert_eq!(
            step(RuleStatus::VerifiedAgainstCases, Pass, true),
            Step::Reviewed
        );
        let (a, b) = (
            ledger_row(RuleStatus::VerifiedAgainstCases, Pass),
            ledger_row(RuleStatus::Unimplemented, Untested),
        );
        assert_eq!(step_of(&[&a, &b], &|_| false, 0), Step::Registered);
    }

    #[test]
    fn a_rule_outside_the_row_paths_is_a_problem() {
        let mut suite = Suite::default();
        suite.rules.push(rule(
            "specs/ruleset-registry/rules/tb/misc.yaml",
            "UNIMPLEMENTED",
        ));
        let (_, report) = real();
        let problems = rows(&root(), &suite, &report, "B/").expect_err("a problem");
        assert!(problems.iter().any(|p| p.contains("rules/tb/misc.yaml")));
    }

    #[test]
    fn the_three_scripts_have_72_characters() {
        let (suite, report) = real();
        let found = rows(&root(), &suite, &report, "B/").expect("rows");
        assert_eq!(
            found.iter().filter(|r| r.kind == Kind::Character).count(),
            72
        );
    }

    /// The problems of the real record with `extra` appended to its last
    /// section, General rules.
    fn problems_with(name: &str, extra: &str) -> Vec<String> {
        let (suite, report) = real();
        let dir =
            std::env::temp_dir().join(format!("clocktower-progress-{name}-{}", std::process::id()));
        let registry = dir.join("specs/ruleset-registry");
        std::fs::create_dir_all(&registry).expect("dir");
        let text = std::fs::read_to_string(root().join(DIFFERENCES)).expect("read");
        std::fs::write(dir.join(DIFFERENCES), format!("{text}{extra}")).expect("write");
        std::fs::create_dir_all(dir.join("specs/sources/script-tool")).expect("dir");
        std::fs::copy(root().join(ROLES), dir.join(ROLES)).expect("copy");
        let problems = rows(&dir, &suite, &report, "B/").expect_err("a problem");
        std::fs::remove_dir_all(&dir).ok();
        problems
    }

    #[test]
    fn a_topic_without_a_catalogue_entry_is_a_problem() {
        let problems = problems_with("unlisted", "\n### Unlisted topic\n");
        assert!(problems.iter().any(|p| p.contains("Unlisted topic")));
    }

    #[test]
    fn a_topic_without_a_heading_is_a_problem_not_a_blank_row() {
        let problems = problems_with("blank", "\n### \n");
        assert!(
            problems.iter().any(|p| p.contains("has no heading")),
            "{problems:?}"
        );
    }

    fn roadmap_of(yaml: &str, name: &str) -> Result<Vec<Stage>, Vec<String>> {
        let (suite, report) = real();
        let found = rows(&root(), &suite, &report, "B/").expect("rows");
        let dir =
            std::env::temp_dir().join(format!("clocktower-roadmap-{name}-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("specs")).expect("dir");
        std::fs::write(dir.join(ROADMAP), yaml).expect("write");
        let result = roadmap(&dir, &found);
        std::fs::remove_dir_all(&dir).ok();
        result
    }

    fn stage(id: &str, done: bool) -> Stage {
        let text = || Text {
            en: "x".into(),
            zh: "x".into(),
        };
        Stage {
            id: id.into(),
            en: "x".into(),
            zh: "x".into(),
            delivers: text(),
            exit: text(),
            done,
            rows: Vec::new(),
            items: Vec::new(),
        }
    }

    const STAGE: &str =
        "  - id: A\n    en: a\n    zh: a\n    delivers: {en: a, zh: a}\n    exit: {en: a, zh: a}\n";

    #[test]
    fn an_unknown_row_in_the_roadmap_is_refused() {
        let yaml = format!("stages:\n{STAGE}    rows: [nosuch]\n");
        let problems = roadmap_of(&yaml, "unknown").expect_err("a problem");
        assert!(problems.iter().any(|p| p.contains("nosuch")));
    }

    #[test]
    fn a_row_in_two_stages_is_refused() {
        let yaml = format!(
            "stages:\n{STAGE}    rows: [chef]\n{}    rows: [chef]\n",
            STAGE.replace("id: A", "id: B")
        );
        let problems = roadmap_of(&yaml, "twice").expect_err("a problem");
        assert!(problems.iter().any(|p| p.contains("chef")));
    }

    #[test]
    fn a_stage_text_missing_a_language_is_refused() {
        let yaml = format!(
            "stages:\n{}",
            STAGE.replace("zh: a\n    delivers", "zh: ''\n    delivers")
        );
        let problems = roadmap_of(&yaml, "language").expect_err("a problem");
        assert!(
            problems
                .iter()
                .any(|p| p.contains("needs non-empty en and zh"))
        );
    }

    #[test]
    fn every_row_is_in_some_stage() {
        let (suite, report) = real();
        let found = rows(&root(), &suite, &report, "B/").expect("rows");
        let stages = roadmap(&root(), &found).expect("the real roadmap");
        for row in &found {
            let places = stages.iter().filter(|s| s.rows.contains(&row.id)).count();
            assert_eq!(places, 1, "{} is in {places} stages", row.id);
        }
    }

    #[test]
    fn current_is_the_first_stage_not_done() {
        let stages = [stage("a", true), stage("b", false), stage("c", false)];
        assert_eq!(current(&stages).map(|s| s.id.as_str()), Some("b"));
        assert!(current(&[stage("a", true)]).is_none());
    }

    #[test]
    fn a_duplicate_stage_id_is_refused() {
        let yaml = format!("stages:\n{STAGE}{STAGE}");
        let problems = roadmap_of(&yaml, "dupstage").expect_err("a problem");
        assert!(problems.iter().any(|p| p.contains("stage id A")));
    }

    #[test]
    fn a_duplicate_item_id_is_refused() {
        let item = "    items:\n      - {id: i, en: a, zh: a}\n      - {id: i, en: a, zh: a}\n";
        let yaml = format!("stages:\n{STAGE}{item}");
        let problems = roadmap_of(&yaml, "dupitem").expect_err("a problem");
        assert!(problems.iter().any(|p| p.contains("item id i")));
    }

    #[test]
    fn an_unknown_need_is_refused() {
        let item = "    items:\n      - {id: i, en: a, zh: a, needs: [ghost]}\n";
        let yaml = format!("stages:\n{STAGE}{item}");
        let problems = roadmap_of(&yaml, "need").expect_err("a problem");
        assert!(problems.iter().any(|p| p.contains("ghost")));
    }
}
