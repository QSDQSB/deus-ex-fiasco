//! Manual overrides through the runtime on the five-player example (Chef,
//! Empath, Investigator, Poisoner, Imp). Implementer's checks, not evidence
//! for any rule: the independent fixtures are under tests/fixtures/tb.

use clocktower_domain::{DecisionId, GameConfig, Input, ManualOverride, Player};
use clocktower_rulesets::tb::Tb;
use clocktower_runtime::{Report, Session, playable};
use serde_json::{Value, json};

/// The example after its first `answers` answers (6: day 1, nominations open).
fn played(answers: usize) -> Box<dyn Session> {
    let tb = playable::<Tb>();
    let mut setup: Value =
        serde_json::from_str(include_str!("../../../examples/tb-five-players.json")).unwrap();
    let players: Vec<Player> =
        serde_json::from_value(setup.as_object_mut().unwrap().remove("players").unwrap()).unwrap();
    let config = GameConfig {
        ruleset: String::from("tb"),
        ruleset_version: String::from(tb.version()),
        players,
    };
    let mut session = tb.create(config, setup).unwrap();
    let mut report = session.advance(None);
    for line in include_str!("../../../examples/tb-five-players-evil-wins.txt")
        .lines()
        .take(answers)
    {
        report = session.advance(Some(Input {
            decision: DecisionId(report.pending[0]["id"].as_u64().unwrap()),
            state_version: report.state_version,
            answer: serde_json::from_str(line).unwrap(),
        }));
        assert!(report.accepted, "{line}: {report:?}");
    }
    session
}

fn change(session: &mut Box<dyn Session>, change: Value) -> Report {
    let state_version = session.state_version();
    session.manual_override(ManualOverride {
        state_version,
        reason: String::from("test"),
        replaces: Vec::new(),
        change,
    })
}

fn types(report: &Report) -> Vec<Value> {
    report
        .events
        .iter()
        .map(|e| e["event"]["type"].clone())
        .collect()
}

#[test]
fn killing_the_imp_by_override_is_a_death_and_good_wins() {
    let mut game = played(6);
    let report = change(
        &mut game,
        json!({ "type": "SetLife", "player": "p5", "life": "Dead" }),
    );
    assert!(report.accepted, "{report:?}");
    assert_eq!(types(&report), [json!("Died"), json!("GameWon")]);
    assert_eq!(report.events[0]["rules"], json!([]));
    assert_eq!(
        report.events[1]["rules"],
        json!(["GEN-END-TEAM-WINS", "GEN-END-GOOD-WINS"])
    );
    assert!(game.audit().is_empty(), "{:?}", game.audit());
}

#[test]
fn a_character_change_is_shown_before_anything_else() {
    let mut game = played(6);
    let report = change(
        &mut game,
        json!({ "type": "SetCharacter", "player": "p1", "character": "monk" }),
    );
    assert!(report.accepted, "{report:?}");
    assert_eq!(types(&report), [json!("CharacterOverridden")]);
    assert_eq!(report.pending[0]["prompt"]["type"], "ShowChange");
    let off_script = change(
        &mut game,
        json!({ "type": "SetCharacter", "player": "p1", "character": "pixie" }),
    );
    assert!(!off_script.accepted);
    // By day a first-night character is accepted, and its ability does not
    // act (GEN-ABILITY-NEW-CHARACTER-FIRST-NIGHT-LATE); a new Fortune Teller
    // is still refused once night 1 has begun.
    let first_night = change(
        &mut game,
        json!({ "type": "SetCharacter", "player": "p2", "character": "chef" }),
    );
    assert!(first_night.accepted, "{first_night:?}");
    assert_eq!(types(&first_night), [json!("CharacterOverridden")]);
    let fortune_teller = change(
        &mut game,
        json!({ "type": "SetCharacter", "player": "p3", "character": "fortuneteller" }),
    );
    assert!(!fortune_teller.accepted);
    assert!(game.audit().is_empty(), "{:?}", game.audit());
}

#[test]
fn an_override_poisoning_outlasts_dusk() {
    let mut game = played(6);
    assert!(
        change(
            &mut game,
            json!({ "type": "SetPoisoned", "player": "p1", "poisoned": true })
        )
        .accepted
    );
    let again = change(
        &mut game,
        json!({ "type": "SetPoisoned", "player": "p1", "poisoned": true }),
    );
    assert!(!again.accepted);
    // Close nominations, then night 2 begins (dusk).
    let mut report = game.advance(None);
    for answer in [
        json!({ "type": "CloseNominations" }),
        json!({ "type": "EyesClosed" }),
    ] {
        report = game.advance(Some(Input {
            decision: DecisionId(report.pending[0]["id"].as_u64().unwrap()),
            state_version: report.state_version,
            answer,
        }));
        assert!(report.accepted, "{report:?}");
    }
    let p1 = &game.view()["players"][0];
    assert_eq!(
        p1["statuses"],
        json!([{ "kind": "Poisoned", "by": null, "character": null }])
    );
    assert!(game.audit().is_empty(), "{:?}", game.audit());
}

fn answer(session: &mut Box<dyn Session>, report: &Report, answer: Value) -> Report {
    let report = session.advance(Some(Input {
        decision: DecisionId(report.pending[0]["id"].as_u64().unwrap()),
        state_version: report.state_version,
        answer,
    }));
    assert!(report.accepted, "{report:?}");
    report
}

/// D100: an override during night 1 while a later character's decision is
/// pending withdraws it; the new character acts at its place, then the
/// withdrawn decision is asked again. Once it is answered, the change is
/// accepted but the ability does not act
/// (GEN-ABILITY-NEW-CHARACTER-FIRST-NIGHT-LATE).
#[test]
fn a_pending_later_decision_is_withdrawn_and_asked_again() {
    // Night 1, the Poisoner has chosen; the Investigator's decision is pending.
    let mut game = played(2);
    let report = change(
        &mut game,
        json!({ "type": "SetCharacter", "player": "p1", "character": "librarian" }),
    );
    assert!(report.accepted, "{report:?}");
    assert_eq!(report.pending[0]["prompt"]["type"], "ShowChange");
    let report = answer(&mut game, &report, json!({ "type": "ChangeShown" }));
    assert_eq!(report.pending[0]["prompt"]["type"], "LibrarianLearns");
    let report = answer(&mut game, &report, json!({ "type": "LibrarianShownZero" }));
    assert_eq!(report.pending[0]["prompt"]["type"], "InvestigatorLearns");
    assert!(game.audit().is_empty(), "{:?}", game.audit());

    // The Investigator has answered, the Chef's decision is pending: a new
    // Washerwoman comes too late. The change is accepted and shown, the
    // withdrawn decision is gone with the Chef, and the Washerwoman is never
    // woken: the Empath is next, then dawn.
    let mut late = played(3);
    let report = change(
        &mut late,
        json!({ "type": "SetCharacter", "player": "p1", "character": "washerwoman" }),
    );
    assert!(report.accepted, "{report:?}");
    assert_eq!(types(&report), [json!("CharacterOverridden")]);
    assert_eq!(report.pending[0]["prompt"]["type"], "ShowChange");
    let report = answer(&mut late, &report, json!({ "type": "ChangeShown" }));
    assert_eq!(report.pending.len(), 1, "{report:?}");
    assert_eq!(report.pending[0]["prompt"]["type"], "EmpathLearns");
    let report = answer(
        &mut late,
        &report,
        json!({ "type": "EmpathShown", "number": 0 }),
    );
    assert!(types(&report).contains(&json!("Dawn")), "{report:?}");
    assert_eq!(report.pending[0]["prompt"]["type"], "OpenNominations");
    assert!(late.audit().is_empty(), "{:?}", late.audit());
}
