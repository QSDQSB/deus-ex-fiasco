//! The Storyteller's view carries the board the grimoire draws: phase, alive
//! count, votes needed, the block, reminder tokens and delivered information.
//! Implementer's checks of a mechanical projection, not evidence for any rule.

use clocktower_domain::{DecisionId, GameConfig, Input, Player};
use clocktower_rulesets::tb::Tb;
use clocktower_runtime::{Session, playable};
use serde_json::{Value, json};

/// The five-player example (Chef, Empath, Investigator, Poisoner, Imp) after
/// its first `answers` answers.
fn view_after(answers: usize) -> Value {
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
    let mut session: Box<dyn Session> = tb.create(config, setup).unwrap();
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
    session.view()
}

fn player(view: &Value, id: &str) -> Value {
    view["players"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["player"] == id)
        .unwrap()
        .clone()
}

#[test]
fn the_phase_follows_nights_and_days() {
    assert_eq!(view_after(0)["phase"], json!({ "kind": "Setup" }));
    assert_eq!(
        view_after(2)["phase"],
        json!({ "kind": "Night", "number": 1 })
    );
    assert_eq!(
        view_after(6)["phase"],
        json!({ "kind": "Day", "number": 1 })
    );
    assert_eq!(
        view_after(9)["phase"],
        json!({ "kind": "Night", "number": 2 })
    );
}

#[test]
fn the_poisoned_player_carries_the_poisoners_token() {
    let view = view_after(5);
    assert_eq!(
        player(&view, "p2")["statuses"],
        json!([{ "kind": "Poisoned", "by": "p4", "character": "poisoner" }])
    );
    assert_eq!(player(&view, "p1")["statuses"], json!([]));
}

#[test]
fn the_block_and_votes_needed_follow_the_vote() {
    // Day 2: the Imp killed p3 overnight, so four are alive; p1 got 3 votes.
    let before = view_after(13);
    assert_eq!(before["alive"], 4);
    assert_eq!(before["votes_needed"], 2);
    assert_eq!(before["block"], Value::Null);
    let after = view_after(14);
    assert_eq!(after["block"], json!({ "player": "p1", "votes": 3 }));
    // Executed and dead, then night: no block is shown by night.
    let night = view_after(16);
    assert_eq!(night["block"], Value::Null);
    assert_eq!(night["alive"], 3);
    assert_eq!(night["votes_needed"], 2);
}

#[test]
fn delivered_information_is_kept_with_its_recipient() {
    let view = view_after(5);
    let told = view["told"].as_array().unwrap();
    let summary: Vec<(Value, Value, Value)> = told
        .iter()
        .map(|t| {
            (
                t["recipient"].clone(),
                t["character"].clone(),
                t["event"]["type"].clone(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        vec![
            (
                json!("p3"),
                json!("investigator"),
                json!("InvestigatorShown")
            ),
            (json!("p1"), json!("chef"), json!("ChefShown")),
            (json!("p2"), json!("empath"), json!("EmpathShown")),
        ]
    );
    assert_eq!(told[1]["event"]["number"], 1);
    assert_eq!(told[1]["phase"], json!({ "kind": "Night", "number": 1 }));
}

#[test]
fn each_player_carries_their_places_in_the_night_orders() {
    // Chef, Empath, Investigator, Poisoner, Imp.
    let view = view_after(0);
    let places: Vec<(Value, Value)> = ["p1", "p2", "p3", "p4", "p5"]
        .iter()
        .map(|id| {
            let p = player(&view, id);
            (p["first_night"].clone(), p["other_nights"].clone())
        })
        .collect();
    assert_eq!(
        places,
        vec![
            (json!(5), Value::Null),
            (json!(6), json!(6)),
            (json!(4), Value::Null),
            (json!(1), json!(1)),
            (Value::Null, json!(4)),
        ]
    );
}
