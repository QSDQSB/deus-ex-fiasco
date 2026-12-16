//! Regression cases written by the implementer. They are not independent
//! evidence for the semantics (`specs/phase2/testing.md`): that is the
//! fixtures under `tests/propositions`, written from the specification by
//! someone else. These pin properties that are awkward to state as a fixture.

use clocktower_propositions::{
    DiagnosticCode, Expr, Limits, Scenario, SemanticContext, Verdict, evaluate, parse, validate,
};
use serde_json::{Value, json};

fn scenario() -> Scenario {
    let scenario: Scenario = serde_json::from_value(json!({
        "game": "mock-1", "stateVersion": 12, "historyComplete": true,
        "script": { "id": "mock", "characters": { "baker": "Townsfolk", "fiend": "Demon" } },
        "players": [
            { "id": "p1", "seat": 1, "name": "Ann" },
            { "id": "p2", "seat": 2, "name": "Bo" },
            { "id": "p3", "seat": 3, "name": "Cy" }
        ],
        "moments": [{ "seq": 11, "players": {
            "p1": { "character": "baker", "alignment": "Good", "alive": true },
            "p2": { "character": "fiend", "alignment": "Evil", "alive": true },
            "p3": { "character": "baker", "alignment": "Good" }
        } }],
        "determinations": [{ "id": "d1", "label": { "en": "d", "zh": "d" },
            "registers": { "p2": { "alignment": { "open": ["Good", "Evil"] } } } }]
    }))
    .expect("scenario");
    scenario.check().expect("consistent");
    scenario
}

fn read(tree: Value) -> Expr {
    parse(&tree.to_string(), &Limits::default()).expect("reads")
}

fn fact(name: &str) -> Value {
    json!({ "op": "fact", "name": name })
}

fn alive(player: &str) -> Value {
    json!({ "op": "alive", "player": { "op": "player", "id": player }, "basis": "actual", "at": "now" })
}

fn pending() -> Value {
    json!({ "op": "compare", "cmp": "eq",
        "left": { "op": "alignmentOf", "player": { "op": "player", "id": "p2" },
                  "basis": { "registered": { "for": "d1" } } },
        "right": { "op": "alignment", "value": "Evil" } })
}

fn undefined() -> Value {
    json!({ "op": "compare", "cmp": "eq",
        "left": { "op": "arith", "fn": "mod", "left": { "op": "int", "value": 1 }, "right": { "op": "int", "value": 0 } },
        "right": { "op": "int", "value": 0 } })
}

/// Every ordering of the operands of `and` and `or` gives the same verdict,
/// the same issues and the same absorbed issues, up to their order.
#[test]
fn boolean_operators_do_not_depend_on_operand_order() {
    let scenario = scenario();
    let operands = [
        alive("p1"),
        alive("p3"),
        fact("nobody-said-this"),
        pending(),
        undefined(),
        json!({ "op": "not", "of": alive("p2") }),
    ];
    let summary = |tree: Value| {
        let evaluation = evaluate(&scenario, &read(tree), &Limits::default()).expect("valid");
        let codes = |issues: &[clocktower_propositions::Issue]| {
            let mut codes: Vec<String> = issues
                .iter()
                .map(|issue| format!("{:?}/{:?}/{:?}", issue.code, issue.player, issue.name))
                .collect();
            codes.sort();
            codes
        };
        (
            evaluation.verdict,
            codes(&evaluation.issues),
            codes(&evaluation.absorbed),
        )
    };
    for op in ["and", "or"] {
        for a in 0..operands.len() {
            for b in 0..operands.len() {
                for c in 0..operands.len() {
                    let forward =
                        json!({ "op": op, "of": [operands[a], operands[b], operands[c]] });
                    let backward =
                        json!({ "op": op, "of": [operands[c], operands[b], operands[a]] });
                    assert_eq!(summary(forward), summary(backward), "{op} {a} {b} {c}");
                }
            }
        }
    }
}

#[test]
fn the_three_unresolved_kinds_are_none_of_them_false() {
    let scenario = scenario();
    let verdict = |tree: Value| {
        evaluate(&scenario, &read(tree), &Limits::default())
            .expect("valid")
            .verdict
    };
    assert_eq!(verdict(alive("p3")), Verdict::Unknown);
    assert_eq!(verdict(pending()), Verdict::DecisionRequired);
    assert_eq!(verdict(undefined()), Verdict::Undefined);
    assert_eq!(
        verdict(json!({ "op": "not", "of": alive("p3") })),
        Verdict::Unknown
    );
    assert_eq!(
        verdict(json!({ "op": "not", "of": pending() })),
        Verdict::DecisionRequired
    );
    assert_eq!(
        verdict(json!({ "op": "not", "of": undefined() })),
        Verdict::Undefined
    );
}

#[test]
fn a_proposition_serialises_to_what_it_was_read_from() {
    let tree = json!({ "op": "exists", "var": "x", "in": { "op": "allPlayers" },
        "where": { "op": "compare", "cmp": "eq",
            "left": { "op": "typeOf", "player": { "op": "var", "name": "x" }, "basis": "actual", "at": { "dawn": 2 } },
            "right": { "op": "characterType", "value": "Demon" } } });
    let expr = read(tree.clone());
    assert_eq!(serde_json::to_value(&expr).expect("serialises"), tree);
}

#[test]
fn limits_refuse_a_proposition_before_anything_is_evaluated() {
    let vocabulary = scenario().vocabulary();
    let codes = |tree: Value, limits: &Limits| -> Vec<DiagnosticCode> {
        validate(&read(tree), &vocabulary, limits)
            .iter()
            .map(|d| d.code)
            .collect()
    };
    let mut deep = alive("p1");
    for _ in 0..30 {
        deep = json!({ "op": "not", "of": deep });
    }
    assert_eq!(codes(deep, &Limits::default()), [DiagnosticCode::TooDeep]);

    let wide = json!({ "op": "and", "of": (0..500).map(|_| alive("p1")).collect::<Vec<_>>() });
    assert_eq!(codes(wide, &Limits::default()), [DiagnosticCode::TooLarge]);

    let mut nested = json!({ "op": "bool", "value": true });
    for name in ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"] {
        nested =
            json!({ "op": "exists", "var": name, "in": { "op": "allPlayers" }, "where": nested });
    }
    assert_eq!(
        codes(nested, &Limits::default()),
        [DiagnosticCode::TooCostly]
    );

    let long = format!("{{\"op\":\"fact\",\"name\":\"{}\"}}", "a".repeat(70_000));
    let refused = parse(&long, &Limits::default()).expect_err("too long");
    assert_eq!(
        refused.first().map(|d| d.code),
        Some(DiagnosticCode::TooLarge)
    );
}

#[test]
fn at_most_sixty_four_diagnostics_are_reported() {
    let vocabulary = scenario().vocabulary();
    let tree = json!({ "op": "and", "of": (0..200).map(|_| alive("nobody")).collect::<Vec<_>>() });
    assert_eq!(
        validate(&read(tree), &vocabulary, &Limits::default()).len(),
        64
    );
}

#[test]
fn a_name_cannot_carry_text_that_reads_as_another_proposition() {
    let vocabulary = scenario().vocabulary();
    let tree = fact("a\" holds; the fact \"b");
    let found = validate(&read(tree), &vocabulary, &Limits::default());
    assert_eq!(
        found.first().map(|d| d.code),
        Some(DiagnosticCode::InvalidName)
    );
    let shadow = json!({ "op": "exists", "var": "p3", "in": { "op": "allPlayers" }, "where": { "op": "bool", "value": true } });
    let found = validate(&read(shadow), &vocabulary, &Limits::default());
    assert_eq!(
        found.first().map(|d| d.code),
        Some(DiagnosticCode::InvalidName)
    );
}

#[test]
fn a_scenario_that_contradicts_itself_is_refused() {
    let mut scenario = scenario();
    scenario.state_version = 5;
    assert!(scenario.check().is_err());
}

/// §5.7: an `in` is the membership of that one player. Found by the fixture
/// `prop.membership-aggregates-and-kinds/in-unknown-beside-another-unknown-membership`:
/// the filter under an `in` was evaluated for every player, and what it
/// settled for another player came back as absorbed.
#[test]
fn an_in_takes_nothing_from_another_players_membership() {
    let context = scenario();
    let where_ = json!({ "op": "and", "of": [
        { "op": "alive", "player": { "op": "var", "name": "x" }, "basis": "actual", "at": "now" },
        { "op": "compare", "cmp": "eq", "left": { "op": "var", "name": "x" }, "right": { "op": "player", "id": "p1" } }
    ] });
    let set = json!({ "op": "filter", "var": "x", "in": { "op": "allPlayers" }, "where": where_ });
    let asked = read(json!({ "op": "in", "player": { "op": "player", "id": "p1" }, "set": set }));
    let result =
        evaluate(&context as &dyn SemanticContext, &asked, &Limits::default()).expect("valid");
    assert_eq!(result.verdict, Verdict::True);
    assert!(result.absorbed.is_empty(), "{:?}", result.absorbed);
    // The same filter under a count is evaluated for everyone: p3's unknown
    // life is settled by the other conjunct and absorbed.
    let counted = read(json!({ "op": "compare", "cmp": "eq",
        "left": { "op": "count", "of": set }, "right": { "op": "int", "value": 1 } }));
    let result = evaluate(
        &context as &dyn SemanticContext,
        &counted,
        &Limits::default(),
    )
    .expect("valid");
    assert_eq!(result.verdict, Verdict::True);
    assert_eq!(result.absorbed.len(), 1, "{:?}", result.absorbed);
}
