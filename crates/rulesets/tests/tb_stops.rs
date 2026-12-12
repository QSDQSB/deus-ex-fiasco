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

fn poisoner_chooses(session: &mut Box<dyn Session>, target: &str) -> Report {
    let opening = session.advance(None);
    let decision = opening.pending[0]["id"].clone();
    session.advance(Some(Input {
        decision: serde_json::from_value(decision).unwrap(),
        state_version: session.state_version(),
        answer: json!({ "type": "PoisonerChose", "target": target }),
    }))
}

fn stopped(report: &Report) -> bool {
    report.status == Status::Blocked
        && report
            .diagnostics
            .iter()
            .any(|d| d.code == DiagnosticCode::Unsupported)
}

#[test]
fn the_poisoner_choosing_themself_stops() {
    let mut game = start(&["poisoner", "imp", "soldier", "mayor", "virgin"]);
    let report = poisoner_chooses(&mut game, "p0");
    assert!(report.accepted && stopped(&report), "{report:?}");
}

#[test]
fn the_poisoner_choosing_the_spy_stops() {
    let mut game = start(&["poisoner", "spy", "imp", "mayor", "virgin"]);
    let report = poisoner_chooses(&mut game, "p1");
    assert!(report.accepted && stopped(&report), "{report:?}");
}

#[test]
fn seven_players_stop_at_evil_info() {
    let mut game = start(&[
        "imp", "spy", "soldier", "mayor", "virgin", "slayer", "saint",
    ]);
    assert!(stopped(&game.advance(None)));
}

#[test]
fn an_empath_with_one_other_player_stops() {
    let mut game = start(&["empath", "imp"]);
    assert!(stopped(&game.advance(None)));
}
