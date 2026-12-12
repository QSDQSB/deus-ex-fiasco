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
fn the_poisoner_choosing_the_recluse_stops() {
    let mut game = start(&["poisoner", "recluse", "imp", "mayor", "virgin"]);
    let night = dusk(&mut game);
    let report = answer(
        &mut game,
        &night,
        json!({ "type": "PoisonerChose", "target": "p1" }),
    );
    assert!(report.accepted && stopped(&report), "{report:?}");
}

#[test]
fn an_empath_with_one_other_player_stops() {
    let mut game = start(&["empath", "imp"]);
    assert!(stopped(&dusk(&mut game)));
}

#[test]
fn a_nomination_stops_at_its_vote_and_withdraws_the_close() {
    let mut game = start(&["soldier", "imp", "mayor", "virgin", "saint"]);
    let day = dusk(&mut game);
    let open = answer(&mut game, &day, json!({ "type": "OpenNominations" }));
    assert_eq!(open.pending.len(), 2, "{open:?}");
    let report = game.advance(Some(Input {
        decision: serde_json::from_value(open.pending[0]["id"].clone()).unwrap(),
        state_version: game.state_version(),
        answer: json!({ "type": "Nominated", "nominator": "p0", "nominee": "p0" }),
    }));
    assert!(report.accepted && stopped(&report), "{report:?}");
    assert!(report.pending.is_empty(), "{report:?}");
}
