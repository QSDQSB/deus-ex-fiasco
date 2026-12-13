//! Points of the Trouble Brewing slice that stop the engine, or once did and
//! now resolve. Implementer's checks, not evidence for any rule.

use clocktower_domain::{DiagnosticCode, GameConfig, Input, Player, PlayerId, Status};
use clocktower_rulesets::tb::Tb;
use clocktower_runtime::{Report, Session, playable};
use serde_json::{Value, json};

fn start(characters: &[&str]) -> Box<dyn Session> {
    start_with(characters, json!({}))
}

/// `extra` is merged into the setup, e.g. `{ "drunk": [...] }`.
fn start_with(characters: &[&str], extra: Value) -> Box<dyn Session> {
    let players: Vec<Player> = (0..characters.len())
        .map(|i| Player {
            id: PlayerId(format!("p{i}")),
            seat: i as u32,
            name: format!("p{i}"),
        })
        .collect();
    let map: serde_json::Map<String, Value> = characters
        .iter()
        .enumerate()
        .map(|(i, c)| (format!("p{i}"), json!(c)))
        .collect();
    let config = GameConfig {
        ruleset: String::from("tb"),
        ruleset_version: String::from("2026-12-11"),
        players,
    };
    let mut setup = json!({ "characters": map });
    if let (Some(setup), Value::Object(extra)) = (setup.as_object_mut(), extra) {
        setup.extend(extra);
    }
    match playable::<Tb>().create(config, setup) {
        Ok(session) => session,
        Err(diagnostics) => panic!("setup refused: {diagnostics:?}"),
    }
}

/// Answers the only pending decision with `answer`.
fn answer(session: &mut Box<dyn Session>, report: &Report, answer: Value) -> Report {
    assert_eq!(report.pending.len(), 1, "{report:?}");
    session.advance(Some(Input {
        decision: serde_json::from_value(report.pending[0]["id"].clone()).unwrap(),
        state_version: session.state_version(),
        answer,
    }))
}

fn dusk(session: &mut Box<dyn Session>) -> Report {
    let opening = session.advance(None);
    answer(session, &opening, json!({ "type": "EyesClosed" }))
}

fn stopped(report: &Report) -> bool {
    report.status == Status::Blocked
        && report
            .diagnostics
            .iter()
            .any(|d| d.code == DiagnosticCode::Unsupported)
}

#[test]
fn the_poisoner_choosing_the_recluse_asks_no_registration() {
    let mut game = start(&["poisoner", "recluse", "imp", "mayor", "virgin", "soldier"]);
    let night = dusk(&mut game);
    let report = answer(
        &mut game,
        &night,
        json!({ "type": "PoisonerChose", "target": "p1" }),
    );
    assert!(report.accepted && !stopped(&report), "{report:?}");
    assert_eq!(report.events[1]["event"]["type"], "PoisonedByPoisoner");
}

/// D86: told beforehand, the Chef is offered the counts from the pairs that
/// must be evil (Imp and Poisoner) to those that may be (with the Spy and the
/// Recluse), and nothing is asked about either.
#[test]
fn the_chef_told_beforehand_is_offered_every_count_per_pair_registrations_give() {
    let mut game = start(&[
        "chef", "imp", "poisoner", "spy", "recluse", "mayor", "virgin", "soldier", "monk",
        "slayer", "empath",
    ]);
    let mut night = dusk(&mut game);
    for given in [
        json!({ "type": "MinionInfoShown" }),
        json!({ "type": "DemonInfoShown", "bluffs": ["washerwoman", "librarian", "investigator"] }),
        json!({ "type": "PoisonerChose", "target": "p10" }),
    ] {
        night = answer(&mut game, &night, given);
    }
    let night = answer(
        &mut game,
        &night,
        json!({ "type": "ChefToldBeforehand", "told": true }),
    );
    assert!(night.accepted && !stopped(&night), "{night:?}");
    assert_eq!(
        night.pending[0]["prompt"]["type"], "ChefLearns",
        "{night:?}"
    );
    assert_eq!(night.pending[0]["prompt"]["options"], json!([1, 2, 3]));
}

#[test]
fn the_investigator_asks_the_recluse_registration_first() {
    let mut game = start(&[
        "investigator",
        "recluse",
        "poisoner",
        "imp",
        "mayor",
        "soldier",
    ]);
    let night = dusk(&mut game);
    let report = answer(
        &mut game,
        &night,
        json!({ "type": "PoisonerChose", "target": "p4" }),
    );
    assert!(report.accepted && !stopped(&report), "{report:?}");
    assert_eq!(
        report.pending[0]["prompt"]["type"], "RecluseCharacterRegistration",
        "{report:?}"
    );
}

/// D98: a poisoned Undertaker with nobody executed is shown nothing.
#[test]
fn a_poisoned_undertaker_with_nobody_executed_is_shown_nothing() {
    let mut game = start(&["poisoner", "undertaker", "imp", "mayor", "virgin"]);
    let night = dusk(&mut game);
    let day = answer(
        &mut game,
        &night,
        json!({ "type": "PoisonerChose", "target": "p1" }),
    );
    let open = answer(&mut game, &day, json!({ "type": "OpenNominations" }));
    let close = answer(&mut game, &open, json!({ "type": "CloseNominations" }));
    let night = answer(&mut game, &close, json!({ "type": "EyesClosed" }));
    let imp = answer(
        &mut game,
        &night,
        json!({ "type": "PoisonerChose", "target": "p1" }),
    );
    let report = answer(
        &mut game,
        &imp,
        json!({ "type": "ImpAttacked", "target": "p4" }),
    );
    assert!(report.accepted && !stopped(&report), "{report:?}");
    assert_eq!(
        report.pending[0]["prompt"]["type"], "UndertakerShowNothing",
        "{report:?}"
    );
}

/// TB-DRUNK-IS-THE-DRUNK: the Drunk who thinks they are the Virgin, nominated
/// by a Townsfolk, triggers nothing; the vote follows.
#[test]
fn the_drunk_who_thinks_they_are_the_virgin_is_nominated_and_the_vote_follows() {
    let mut game = start_with(
        &["drunk", "imp", "poisoner", "mayor", "soldier", "slayer"],
        json!({ "drunk": [{ "player": "p0", "townsfolk": "virgin" }] }),
    );
    let night = dusk(&mut game);
    let day = answer(
        &mut game,
        &night,
        json!({ "type": "PoisonerChose", "target": "p4" }),
    );
    let open = answer(&mut game, &day, json!({ "type": "OpenNominations" }));
    let report = answer(
        &mut game,
        &open,
        json!({ "type": "Nominated", "nominator": "p3", "nominee": "p0" }),
    );
    assert!(report.accepted && !stopped(&report), "{report:?}");
    assert_eq!(report.events.len(), 1, "{report:?}");
    assert_eq!(
        report.pending[0]["prompt"]["type"], "RecordVote",
        "{report:?}"
    );
}

/// D97: the Imp killing themself at three alive with a Minion alive: no win
/// on the death; the Storyteller chooses the Minion, who becomes the Imp, and
/// then evil wins, with no showing of the new Imp (D72).
#[test]
fn the_imp_self_kill_at_three_alive_with_a_minion_alive_is_an_evil_win() {
    let mut game = start(&["poisoner", "imp", "mayor", "soldier", "slayer"]);
    let night = dusk(&mut game);
    let mut report = answer(
        &mut game,
        &night,
        json!({ "type": "PoisonerChose", "target": "p2" }),
    );
    // Day 1: p4 is executed (3 of 5 votes).
    for given in [
        json!({ "type": "OpenNominations" }),
        json!({ "type": "Nominated", "nominator": "p3", "nominee": "p4" }),
        json!({ "type": "Voted", "voters": ["p0", "p1", "p2"] }),
        json!({ "type": "CloseNominations" }),
    ] {
        report = answer(&mut game, &report, given);
    }
    // Night 2: the Imp kills the Mayor (p2 is poisoned, so no redirect).
    while report.pending[0]["prompt"]["type"] != "PoisonerChooses" {
        let kind = report.pending[0]["prompt"]["type"].clone();
        report = answer(&mut game, &report, next_confirmation(&kind));
    }
    for given in [
        json!({ "type": "PoisonerChose", "target": "p2" }),
        json!({ "type": "ImpAttacked", "target": "p2" }),
    ] {
        report = answer(&mut game, &report, given);
    }
    // Day 2 without an execution, then night 3: the Imp kills themself.
    while report.pending[0]["prompt"]["type"] != "PoisonerChooses" {
        let kind = report.pending[0]["prompt"]["type"].clone();
        report = answer(&mut game, &report, next_confirmation(&kind));
    }
    report = answer(
        &mut game,
        &report,
        json!({ "type": "PoisonerChose", "target": "p3" }),
    );
    report = answer(
        &mut game,
        &report,
        json!({ "type": "ImpAttacked", "target": "p1" }),
    );
    assert!(report.accepted && !stopped(&report), "{report:?}");
    assert!(
        report
            .events
            .iter()
            .all(|e| e["event"]["type"] != "GameWon"),
        "{report:?}"
    );
    assert_eq!(report.pending[0]["prompt"]["options"], json!(["p0"]));
    let report = answer(
        &mut game,
        &report,
        json!({ "type": "NewImpChosen", "player": "p0" }),
    );
    let events: Vec<&Value> = report.events.iter().map(|e| &e["event"]["type"]).collect();
    assert_eq!(events, [&json!("BecameTheImp"), &json!("GameWon")]);
    assert_eq!(report.events[1]["event"]["team"], "Evil");
    assert_eq!(
        report.events[1]["rules"],
        json!(["GEN-END-TEAM-WINS", "GEN-END-EVIL-WINS"])
    );
    assert_eq!(report.pending.len(), 1, "{report:?}");
    assert_eq!(report.pending[0]["prompt"]["type"], "AnnounceWin");
}

/// The answer that moves past a phase or announcement prompt.
fn next_confirmation(prompt: &Value) -> Value {
    match prompt.as_str() {
        Some("CloseEyes") => json!({ "type": "EyesClosed" }),
        Some("OpenNominations") => json!({ "type": "OpenNominations" }),
        Some("NominationsOpen") => json!({ "type": "CloseNominations" }),
        other => panic!("unexpected prompt {other:?}"),
    }
}
