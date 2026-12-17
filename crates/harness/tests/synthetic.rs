//! The harness tested against the synthetic ruleset: first that it passes what
//! is right, then that each of its checks fails what is wrong. A harness that
//! cannot fail proves nothing.

use clocktower_domain::{
    Decision, EventDraft, EventEntry, FixtureResult, GameConfig, ManualOverride, RuleStatus, Status,
};
use clocktower_engine::{Ruleset, Step};
use clocktower_harness::{
    Cites, ConformanceReport, Fixture, ReviewerKind, SuiteLocation, assert_conformance,
    format_ledger, load_suite, run_conformance, run_fixture,
};
use clocktower_runtime::{Playable, playable};
use clocktower_synthetic::{Answer, Change, Event, Outcome, Prompt, Setup, State, Synthetic, View};
use serde_json::json;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

fn location() -> SuiteLocation {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    SuiteLocation {
        registry_dir: root.join("crates/synthetic/registry"),
        fixtures_dir: root.join("crates/synthetic/fixtures"),
        root,
    }
}

fn rulesets() -> Vec<Box<dyn Playable>> {
    vec![playable::<Synthetic>()]
}

fn conformance() -> ConformanceReport {
    assert_conformance(&location(), &rulesets())
}

#[test]
fn the_synthetic_registry_fixtures_and_code_agree() {
    let report = conformance();
    let gating_passes = report
        .fixtures
        .iter()
        .filter(|f| f.gating && f.run.result == FixtureResult::Pass)
        .count();
    assert_eq!(gating_passes, 4);
    assert!(report.notes.is_empty(), "{:?}", report.notes);
}

#[test]
fn an_unimplemented_rule_is_reported_as_unsupported_never_as_a_pass() {
    let report = conformance();
    let row = report.rows.iter().find(|r| r.id == "SYN-GAP").unwrap();
    assert_eq!(row.status, RuleStatus::Unimplemented);
    assert_eq!(row.evidence, FixtureResult::Unsupported);
    let fixture = report
        .fixtures
        .iter()
        .find(|f| f.id == "synthetic.thirteen-drops-to-zero")
        .unwrap();
    assert_eq!(fixture.run.result, FixtureResult::Unsupported);
    assert!(!fixture.gating);
}

#[test]
fn evidence_that_is_not_independent_does_not_verify_a_rule() {
    let report = conformance();
    let row = report
        .rows
        .iter()
        .find(|r| r.id == "SYN-ADJUDICATE")
        .unwrap();
    assert_eq!(row.status, RuleStatus::ImplementedUnverified);
    assert_eq!(row.evidence, FixtureResult::Pass);
}

#[test]
fn the_ledger_prints_every_rule_with_its_status_reviewer_and_evidence() {
    let report = conformance();
    let row = report.rows.iter().find(|r| r.id == "SYN-AUTO").unwrap();
    assert_eq!(row.reviewed_by, Some(ReviewerKind::Agent));
    let text = format_ledger(&report);
    assert!(text.contains("Ruleset version: synthetic-0"), "{text}");
    assert!(
        text.contains("SYN-GAP         UNIMPLEMENTED                   UNSUPPORTED"),
        "{text}"
    );
    assert!(
        text.contains("SYN-AUTO        VERIFIED_AGAINST_CASES (agent)  PASS"),
        "{text}"
    );
}

// --- each check bites -------------------------------------------------------

fn fixture(id: &str) -> Fixture {
    load_suite(&location())
        .fixtures
        .into_iter()
        .map(|(_, fixture)| fixture)
        .find(|fixture| fixture.id == id)
        .unwrap()
}

fn registered() -> BTreeSet<String> {
    load_suite(&location())
        .rules
        .into_iter()
        .map(|(_, rule)| rule.id)
        .collect()
}

fn failures(fixture: &Fixture, ruleset: &dyn Playable) -> Vec<String> {
    assert!(
        fixture.problems().is_empty(),
        "the edited fixture is still well formed"
    );
    let run = run_fixture(fixture, Some(ruleset), &registered());
    assert_eq!(run.result, FixtureResult::Fail);
    run.failures
}

#[test]
fn catches_an_expectation_the_engine_does_not_meet() {
    let mut changed = fixture("synthetic.run-down-and-choose");
    changed.steps[1].expect.events.as_mut().unwrap()[0]["event"]["to"] = json!(2);
    assert_eq!(
        failures(&changed, &*playable::<Synthetic>()),
        ["step 1: events[0].event.to: expected 2, got 1"]
    );
}

#[test]
fn catches_an_event_the_fixture_did_not_list() {
    let mut changed = fixture("synthetic.run-down-and-choose");
    changed.steps[1].expect.events.as_mut().unwrap().pop();
    let found = failures(&changed, &*playable::<Synthetic>());
    assert!(
        found[0].starts_with("step 1: events: expected 1 item(s), got 2"),
        "{found:?}"
    );
}

#[test]
fn catches_a_pending_decision_with_the_wrong_options() {
    let mut changed = fixture("synthetic.run-down-and-choose");
    changed.steps[0].expect.pending.as_mut().unwrap()[0]["prompt"]["options"] = json!([1, 2, 3]);
    let found = failures(&changed, &*playable::<Synthetic>());
    assert!(
        found[0].starts_with("step 0: pending[0].prompt.options: expected 3 item(s), got 2"),
        "{found:?}"
    );
}

#[test]
fn catches_an_input_that_should_have_been_rejected() {
    let mut changed = fixture("synthetic.choice-rejects-illegal-input");
    changed.steps[1].input.as_mut().unwrap().answer = json!({ "type": "Decrement", "by": 2 });
    let found = failures(&changed, &*playable::<Synthetic>());
    assert!(
        found[0].starts_with("step 1: expected rejection, got acceptance"),
        "{found:?}"
    );
}

#[test]
fn catches_a_rule_cited_by_the_engine_that_is_not_in_the_registry() {
    let only_one = BTreeSet::from(["SYN-AUTO".to_string()]);
    let run = run_fixture(
        &fixture("synthetic.run-down-and-choose"),
        Some(&*playable::<Synthetic>()),
        &only_one,
    );
    assert!(
        run.failures
            .contains(&"step 0: invariant: rule \"SYN-CHOICE\" is not in the registry".to_string()),
        "{:?}",
        run.failures
    );
}

#[test]
fn reports_a_ruleset_that_does_not_exist_as_unsupported() {
    let run = run_fixture(
        &fixture("synthetic.run-down-and-choose"),
        None,
        &registered(),
    );
    assert_eq!(run.result, FixtureResult::Unsupported);
}

#[test]
fn a_malformed_fixture_is_a_problem_not_a_silent_skip() {
    let mut changed = fixture("synthetic.run-down-and-choose");
    changed.steps[1].expect.events = None;
    changed.steps[0].expect.accepted = false;
    assert_eq!(changed.problems().len(), 3, "{:?}", changed.problems());
}

/// The synthetic game, except that its state depends on how often `apply` has
/// run in this process, which no log can reproduce.
struct Drifting;
static APPLIED: AtomicU32 = AtomicU32::new(0);

impl Ruleset for Drifting {
    const ID: &'static str = Synthetic::ID;
    const VERSION: &'static str = Synthetic::VERSION;
    type Setup = Setup;
    type State = (State, u32);
    type Event = Event;
    type Prompt = Prompt;
    type Answer = Answer;
    type Outcome = Outcome;
    type Change = Change;
    type View = View;
    fn init(config: &GameConfig, setup: &Setup) -> Result<Self::State, Vec<String>> {
        Synthetic::init(config, setup).map(|state| (state, 0))
    }
    fn apply(state: &mut Self::State, event: &EventEntry<Event>) {
        Synthetic::apply(&mut state.0, event);
        state.1 = APPLIED.fetch_add(1, Ordering::SeqCst);
    }
    fn step(state: &Self::State) -> Step<Event, Prompt, Outcome> {
        Synthetic::step(&state.0)
    }
    fn answer(
        state: &Self::State,
        decision: &Decision<Prompt>,
        answer: &Answer,
    ) -> Result<Vec<EventDraft<Event>>, String> {
        Synthetic::answer(&state.0, decision, answer)
    }
    fn manual_override(
        state: &Self::State,
        status: Status,
        change: &Change,
    ) -> Result<Vec<EventDraft<Event>>, String> {
        Synthetic::manual_override(&state.0, status, change)
    }
    fn view(state: &Self::State) -> View {
        Synthetic::view(&state.0)
    }
}

#[test]
fn catches_state_that_is_not_the_fold_of_the_event_log() {
    let found = failures(
        &fixture("synthetic.run-down-and-choose"),
        &*playable::<Drifting>(),
    );
    assert!(
        found.contains(
            &"step 0: invariant: state differs from the state rebuilt from the event log"
                .to_string()
        ),
        "{found:?}"
    );
}

// --- a registry that claims more than its evidence --------------------------

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap().flatten() {
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// The violations reported for a copy of the synthetic registry with its rules
/// file, and optionally its sources file, rewritten.
fn violations_after(
    name: &str,
    edit: impl Fn(String) -> String,
    sources: Option<&str>,
) -> Vec<String> {
    let dir = std::env::temp_dir().join(format!("clocktower-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    copy_dir(&location().registry_dir, &dir);
    let rules = dir.join("rules/synthetic.yaml");
    fs::write(&rules, edit(fs::read_to_string(&rules).unwrap())).unwrap();
    if let Some(sources) = sources {
        fs::write(dir.join("sources.yaml"), sources).unwrap();
    }
    let report = run_conformance(
        &SuiteLocation {
            registry_dir: dir.clone(),
            ..location()
        },
        &rulesets(),
    );
    fs::remove_dir_all(&dir).unwrap();
    report.violations
}

/// The text of one rule entry within the rules file.
fn entry(rules: &str, id: &str) -> String {
    let start = rules.find(&format!("- id: {id}\n")).unwrap();
    let end = rules[start + 1..]
        .find("\n- id: ")
        .map_or(rules.len(), |offset| start + 1 + offset);
    rules[start..end].to_string()
}

/// `rules` with the entry `id` passed through `change`.
fn with_entry(rules: String, id: &str, change: impl Fn(String) -> String) -> String {
    let old = entry(&rules, id);
    rules.replace(&old, &change(old.clone()))
}

fn set_status(id: &'static str, from: &'static str, to: &'static str) -> impl Fn(String) -> String {
    move |rules| {
        with_entry(rules, id, |entry| {
            entry.replace(&format!("status: {from}"), &format!("status: {to}"))
        })
    }
}

const REVIEW: &str = "  review: { by: agent, reviewer: test, basis: test }\n";

#[test]
fn catches_verified_without_independent_evidence() {
    let violations = violations_after(
        "not-independent",
        |rules| {
            let rules = set_status(
                "SYN-ADJUDICATE",
                "IMPLEMENTED_UNVERIFIED",
                "VERIFIED_AGAINST_CASES",
            )(rules);
            with_entry(rules, "SYN-ADJUDICATE", |entry| {
                entry.trim_end().to_string() + "\n" + REVIEW
            })
        },
        None,
    );
    assert_eq!(
        violations,
        ["rule SYN-ADJUDICATE is VERIFIED_AGAINST_CASES without a passing independent fixture"]
    );
}

#[test]
fn catches_verified_without_a_recorded_review() {
    let violations = violations_after(
        "no-review",
        |rules| {
            with_entry(rules, "SYN-END", |entry| {
                entry.split("  review:").next().unwrap().to_string()
            })
        },
        None,
    );
    assert_eq!(
        violations,
        ["rule SYN-END is VERIFIED_AGAINST_CASES but records no review"]
    );
}

#[test]
fn catches_implemented_while_its_fixture_does_not_pass() {
    let violations = violations_after(
        "not-passing",
        |rules| {
            let rules = set_status("SYN-GAP", "UNIMPLEMENTED", "IMPLEMENTED_UNVERIFIED")(rules);
            rules.trim_end().to_string() + "\n  implementation: crates/synthetic/src/lib.rs\n"
        },
        None,
    );
    assert_eq!(
        violations,
        [
            "rule SYN-GAP is IMPLEMENTED_UNVERIFIED but fixture synthetic.thirteen-drops-to-zero is UNSUPPORTED"
        ]
    );
}

#[test]
fn catches_implemented_without_naming_where() {
    let violations = violations_after(
        "nowhere",
        set_status("SYN-GAP", "UNIMPLEMENTED", "IMPLEMENTED_UNVERIFIED"),
        None,
    );
    assert!(
        violations.contains(
            &"rule SYN-GAP is IMPLEMENTED_UNVERIFIED but names no implementation".to_string()
        ),
        "{violations:?}"
    );
}

#[test]
fn catches_an_unresolved_ruling_that_does_not_say_what_is_unresolved() {
    let violations = violations_after(
        "unresolved",
        set_status("SYN-GAP", "UNIMPLEMENTED", "UNRESOLVED_RULING"),
        None,
    );
    assert_eq!(
        violations,
        ["rule SYN-GAP is UNRESOLVED_RULING but does not say what is unresolved"]
    );
}

#[test]
fn catches_rules_registered_before_any_source_is_pinned() {
    let violations = violations_after(
        "unpinned",
        |rules| rules,
        Some("rulesetVersion: null\nsources: []\n"),
    );
    assert!(
        violations
            .contains(&"rules are registered but sources.yaml pins no rulesetVersion".to_string()),
        "{violations:?}"
    );
    assert!(
        violations.contains(
            &"rule SYN-AUTO cites source \"synthetic-rules\", which is not in sources.yaml"
                .to_string()
        ),
        "{violations:?}"
    );
}

#[test]
fn catches_a_rule_resting_on_guidance() {
    let sources = fs::read_to_string(location().registry_dir.join("sources.yaml"))
        .unwrap()
        .replace("authority: official", "authority: guidance");
    let violations = violations_after("guidance", |rules| rules, Some(&sources));
    assert_eq!(violations.len(), 5, "{violations:?}");
    assert_eq!(
        violations[0],
        "rule SYN-AUTO cites source \"synthetic-rules\", which is guidance and cannot justify a rule"
    );
}

#[test]
fn catches_a_rule_resting_on_a_cross_check_copy() {
    let sources = fs::read_to_string(location().registry_dir.join("sources.yaml"))
        .unwrap()
        .replace("authority: official", "authority: crosscheck");
    let violations = violations_after("crosscheck", |rules| rules, Some(&sources));
    assert_eq!(violations.len(), 5, "{violations:?}");
    assert_eq!(
        violations[0],
        "rule SYN-AUTO cites source \"synthetic-rules\", which is a cross-check copy and cannot justify a rule"
    );
}

fn synthetic_sources() -> String {
    fs::read_to_string(location().registry_dir.join("sources.yaml")).unwrap()
}

#[test]
fn catches_pinned_text_that_no_longer_matches_its_hash() {
    let changed = synthetic_sources().replace(
        "    language: en\n",
        "    language: en\n    file: README.md\n    sha256: '00'\n",
    );
    assert_eq!(
        violations_after("changed-text", |rules| rules, Some(&changed)),
        [
            "source synthetic-rules: README.md does not match the recorded sha256; the pinned text was changed"
        ]
    );
    let missing = synthetic_sources().replace(
        "    language: en\n",
        "    language: en\n    file: no/such/file.txt\n    sha256: '00'\n",
    );
    assert_eq!(
        violations_after("missing-text", |rules| rules, Some(&missing)),
        ["source synthetic-rules names a file that does not exist: no/such/file.txt"]
    );
    let unhashed = synthetic_sources().replace(
        "    language: en\n",
        "    language: en\n    file: README.md\n",
    );
    assert_eq!(
        violations_after("unhashed-text", |rules| rules, Some(&unhashed)),
        ["source synthetic-rules names a file but records no sha256"]
    );
}

#[test]
fn catches_a_rule_whose_english_source_is_chinese_text() {
    let sources = synthetic_sources().replace("language: en", "language: zh");
    let violations = violations_after("chinese-as-english", |rules| rules, Some(&sources));
    assert_eq!(violations.len(), 5, "{violations:?}");
    assert_eq!(
        violations[0],
        "rule SYN-AUTO cites \"synthetic-rules\" as its source, but that text is Chinese; the Chinese passage goes in sourceZh"
    );
}

#[test]
fn catches_a_chinese_citation_of_english_text() {
    let violations = violations_after(
        "english-as-chinese",
        |rules| {
            with_entry(rules, "SYN-AUTO", |entry| {
                entry.replace(
                    "  ruleset: synthetic\n",
                    "  ruleset: synthetic\n  sourceZh: { ref: synthetic-rules, locator: nowhere }\n",
                )
            })
        },
        None,
    );
    assert_eq!(
        violations,
        ["rule SYN-AUTO cites \"synthetic-rules\" as its Chinese source, but that text is English"]
    );
}

#[test]
fn a_rule_may_rest_on_inferred_english_only_beside_the_chinese_it_renders() {
    let entry_for = |id: &str, authority: &str, language: &str, extra: &str| {
        format!(
            "  - id: {id}\n    title: {id}\n    authority: {authority}\n    language: {language}\n    version: '0'\n    retrieved: 2026-12-11\n{extra}"
        )
    };
    let sources = synthetic_sources()
        + &entry_for("synthetic-zh", "official", "zh", "")
        + &entry_for("other-zh", "official", "zh", "")
        + &entry_for(
            "synthetic-inferred",
            "inferred",
            "en",
            "    inferredFrom: synthetic-zh\n",
        );
    let english = "  source: { ref: synthetic-rules, locator: rule 1 }\n";
    let rewritten = |replacement: &'static str| {
        move |rules: String| {
            with_entry(rules, "SYN-AUTO", |entry| {
                entry.replace(english, replacement)
            })
        }
    };
    assert_eq!(
        violations_after(
            "inferred-anchored",
            rewritten(
                "  source: { ref: synthetic-inferred, locator: rule 1 }\n  sourceZh: { ref: synthetic-zh, locator: rule 1 }\n"
            ),
            Some(&sources)
        ),
        Vec::<String>::new()
    );
    let expected = "rule SYN-AUTO rests on \"synthetic-inferred\", which is inferred from the Chinese text, so its sourceZh must cite \"synthetic-zh\"";
    assert_eq!(
        violations_after(
            "inferred-alone",
            rewritten("  source: { ref: synthetic-inferred, locator: rule 1 }\n"),
            Some(&sources)
        ),
        [expected]
    );
    assert_eq!(
        violations_after(
            "inferred-elsewhere",
            rewritten(
                "  source: { ref: synthetic-inferred, locator: rule 1 }\n  sourceZh: { ref: other-zh, locator: rule 1 }\n"
            ),
            Some(&sources)
        ),
        [expected]
    );
    let orphan = synthetic_sources() + &entry_for("synthetic-inferred", "inferred", "en", "");
    assert_eq!(
        violations_after("inferred-orphan", |rules| rules, Some(&orphan)),
        [
            "source synthetic-inferred is inferred but does not say which Chinese source it is inferredFrom"
        ]
    );
}

#[test]
fn the_ledger_shows_which_texts_each_rule_cites() {
    let report = conformance();
    assert!(report.rows.iter().all(|row| row.cites == Cites::English));
    let text = format_ledger(&report);
    assert!(text.contains("Sources:  en only 5"), "{text}");
}

#[test]
fn catches_a_misspelt_key_in_an_entry() {
    let violations = violations_after(
        "misspelt",
        |rules| {
            rules.replace(
                "title: The game ends at zero",
                "tittle: The game ends at zero",
            )
        },
        None,
    );
    assert!(
        violations
            .iter()
            .any(|v| v.contains("rules/synthetic.yaml")),
        "{violations:?}"
    );
}

// --- a manual override through the JSON boundary ----------------------------

#[test]
fn a_session_takes_a_manual_override_in_json_and_keeps_its_history_whole() {
    let config = GameConfig {
        ruleset: "synthetic".into(),
        ruleset_version: "0".into(),
        players: Vec::new(),
    };
    let mut session = playable::<Synthetic>()
        .create(config, json!({ "start": 13 }))
        .expect("setup is legal");
    assert_eq!(session.advance(None).status, Status::Blocked);

    let version = session.state_version();
    let manual = |change| ManualOverride {
        state_version: version,
        reason: "a gap".into(),
        replaces: Vec::new(),
        change,
    };
    let malformed = manual(json!({ "type": "SetCounter", "to": "four" }));
    let refused = session.manual_override(malformed);
    assert!(!refused.accepted);
    assert_eq!(refused.status, Status::Blocked);

    let report = session.manual_override(manual(json!({ "type": "SetCounter", "to": 4 })));
    assert!(report.accepted);
    assert_eq!(report.status, Status::Suspended);
    assert_eq!(
        report.events[0]["event"],
        json!({ "type": "Overridden", "from": 13, "to": 4 })
    );
    assert_eq!(session.audit(), Vec::<String>::new());
}

/// The synthetic game from 4 (it drops to 3 and asks), then `steps` after it.
fn with_steps(steps: &str) -> Fixture {
    let yaml = format!(
        "id: synthetic.override
title: An override step
ruleset: synthetic
rules: [SYN-AUTO]
provenance: {{ independent: false, basis: harness self-test }}
players: []
setup: {{ start: 4 }}
steps:
  - expect:
      events: [{{ event: {{ type: Decremented, by: 1, to: 3 }}, rules: [SYN-AUTO] }}]
      pending: [{{ rule: SYN-CHOICE }}]
{steps}"
    );
    serde_saphyr::from_str(&yaml).unwrap()
}

#[test]
fn an_override_step_is_run_and_checked() {
    let fixture = with_steps(
        "  - override: { reason: the table agreed, change: { type: SetCounter, to: 10 } }
    expect:
      events: [{ event: { type: Overridden, from: 3, to: 10 }, rules: [], causedBy: 2 }]
      pending: [{ rule: SYN-ADJUDICATE }]
      view: { counter: 10 }
  - override: { reason: late, stateVersion: 0, change: { type: SetCounter, to: 1 } }
    expect: { accepted: false, diagnostics: [STALE_INPUT] }
",
    );
    let run = run_fixture(&fixture, Some(&*playable::<Synthetic>()), &registered());
    assert_eq!(run.result, FixtureResult::Pass, "{:?}", run.failures);
}

#[test]
fn an_override_replaces_only_a_rule_this_game_cited() {
    let fixture = with_steps(
        "  - override: { reason: r, replaces: [SYN-NOPE], change: { type: SetCounter, to: 10 } }
    expect: { accepted: false, diagnostics: [INVALID_INPUT] }
  - override: { reason: r, replaces: [SYN-AUTO], change: { type: SetCounter, to: 10 } }
    expect:
      events: [{ event: { type: Overridden } }]
      pending: [{ rule: SYN-ADJUDICATE }]
",
    );
    let run = run_fixture(&fixture, Some(&*playable::<Synthetic>()), &registered());
    assert_eq!(run.result, FixtureResult::Pass, "{:?}", run.failures);
}

#[test]
fn a_step_gives_an_input_or_an_override_not_both() {
    let fixture = with_steps(
        "  - input: { decision: { rule: SYN-CHOICE }, answer: { type: Decrement, by: 1 } }
    override: { reason: r, change: { type: SetCounter, to: 10 } }
    expect: { events: [], pending: [] }
",
    );
    assert_eq!(
        fixture.problems(),
        ["steps[1]: give one of \"input\" and \"override\", not both"]
    );
}

/// `rules` with `block` appended to the entry `id`.
fn with_block(id: &'static str, block: &'static str) -> impl Fn(String) -> String {
    move |rules| {
        with_entry(rules, id, |entry| {
            entry.trim_end().to_string() + "\n" + block
        })
    }
}

#[test]
fn an_out_of_reach_mark_is_refused_on_a_rule_a_fixture_tests() {
    let violations = violations_after(
        "reach-tested",
        with_block(
            "SYN-GAP",
            "  outOfReach: { kind: script, because: test, closedBy: [SYN-AUTO] }\n",
        ),
        None,
    );
    assert_eq!(
        violations,
        [
            "fixture synthetic.thirteen-drops-to-zero cites SYN-GAP, which is marked out of reach; a case would show it can be reached"
        ]
    );
}

#[test]
fn an_out_of_reach_mark_claims_no_code_and_rests_on_built_rules_and_passing_witnesses() {
    let violations = violations_after(
        "reach-claims",
        with_block(
            "SYN-ADJUDICATE",
            "  outOfReach: { kind: refused, because: ' ', closedBy: [SYN-GAP, SYN-NONE], witnesses: [synthetic.thirteen-drops-to-zero, synthetic.nothing] }\n",
        ),
        None,
    );
    for expected in [
        "rule SYN-ADJUDICATE is IMPLEMENTED_UNVERIFIED but marked out of reach; an out-of-reach rule claims no implementation",
        "rule SYN-ADJUDICATE is out of reach but says nothing in \"because\"",
        "rule SYN-ADJUDICATE is closed off by SYN-GAP, which is not implemented or is itself out of reach",
        "rule SYN-ADJUDICATE is closed off by SYN-NONE, which is not registered",
        "rule SYN-ADJUDICATE names witness synthetic.thirteen-drops-to-zero, which is not an independent, gating, passing fixture of synthetic",
        "rule SYN-ADJUDICATE names witness synthetic.nothing, which is not a fixture",
    ] {
        assert!(
            violations.contains(&expected.to_string()),
            "missing {expected:?} in {violations:?}"
        );
    }
}

#[test]
fn a_refused_mark_needs_a_witness_and_is_never_evidence() {
    let violations = violations_after(
        "reach-witness",
        |rules| {
            // A fresh rule no fixture tests, so the missing witness is the only fault.
            rules.trim_end().to_string()
                + "\n\n- id: SYN-FAR\n  ruleset: synthetic\n  title: t\n  source: { houseRule: test }\n  status: UNIMPLEMENTED\n  outOfReach: { kind: refused, because: test, closedBy: [SYN-AUTO] }\n"
        },
        None,
    );
    assert_eq!(
        violations,
        [
            "rule SYN-FAR is out of reach as refused but names no witness fixture showing the refusal"
        ]
    );
}

/// The gap fixture rewritten to expect the stop at SYN-GAP, as evidence for SYN-AUTO.
fn expecting_the_gap(rule: &str) -> Fixture {
    let mut changed = fixture("synthetic.thirteen-drops-to-zero");
    changed.rules = vec![String::from("SYN-AUTO")];
    let expect = &mut changed.steps[0].expect;
    expect.status = Some(Status::Blocked);
    expect.outcome = None;
    expect.events = Some(vec![
        json!({ "event": { "type": "Decremented", "by": 1, "to": 13 }, "rules": ["SYN-AUTO"] }),
    ]);
    expect.stop = Some(clocktower_harness::ExpectedStop {
        rule: rule.to_string(),
    });
    changed
}

#[test]
fn an_expected_stop_is_checked_not_reported_unsupported() {
    let changed = expecting_the_gap("SYN-GAP");
    assert!(changed.problems().is_empty(), "{:?}", changed.problems());
    let run = run_fixture(&changed, Some(&*playable::<Synthetic>()), &registered());
    assert_eq!(run.result, FixtureResult::Pass, "{:?}", run.failures);
}

#[test]
fn a_stop_at_another_rule_is_still_unsupported() {
    let changed = expecting_the_gap("SYN-CHOICE");
    let run = run_fixture(&changed, Some(&*playable::<Synthetic>()), &registered());
    assert_eq!(run.result, FixtureResult::Unsupported);
}

#[test]
fn a_fixture_is_never_evidence_for_the_rule_it_expects_a_stop_on() {
    let mut changed = expecting_the_gap("SYN-GAP");
    changed.rules = vec![String::from("SYN-GAP")];
    assert_eq!(
        changed.problems(),
        [
            "steps[0]: the fixture cites SYN-GAP, which it expects the engine to stop on; a stop is never evidence for its rule"
        ]
    );
}

#[test]
fn an_expected_stop_that_does_not_come_fails() {
    let mut changed = fixture("synthetic.run-down-and-choose");
    changed.steps[0].expect.stop = Some(clocktower_harness::ExpectedStop {
        rule: String::from("SYN-GAP"),
    });
    let run = run_fixture(&changed, Some(&*playable::<Synthetic>()), &registered());
    assert_eq!(run.result, FixtureResult::Fail);
    assert!(
        run.failures[0].contains("expected the engine to stop citing SYN-GAP"),
        "{:?}",
        run.failures
    );
}

/// The report for a copy of the synthetic registry and fixtures with the rules
/// file rewritten and, if `general`, moved under `rules/general/`, and with
/// the fixture `fixture` (a file name) rewritten by `edit_fixture`.
fn report_per_script(
    name: &str,
    edit: impl Fn(String) -> String,
    general: bool,
    fixture: &str,
    edit_fixture: impl Fn(String) -> String,
) -> ConformanceReport {
    let dir = std::env::temp_dir().join(format!("clocktower-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let (registry, fixtures) = (dir.join("registry"), dir.join("fixtures"));
    copy_dir(&location().registry_dir, &registry);
    copy_dir(&location().fixtures_dir, &fixtures);
    let rules = registry.join("rules/synthetic.yaml");
    let text = edit(fs::read_to_string(&rules).unwrap());
    // One entry of a second ruleset, "other", so that it is a ruleset alsoIn may name.
    let other = entry(&text, "SYN-GAP")
        .replace("- id: SYN-GAP", "- id: SYN-OTHER")
        .replace("ruleset: synthetic", "ruleset: other");
    let text = format!("{}\n{other}", text.trim_end());
    fs::remove_file(&rules).unwrap();
    let target = if general {
        fs::create_dir_all(registry.join("rules/general")).unwrap();
        registry.join("rules/general/synthetic.yaml")
    } else {
        rules
    };
    fs::write(target, text).unwrap();
    let path = fixtures.join(fixture);
    fs::write(&path, edit_fixture(fs::read_to_string(&path).unwrap())).unwrap();
    let report = run_conformance(
        &SuiteLocation {
            registry_dir: registry,
            fixtures_dir: fixtures,
            ..location()
        },
        &rulesets(),
    );
    fs::remove_dir_all(&dir).unwrap();
    report
}

const ALSO_UNIMPLEMENTED: &str = "  alsoIn:\n    - { ruleset: other, status: UNIMPLEMENTED }\n";

#[test]
fn a_general_rule_has_a_ledger_row_per_script_with_its_own_evidence() {
    let report = report_per_script(
        "per-script-rows",
        with_block("SYN-AUTO", ALSO_UNIMPLEMENTED),
        true,
        "thirteen-drops-to-zero.yaml",
        |f| f,
    );
    assert!(report.violations.is_empty(), "{:?}", report.violations);
    let rows: Vec<_> = report.rows.iter().filter(|r| r.id == "SYN-AUTO").collect();
    assert_eq!(rows.len(), 2);
    let (own, other) = (rows[0], rows[1]);
    assert_eq!((own.ruleset.as_str(), own.also), ("synthetic", false));
    assert_eq!(own.status, RuleStatus::VerifiedAgainstCases);
    assert_eq!(own.evidence, FixtureResult::Pass);
    // The synthetic fixtures are not evidence in another script.
    assert_eq!((other.ruleset.as_str(), other.also), ("other", true));
    assert_eq!(other.status, RuleStatus::Unimplemented);
    assert_eq!(other.evidence, FixtureResult::Untested);
    assert!(other.fixtures.is_empty());
    assert!(format_ledger(&report).contains("SYN-AUTO in other"));
}

#[test]
fn evidence_in_one_script_never_verifies_a_general_rule_in_another() {
    let report = report_per_script(
        "per-script-verified",
        with_block(
            "SYN-AUTO",
            "  alsoIn:\n    - ruleset: other\n      status: VERIFIED_AGAINST_CASES\n      implementation: crates/synthetic/src/lib.rs\n      review: { by: agent, reviewer: test, basis: test }\n",
        ),
        true,
        "thirteen-drops-to-zero.yaml",
        |f| f,
    );
    assert_eq!(
        report.violations,
        ["rule SYN-AUTO in other is VERIFIED_AGAINST_CASES without a passing independent fixture"]
    );
}

#[test]
fn a_fixture_of_a_script_is_evidence_only_for_that_script() {
    let to_other = |f: String| f.replace("ruleset: synthetic", "ruleset: other");
    // Cited in a script the rule does not apply to.
    let report = report_per_script(
        "per-script-foreign",
        |rules| rules,
        true,
        "run-down-and-choose.yaml",
        to_other,
    );
    assert!(
        report
            .violations
            .iter()
            .any(|v| v == "fixture synthetic.run-down-and-choose is for other but cites SYN-AUTO of synthetic"),
        "{:?}",
        report.violations
    );
    // Once the rule applies to it, the fixture counts there and not in its first script.
    let report = report_per_script(
        "per-script-own",
        |rules| {
            let mut rules = rules;
            for id in ["SYN-AUTO", "SYN-CHOICE", "SYN-END"] {
                rules = with_block(id, ALSO_UNIMPLEMENTED)(rules);
            }
            rules
        },
        true,
        "run-down-and-choose.yaml",
        to_other,
    );
    let row = |ruleset: &str| {
        report
            .rows
            .iter()
            .find(|r| r.id == "SYN-AUTO" && r.ruleset == ruleset)
            .unwrap()
    };
    assert!(
        row("other")
            .fixtures
            .contains(&"synthetic.run-down-and-choose".to_string())
    );
    assert!(
        !row("synthetic")
            .fixtures
            .contains(&"synthetic.run-down-and-choose".to_string())
    );
    assert_eq!(row("other").evidence, FixtureResult::Unsupported);
}

#[test]
fn only_a_general_rule_applies_to_several_scripts_and_each_script_once() {
    let report = report_per_script(
        "per-script-not-general",
        with_block("SYN-AUTO", ALSO_UNIMPLEMENTED),
        false,
        "thirteen-drops-to-zero.yaml",
        |f| f,
    );
    assert_eq!(report.violations.len(), 1, "{:?}", report.violations);
    assert!(report.violations[0].ends_with(
        "registry/rules/synthetic.yaml: rule SYN-AUTO lists alsoIn, but only a general rule (rules/general/) applies to several scripts"
    ));
    let report = report_per_script(
        "per-script-twice",
        with_block(
            "SYN-AUTO",
            "  alsoIn:\n    - { ruleset: synthetic, status: UNIMPLEMENTED }\n",
        ),
        true,
        "thirteen-drops-to-zero.yaml",
        |f| f,
    );
    assert!(
        report
            .violations
            .iter()
            .any(|v| v == "rule SYN-AUTO in synthetic is registered more than once"),
        "{:?}",
        report.violations
    );
}

#[test]
fn a_script_of_also_in_must_be_a_ruleset() {
    let report = report_per_script(
        "per-script-typo",
        with_block(
            "SYN-AUTO",
            "  alsoIn:\n    - { ruleset: synthetc, status: UNIMPLEMENTED }\n",
        ),
        true,
        "thirteen-drops-to-zero.yaml",
        |f| f,
    );
    assert_eq!(
        report.violations,
        ["rule SYN-AUTO lists alsoIn synthetc, which is no ruleset"]
    );
}

#[test]
fn a_game_may_cite_only_the_rules_of_its_own_script() {
    // SYN-AUTO registered for another script only: a synthetic game that cites
    // it cites a rule its script does not have.
    let report = report_per_script(
        "per-script-cited",
        |rules| {
            with_entry(rules, "SYN-AUTO", |entry| {
                entry
                    .replace("ruleset: synthetic", "ruleset: other")
                    .replace("status: VERIFIED_AGAINST_CASES", "status: UNIMPLEMENTED")
                    .replace("  implementation: crates/synthetic/src/lib.rs\n", "")
                    .split("  review:")
                    .next()
                    .unwrap()
                    .to_string()
            })
        },
        true,
        "thirteen-drops-to-zero.yaml",
        |f| f,
    );
    let failures: Vec<&String> = report
        .fixtures
        .iter()
        .flat_map(|f| &f.run.failures)
        .collect();
    assert!(
        failures
            .iter()
            .any(|f| f.contains("invariant: rule \"SYN-AUTO\" is not in the registry")),
        "{failures:?}"
    );
}
