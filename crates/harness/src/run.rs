use crate::matching::mismatches;
use crate::schema::{Fixture, FixtureInput, FixtureOverride};
use clocktower_domain::{
    DecisionId, Diagnostic, DiagnosticCode, FixtureResult, GameConfig, Input, ManualOverride,
    RuleId,
};
use clocktower_runtime::{Playable, Report, Session};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// The result of running one fixture.
#[derive(Clone, Debug, PartialEq)]
pub struct FixtureRun {
    /// Never `Untested`: that describes a rule with no fixture, not a fixture.
    pub result: FixtureResult,
    /// Why the result is not a pass.
    pub failures: Vec<String>,
}

fn unsupported(why: String) -> FixtureRun {
    FixtureRun {
        result: FixtureResult::Unsupported,
        failures: vec![why],
    }
}

fn told(diagnostics: &[Diagnostic]) -> String {
    if diagnostics.is_empty() {
        return String::from("no diagnostics");
    }
    let lines: Vec<String> = diagnostics
        .iter()
        .map(|d| format!("{}: {}", json!(d.code), d.message))
        .collect();
    lines.join("; ")
}

/// Drive one fixture through the runtime. Besides the fixture's own
/// expectations this checks what every ruleset owes: a rejected input changes
/// nothing, only registered rules are cited, and the game passes
/// [`Session::audit`] after every step.
pub fn run_fixture(
    fixture: &Fixture,
    ruleset: Option<&dyn Playable>,
    registered_rules: &BTreeSet<String>,
) -> FixtureRun {
    let Some(ruleset) = ruleset else {
        return unsupported(format!(
            "ruleset \"{}\" is not implemented",
            fixture.ruleset
        ));
    };
    let config = GameConfig {
        ruleset: ruleset.id().to_string(),
        ruleset_version: ruleset.version().to_string(),
        players: fixture.players.clone(),
    };
    let mut failures = Vec::new();
    let mut session: Option<Box<dyn Session>> = None;

    for (index, step) in fixture.steps.iter().enumerate() {
        let at = format!("step {index}");
        let expect = &step.expect;

        // Either a report from the runtime, or the diagnostics of a refused setup.
        let outcome: Result<Report, Vec<Diagnostic>> =
            match (&step.input, &step.manual, session.as_mut()) {
                (None, None, _) => match ruleset.create(config.clone(), fixture.setup.clone()) {
                    Ok(created) => Ok(session.insert(created).advance(None)),
                    Err(diagnostics) => Err(diagnostics),
                },
                (Some(_), _, None) | (None, Some(_), None) => {
                    failures.push(format!("{at}: there is no game to send an input to"));
                    break;
                }
                (Some(spec), _, Some(session)) => {
                    let input = match bind_input(spec, session.as_ref()) {
                        Ok(input) => input,
                        Err(why) => {
                            failures.push(format!("{at}: {why}"));
                            break;
                        }
                    };
                    let before = (session.log(), session.pending(), session.view());
                    let report = session.advance(Some(input));
                    if !report.accepted
                        && before != (session.log(), session.pending(), session.view())
                    {
                        failures.push(format!(
                            "{at}: invariant: a rejected input changed the game"
                        ));
                    }
                    Ok(report)
                }
                (None, Some(spec), Some(session)) => {
                    let before = (session.log(), session.pending(), session.view());
                    let report = session.manual_override(bind_override(spec, session.as_ref()));
                    if !report.accepted
                        && before != (session.log(), session.pending(), session.view())
                    {
                        failures.push(format!(
                            "{at}: invariant: a rejected override changed the game"
                        ));
                    }
                    Ok(report)
                }
            };

        let (accepted, diagnostics) = match &outcome {
            Ok(report) => (report.accepted, report.diagnostics.as_slice()),
            Err(diagnostics) => (false, diagnostics.as_slice()),
        };
        let gap = diagnostics
            .iter()
            .find(|d| d.code == DiagnosticCode::Unsupported);
        // A stop the step expects, at the rule it names, is checked like any
        // outcome; any other stop makes the fixture UNSUPPORTED.
        let expected_stop = expect.stop.as_ref().map(|stop| stop.rule.as_str());
        match (gap, expected_stop) {
            (Some(gap), Some(rule)) if gap.rule.as_ref().map(|r| r.as_str()) == Some(rule) => {}
            (Some(gap), _) => return unsupported(format!("{at}: {}", gap.message)),
            (None, Some(rule)) => {
                failures.push(format!(
                    "{at}: expected the engine to stop citing {rule}, but it did not stop"
                ));
                break;
            }
            (None, None) => {}
        }
        if let Some(fault) = diagnostics
            .iter()
            .find(|d| d.code == DiagnosticCode::RulesetFault)
        {
            failures.push(format!("{at}: {}", fault.message));
            break;
        }
        if accepted != expect.accepted {
            let word = |yes: bool| if yes { "acceptance" } else { "rejection" };
            failures.push(format!(
                "{at}: expected {}, got {} ({})",
                word(expect.accepted),
                word(accepted),
                told(diagnostics)
            ));
            break;
        }
        let (Ok(report), true, Some(session)) = (&outcome, accepted, session.as_ref()) else {
            let codes = json!(diagnostics.iter().map(|d| d.code).collect::<Vec<_>>());
            let expected = json!(expect.diagnostics.clone().unwrap_or_default());
            failures.extend(mismatches(&codes, &expected, &format!("{at}: diagnostics")));
            continue;
        };

        if let Some(status) = expect.status
            && status != report.status
        {
            failures.push(format!(
                "{at}: status: expected {}, got {}",
                json!(status),
                json!(report.status)
            ));
        }
        if let Some(outcome) = &expect.outcome
            && report.outcome.as_ref() != Some(outcome)
        {
            failures.push(format!(
                "{at}: outcome: expected {outcome}, got {}",
                json!(report.outcome)
            ));
        }
        for (name, actual, expected) in [
            ("events", &report.events, &expect.events),
            ("pending", &report.pending, &expect.pending),
        ] {
            failures.extend(mismatches(
                &json!(actual),
                &json!(expected.clone().unwrap_or_default()),
                &format!("{at}: {name}"),
            ));
        }
        if let Some(view) = &expect.view {
            failures.extend(mismatches(&session.view(), view, &format!("{at}: view")));
        }
        for rule in cited_rules(report) {
            if !registered_rules.contains(&rule) {
                failures.push(format!(
                    "{at}: invariant: rule \"{rule}\" is not in the registry"
                ));
            }
        }
        for broken in session.audit() {
            failures.push(format!("{at}: invariant: {broken}"));
        }
    }

    FixtureRun {
        result: if failures.is_empty() {
            FixtureResult::Pass
        } else {
            FixtureResult::Fail
        },
        failures,
    }
}

fn bind_input(spec: &FixtureInput, session: &dyn Session) -> Result<Input<Value>, String> {
    let decision = match (&spec.decision, spec.decision_id) {
        (Some(wanted), _) => {
            let pending = session.pending();
            let matching: Vec<&Value> = pending
                .iter()
                .filter(|candidate| mismatches(candidate, wanted, "").is_empty())
                .collect();
            match matching.as_slice() {
                [only] => only.get("id").and_then(Value::as_u64),
                _ => {
                    return Err(format!(
                        "input selects {} pending decisions with {wanted}; it must select exactly one of {}",
                        matching.len(),
                        json!(pending)
                    ));
                }
            }
        }
        (None, id) => id,
    };
    let Some(decision) = decision else {
        return Err(String::from("input names no decision"));
    };
    Ok(Input {
        decision: DecisionId(decision),
        state_version: spec.state_version.unwrap_or(session.state_version()),
        answer: spec.answer.clone(),
    })
}

fn bind_override(spec: &FixtureOverride, session: &dyn Session) -> ManualOverride<Value> {
    ManualOverride {
        state_version: spec.state_version.unwrap_or(session.state_version()),
        reason: spec.reason.clone(),
        replaces: spec.replaces.iter().map(|r| RuleId::new(r)).collect(),
        change: spec.change.clone(),
    }
}

/// Every rule id an accepted transition cites, in its events and its pending decisions.
fn cited_rules(report: &Report) -> BTreeSet<String> {
    let texts = |value: Option<&Value>| -> Vec<String> {
        match value {
            Some(Value::String(rule)) => vec![rule.clone()],
            Some(Value::Array(rules)) => rules
                .iter()
                .filter_map(|rule| rule.as_str().map(str::to_string))
                .collect(),
            _ => Vec::new(),
        }
    };
    report
        .events
        .iter()
        .flat_map(|event| texts(event.get("rules")))
        .chain(report.pending.iter().flat_map(|d| texts(d.get("rule"))))
        .collect()
}
