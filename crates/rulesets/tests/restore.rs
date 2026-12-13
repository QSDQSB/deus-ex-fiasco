//! A game resumes from its saved history (`Playable::restore`). Implementer's
//! checks of the runtime boundary, not evidence for any rule.

use clocktower_domain::{DecisionId, GameConfig, Input, Player, Status};
use clocktower_rulesets::tb::Tb;
use clocktower_runtime::{Playable, Session, playable};
use serde_json::Value;

fn example() -> (GameConfig, Value) {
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
    (config, setup)
}

/// The five-player example, played through its answers up to `answers` of them.
fn played(ruleset: &dyn Playable, answers: usize) -> Box<dyn Session> {
    let (config, setup) = example();
    let mut session = ruleset.create(config, setup).unwrap();
    let mut report = session.advance(None);
    for line in include_str!("../../../examples/tb-five-players-evil-wins.txt")
        .lines()
        .take(answers)
    {
        let decision = report.pending[0]["id"].as_u64().unwrap();
        report = session.advance(Some(Input {
            decision: DecisionId(decision),
            state_version: report.state_version,
            answer: serde_json::from_str(line).unwrap(),
        }));
        assert!(report.accepted, "{line}: {report:?}");
    }
    session
}

fn same(a: &dyn Session, b: &dyn Session) {
    assert_eq!(a.view(), b.view());
    assert_eq!(a.pending(), b.pending());
    assert_eq!(a.state_version(), b.state_version());
    assert_eq!(a.log(), b.log());
}

#[test]
fn restored_game_equals_the_original() {
    let tb = playable::<Tb>();
    // Mid-game, resting on a decision, and at the end.
    for answers in [0, 9, usize::MAX] {
        let original = played(tb.as_ref(), answers);
        let (config, setup) = example();
        let mut restored = tb.restore(config, setup, original.log()).unwrap();
        same(original.as_ref(), restored.as_ref());
        assert!(restored.audit().is_empty(), "{:?}", restored.audit());
        // The restored game goes on resting where the original did.
        let report = restored.advance(None);
        assert!(matches!(
            report.status,
            Status::Suspended | Status::Terminal
        ));
    }
}

#[test]
fn a_tampered_log_is_refused() {
    let tb = playable::<Tb>();
    let original = played(tb.as_ref(), 9);

    let mut log = original.log();
    let entry = log.as_array_mut().unwrap().get_mut(3).unwrap();
    let seq = entry.get_mut("seq").unwrap();
    *seq = Value::from(seq.as_u64().unwrap() + 1);
    let (config, setup) = example();
    assert!(tb.restore(config, setup, log).is_err());

    // Sequence numbers intact, but a committed event edited: only re-running
    // the inputs shows it.
    let mut log = original.log();
    let chef = log
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|entry| entry["event"]["type"] == "ChefShown")
        .unwrap();
    chef["event"]["number"] = Value::from(2);
    let (config, setup) = example();
    assert!(tb.restore(config, setup, log).is_err());

    let (config, setup) = example();
    assert!(tb.restore(config, setup, Value::from("not a log")).is_err());
}
