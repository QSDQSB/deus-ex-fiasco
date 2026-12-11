//! The kernel's protocol, exercised through the synthetic ruleset.

use clocktower_domain::{
    Decision, DecisionId, DiagnosticCode, EventDraft, EventEntry, GameConfig, Input, LogEntry,
    RuleId, Status,
};
use clocktower_engine::{Game, Ruleset, STEP_LIMIT, Step, Transition, replay};
use clocktower_synthetic::{Answer, Event, Outcome, Prompt, Setup, State, Synthetic, View};

fn config() -> GameConfig {
    GameConfig {
        ruleset: "synthetic".into(),
        ruleset_version: "0".into(),
        players: Vec::new(),
    }
}

fn start(counter: u32) -> Transition<Synthetic> {
    Game::<Synthetic>::create(config(), Setup { start: counter })
        .expect("setup is legal")
        .advance(None)
}

/// An answer to the first pending decision, against the current state version.
fn answer(game: &Game<Synthetic>, answer: Answer) -> Input<Answer> {
    Input {
        decision: game.pending()[0].id,
        state_version: game.state_version(),
        answer,
    }
}

fn codes<R: Ruleset>(transition: &Transition<R>) -> Vec<DiagnosticCode> {
    transition.diagnostics.iter().map(|d| d.code).collect()
}

#[test]
fn resolves_automatically_until_a_human_is_needed_then_stops() {
    let result = start(4);
    assert_eq!(result.status, Status::Suspended);
    assert_eq!(result.events.len(), 1);
    assert_eq!(result.events[0].event, Event::Decremented { by: 1, to: 3 });
    assert_eq!(result.game.pending().len(), 1);
    assert_eq!(result.game.state_version(), 2);
}

#[test]
fn does_nothing_more_while_a_decision_is_pending() {
    let first = start(3);
    let second = first.game.advance(None);
    assert!(second.events.is_empty());
    assert_eq!(second.game, first.game);
}

#[test]
fn applies_an_accepted_input_and_carries_on_to_the_end() {
    let suspended = start(3);
    let input = answer(&suspended.game, Answer::Decrement { by: 2 });
    let result = suspended.game.advance(Some(input));
    assert!(result.accepted);
    assert_eq!(result.status, Status::Terminal);
    assert_eq!(result.outcome, Some(Outcome { finished: true }));
    assert_eq!(result.game.view(), View { counter: 0 });
}

#[test]
fn never_changes_the_game_it_was_given() {
    let suspended = start(3);
    let before = suspended.game.clone();
    let input = answer(&suspended.game, Answer::Decrement { by: 2 });
    let _ = suspended.game.advance(Some(input));
    assert_eq!(suspended.game, before);
}

#[test]
fn rejects_bad_inputs_and_leaves_the_game_as_it_was() {
    let suspended = start(3);
    let game = &suspended.game;
    let good = answer(game, Answer::Decrement { by: 1 });
    let cases = [
        (
            "an amount that is not offered",
            answer(game, Answer::Decrement { by: 7 }),
            DiagnosticCode::InvalidInput,
        ),
        (
            "an answer to a different kind of decision",
            answer(game, Answer::Signal { given: true }),
            DiagnosticCode::InvalidInput,
        ),
        (
            "a stale state version",
            Input {
                state_version: 0,
                ..good.clone()
            },
            DiagnosticCode::StaleInput,
        ),
        (
            "a decision that is not pending",
            Input {
                decision: DecisionId(999),
                ..good.clone()
            },
            DiagnosticCode::UnknownDecision,
        ),
    ];
    for (name, input, code) in cases {
        let result = game.advance(Some(input.clone()));
        assert!(!result.accepted, "{name}");
        assert_eq!(codes(&result), [code], "{name}");
        assert_eq!(&result.game, game, "{name}");
        assert_eq!(result.status, Status::Suspended, "{name}");
        assert_eq!(game.validate_input(&input), result.diagnostics, "{name}");
    }
    assert!(game.validate_input(&good).is_empty());
}

#[test]
fn stops_and_reports_when_no_rule_covers_the_situation() {
    let result = start(14);
    assert_eq!(result.status, Status::Blocked);
    assert_eq!(codes(&result), [DiagnosticCode::Unsupported]);
    assert_eq!(result.diagnostics[0].rule, Some(RuleId::new("SYN-GAP")));
    assert_eq!(result.game.view(), View { counter: 13 });
    assert!(result.game.pending().is_empty());
}

#[test]
fn setup_is_validated_including_the_ruleset_the_config_names() {
    let refused = |config, start| {
        Game::<Synthetic>::create(config, Setup { start })
            .err()
            .map(|diagnostics| diagnostics[0].code)
    };
    assert_eq!(refused(config(), 4), None);
    assert_eq!(refused(config(), 101), Some(DiagnosticCode::InvalidSetup));
    let other_version = GameConfig {
        ruleset_version: "9".into(),
        ..config()
    };
    assert_eq!(
        refused(other_version, 4),
        Some(DiagnosticCode::InvalidSetup)
    );
}

/// The synthetic game with one function replaced, to break the kernel contract.
macro_rules! broken_ruleset {
    ($name:ident, $step:expr) => {
        struct $name;
        impl Ruleset for $name {
            const ID: &'static str = Synthetic::ID;
            const VERSION: &'static str = Synthetic::VERSION;
            type Setup = Setup;
            type State = State;
            type Event = Event;
            type Prompt = Prompt;
            type Answer = Answer;
            type Outcome = Outcome;
            type View = View;
            fn init(config: &GameConfig, setup: &Setup) -> Result<State, Vec<String>> {
                Synthetic::init(config, setup)
            }
            fn apply(state: &mut State, event: &EventEntry<Event>) {
                Synthetic::apply(state, event)
            }
            fn step(_state: &State) -> Step<Event, Prompt, Outcome> {
                $step
            }
            fn answer(
                state: &State,
                decision: &Decision<Prompt>,
                answer: &Answer,
            ) -> Result<Vec<EventDraft<Event>>, String> {
                Synthetic::answer(state, decision, answer)
            }
            fn view(state: &State) -> View {
                Synthetic::view(state)
            }
        }
    };
}

fn opening<R: Ruleset<Setup = Setup>>() -> (Game<R>, Transition<R>) {
    let game = Game::<R>::create(config(), Setup { start: 1 }).expect("setup is legal");
    let transition = game.advance(None);
    (game, transition)
}

#[test]
fn stops_and_reports_when_automatic_resolution_never_settles() {
    broken_ruleset!(
        Spinning,
        Step::Commit(vec![EventDraft::new(
            Event::Decremented { by: 0, to: 1 },
            "X"
        )])
    );
    let (_, result) = opening::<Spinning>();
    assert_eq!(result.status, Status::Blocked);
    assert_eq!(codes(&result), [DiagnosticCode::StepLimit]);
    assert_eq!(result.events.len(), STEP_LIMIT);
}

#[test]
fn contract_violations_are_reported_as_faults_and_apply_nothing() {
    broken_ruleset!(
        Anonymous,
        Step::Commit(vec![EventDraft {
            event: Event::Decremented { by: 1, to: 0 },
            rules: Vec::new(),
            caused_by: None,
        }])
    );
    broken_ruleset!(Silent, Step::Commit(Vec::new()));
    broken_ruleset!(Aimless, Step::Suspend(Vec::new()));
    broken_ruleset!(
        Prophetic,
        Step::Commit(vec![EventDraft {
            caused_by: Some(5),
            ..EventDraft::new(Event::Decremented { by: 1, to: 0 }, "X")
        }])
    );

    fn check<R: Ruleset<Setup = Setup>>(name: &str) {
        let (game, result) = opening::<R>();
        assert!(!result.accepted, "{name}");
        assert_eq!(codes(&result), [DiagnosticCode::RulesetFault], "{name}");
        assert_eq!(result.game, game, "{name}");
    }
    check::<Anonymous>("an event that cites no rule");
    check::<Silent>("a commit of no events");
    check::<Aimless>("a suspension on no decision");
    check::<Prophetic>("a cause that is not an earlier entry");
}

/// A game played to the end: adjudicate at 5, choose at 3.
fn played() -> (Vec<Input<Answer>>, Vec<Transition<Synthetic>>) {
    let suspended = start(5);
    let first = answer(&suspended.game, Answer::Signal { given: false });
    let after_first = suspended.game.advance(Some(first.clone()));
    let second = answer(&after_first.game, Answer::Decrement { by: 2 });
    let finished = after_first.game.advance(Some(second.clone()));
    assert_eq!(finished.status, Status::Terminal);
    (vec![first, second], vec![suspended, after_first, finished])
}

#[test]
fn state_and_pending_decisions_can_be_rebuilt_from_the_log_alone() {
    for transition in played().1 {
        let game = transition.game;
        let rebuilt = Game::<Synthetic>::rebuild(
            game.config().clone(),
            game.setup().clone(),
            game.log().to_vec(),
        )
        .expect("the log is its own");
        assert_eq!(rebuilt, game);
    }
}

#[test]
fn rebuild_refuses_a_log_whose_entries_are_out_of_order() {
    let game = played().1.remove(2).game;
    let mut log = game.log().to_vec();
    log.swap(0, 1);
    assert!(Game::<Synthetic>::rebuild(config(), Setup { start: 5 }, log).is_err());
}

#[test]
fn re_executing_the_recorded_inputs_reproduces_the_history() {
    let (inputs, transitions) = played();
    let replayed = replay::<Synthetic>(config(), Setup { start: 5 }, inputs).expect("replays");
    assert_eq!(replayed.game, transitions[2].game);
}

#[test]
fn replay_stops_at_an_input_the_rules_no_longer_accept() {
    let (inputs, _) = played();
    let failure = replay::<Synthetic>(config(), Setup { start: 6 }, inputs)
        .err()
        .expect("6 starts with a choice, not an adjudication");
    assert_eq!(failure.at, Some(0));
}

#[test]
fn an_event_can_be_traced_back_to_the_input_that_caused_it() {
    let finished = played().1.remove(2);
    let event = &finished.events[0];
    assert_eq!(event.rules, [RuleId::new("SYN-CHOICE")]);
    let chain = finished.game.explain(event.seq);
    assert!(matches!(
        chain.as_slice(),
        [LogEntry::Event(_), LogEntry::Input { .. }]
    ));
    assert!(finished.game.explain(999).is_empty());
}
