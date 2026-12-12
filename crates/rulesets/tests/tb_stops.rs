//! The open points of the Trouble Brewing slice stop the engine instead of
//! resolving. Implementer's checks, not evidence for any rule.

use clocktower_domain::{DiagnosticCode, GameConfig, Input, Player, PlayerId, Status};
use clocktower_rulesets::tb::Tb;
use clocktower_runtime::{Report, Session, playable};
use serde_json::{Value, json};

fn start(characters: &[&str]) -> Box<dyn Session> {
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
    match playable::<Tb>().create(config, json!({ "characters": map })) {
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

#[test]
fn the_chef_stops_when_the_players_were_told_beforehand() {
    let mut game = start(&["chef", "imp", "recluse", "scarletwoman", "mayor", "virgin"]);
    let night = dusk(&mut game);
    assert_eq!(night.pending[0]["prompt"]["type"], "ChefToldBeforehand");
    let report = answer(
        &mut game,
        &night,
        json!({ "type": "ChefToldBeforehand", "told": true }),
    );
    assert!(report.accepted && stopped(&report), "{report:?}");
}

#[test]
fn the_investigator_stops_with_the_spy_and_another_minion() {
    // Two Minions need ten players (GEN-SETUP-TYPE-COUNTS), so Minion and
    // Demon info come first.
    let mut game = start(&[
        "investigator",
        "spy",
        "poisoner",
        "imp",
        "mayor",
        "soldier",
        "virgin",
        "monk",
        "slayer",
        "ravenkeeper",
    ]);
    let minion_info = dusk(&mut game);
    let demon_info = answer(
        &mut game,
        &minion_info,
        json!({ "type": "MinionInfoShown" }),
    );
    let night = answer(
        &mut game,
        &demon_info,
        json!({ "type": "DemonInfoShown", "bluffs": ["chef", "empath", "washerwoman"] }),
    );
    let report = answer(
        &mut game,
        &night,
        json!({ "type": "PoisonerChose", "target": "p4" }),
    );
    assert!(report.accepted && stopped(&report), "{report:?}");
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

#[test]
fn a_drunk_undertaker_with_nobody_executed_stops() {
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
    assert!(report.accepted && stopped(&report), "{report:?}");
}

#[test]
fn a_slayer_shot_during_a_vote_is_refused() {
    let mut game = start(&["slayer", "imp", "mayor", "virgin", "saint", "scarletwoman"]);
    let day = dusk(&mut game);
    let open = answer(&mut game, &day, json!({ "type": "OpenNominations" }));
    let vote = answer(
        &mut game,
        &open,
        json!({ "type": "Nominated", "nominator": "p0", "nominee": "p2" }),
    );
    assert_eq!(vote.pending[0]["prompt"]["type"], "RecordVote", "{vote:?}");
    let report = answer(
        &mut game,
        &vote,
        json!({ "type": "SlayerShot", "player": "p0", "target": "p1" }),
    );
    assert!(!report.accepted, "{report:?}");
}
