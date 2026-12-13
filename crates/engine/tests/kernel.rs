//! The kernel's protocol, exercised through the synthetic ruleset.

use clocktower_domain::{
    Branch, Decision, DecisionId, DiagnosticCode, EventDraft, EventEntry, GameConfig, Input,
    LogEntry, ManualOverride, RuleId, Seq, Status,
};
use clocktower_engine::{Act, Game, Ruleset, STEP_LIMIT, Step, Transition, replay};
use clocktower_synthetic::{Answer, Change, Event, Outcome, Prompt, Setup, State, Synthetic, View};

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
            type Change = Change;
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
            fn manual_override(
                state: &State,
                status: Status,
                change: &Change,
            ) -> Result<Vec<EventDraft<Event>>, String> {
                Synthetic::manual_override(state, status, change)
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
    let acts = inputs.into_iter().map(Act::Input);
    let replayed = replay::<Synthetic>(config(), Setup { start: 5 }, acts).expect("replays");
    assert_eq!(replayed.game, transitions[2].game);
}

#[test]
fn replay_stops_at_an_input_the_rules_no_longer_accept() {
    let (inputs, _) = played();
    let failure = replay::<Synthetic>(
        config(),
        Setup { start: 6 },
        inputs.into_iter().map(Act::Input),
    )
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

// Branching (D40). The played game's log: 0 the adjudication at 5, 1 its
// answer, 2-3 down to 3, 4 the choice at 3, 5 its answer, 6-7 down to 0.
// The game rested at 0, 4 and 7.

fn back(game: &Game<Synthetic>, to: Seq) -> Transition<Synthetic> {
    game.branch(Branch {
        state_version: game.state_version(),
        to,
    })
}

fn finished() -> Game<Synthetic> {
    played().1.remove(2).game
}

#[test]
fn undoing_the_last_input_returns_to_its_decision_and_keeps_what_was_left() {
    let finished = finished();
    let undone = back(&finished, 4);
    assert!(undone.accepted);
    assert_eq!(undone.status, Status::Suspended);
    assert!(undone.events.is_empty());
    assert_eq!(undone.game.view(), View { counter: 3 });
    assert_eq!(undone.game.pending()[0].id, DecisionId(4));
    assert_eq!(undone.game.log()[..8], finished.log()[..]);
    assert_eq!(undone.game.active(), [0, 1, 2, 3, 4, 8]);

    let redone = undone
        .game
        .advance(Some(answer(&undone.game, Answer::Decrement { by: 1 })));
    assert_eq!(redone.status, Status::Terminal);
    let chain = redone.game.explain(redone.events[0].seq);
    assert!(matches!(
        chain.as_slice(),
        [LogEntry::Event(_), LogEntry::Input { seq: 9, .. }]
    ));
}

#[test]
fn an_earlier_input_is_corrected_by_branching_before_it() {
    let corrected = back(&finished(), 0);
    assert_eq!(corrected.game.view(), View { counter: 5 });
    let input = answer(&corrected.game, Answer::Signal { given: true });
    let result = corrected.game.advance(Some(input));
    assert_eq!(result.status, Status::Terminal);
    assert_eq!(result.events.len(), 1);
}

/// Undo the choice, choose 1 instead, then return to the first ending.
fn returned() -> Game<Synthetic> {
    let undone = back(&finished(), 4).game;
    let redone = undone
        .advance(Some(answer(&undone, Answer::Decrement { by: 1 })))
        .game;
    back(&redone, 7).game
}

#[test]
fn a_left_branch_can_be_returned_to() {
    let game = returned();
    assert_eq!(game.view(), finished().view());
    let returned_at = game.state_version() - 1;
    assert_eq!(game.active(), [0, 1, 2, 3, 4, 5, 6, 7, returned_at]);
    assert_eq!(game.advance(None).status, Status::Terminal);
}

#[test]
fn a_branch_entry_is_itself_a_point_that_can_be_returned_to() {
    let game = returned();
    let result = back(&game, 8);
    assert!(result.accepted);
    assert_eq!(result.game.view(), View { counter: 3 });
    assert_eq!(result.game.pending()[0].id, DecisionId(4));
}

#[test]
fn a_blocked_game_can_branch_back_past_the_gap() {
    let suspended = start(15);
    let blocked = suspended.game.advance(Some(answer(
        &suspended.game,
        Answer::Signal { given: false },
    )));
    assert_eq!(blocked.status, Status::Blocked);
    let result = back(&blocked.game, 0);
    assert_eq!(result.status, Status::Suspended);
    assert_eq!(result.game.view(), View { counter: 15 });
}

#[test]
fn refuses_a_branch_that_is_stale_or_does_not_name_a_resting_point() {
    let game = finished();
    let cases = [
        (
            "where the game rests now",
            7,
            game.state_version(),
            DiagnosticCode::InvalidInput,
        ),
        (
            "inside an automatic resolution",
            2,
            game.state_version(),
            DiagnosticCode::InvalidInput,
        ),
        (
            "after an input, before its events",
            1,
            game.state_version(),
            DiagnosticCode::InvalidInput,
        ),
        (
            "an entry that does not exist",
            99,
            game.state_version(),
            DiagnosticCode::InvalidInput,
        ),
        ("a stale state version", 4, 0, DiagnosticCode::StaleInput),
    ];
    for (name, to, state_version, code) in cases {
        let result = game.branch(Branch { state_version, to });
        assert!(!result.accepted, "{name}");
        assert_eq!(codes(&result), [code], "{name}");
        assert_eq!(result.game, game, "{name}");
    }
}

#[test]
fn inputs_from_before_a_branch_and_decisions_left_behind_are_refused() {
    let suspended = start(5);
    let old = answer(&suspended.game, Answer::Signal { given: false });
    let at_choice = suspended.game.advance(Some(old.clone())).game;
    let branched = back(&at_choice, 0).game;
    assert_eq!(
        codes(&branched.advance(Some(old))),
        [DiagnosticCode::StaleInput]
    );
    let left = Input {
        decision: DecisionId(4),
        state_version: branched.state_version(),
        answer: Answer::Decrement { by: 1 },
    };
    assert_eq!(
        codes(&branched.advance(Some(left))),
        [DiagnosticCode::UnknownDecision]
    );
}

#[test]
fn several_branches_still_rebuild_and_replay_to_the_same_game() {
    let game = returned();
    let rebuilt = Game::<Synthetic>::rebuild(config(), Setup { start: 5 }, game.log().to_vec())
        .expect("the log is its own");
    assert_eq!(rebuilt, game);
    let replayed = replay::<Synthetic>(config(), Setup { start: 5 }, game.acts()).expect("replays");
    assert_eq!(replayed.game, game);
}

#[test]
fn rebuild_refuses_a_branch_to_a_point_where_the_game_did_not_rest() {
    let mut log = back(&finished(), 4).game.log().to_vec();
    let Some(LogEntry::Branch { branch, .. }) = log.last_mut() else {
        panic!("the last entry is the branch");
    };
    branch.to = 2;
    assert!(Game::<Synthetic>::rebuild(config(), Setup { start: 5 }, log).is_err());
}

/// The synthetic game, but every answer names entry 6 as its cause.
struct Backward;
impl Ruleset for Backward {
    const ID: &'static str = Synthetic::ID;
    const VERSION: &'static str = Synthetic::VERSION;
    type Setup = Setup;
    type State = State;
    type Event = Event;
    type Prompt = Prompt;
    type Answer = Answer;
    type Outcome = Outcome;
    type Change = Change;
    type View = View;
    fn init(config: &GameConfig, setup: &Setup) -> Result<State, Vec<String>> {
        Synthetic::init(config, setup)
    }
    fn apply(state: &mut State, event: &EventEntry<Event>) {
        Synthetic::apply(state, event)
    }
    fn step(state: &State) -> Step<Event, Prompt, Outcome> {
        Synthetic::step(state)
    }
    fn answer(
        state: &State,
        decision: &Decision<Prompt>,
        answer: &Answer,
    ) -> Result<Vec<EventDraft<Event>>, String> {
        Synthetic::answer(state, decision, answer).map(|drafts| {
            drafts
                .into_iter()
                .map(|draft| EventDraft {
                    caused_by: Some(6),
                    ..draft
                })
                .collect()
        })
    }
    fn manual_override(
        state: &State,
        status: Status,
        change: &Change,
    ) -> Result<Vec<EventDraft<Event>>, String> {
        Synthetic::manual_override(state, status, change)
    }
    fn view(state: &State) -> View {
        Synthetic::view(state)
    }
}

#[test]
fn an_event_may_not_name_a_cause_on_a_branch_that_was_left() {
    // Go back to the choice at 4; entry 6, an event of the first ending, is left.
    let branched = back(&finished(), 4).game;
    let game = Game::<Backward>::rebuild(config(), Setup { start: 5 }, branched.log().to_vec())
        .expect("the same log, read by the same vocabulary");
    let input = Input {
        decision: DecisionId(4),
        state_version: game.state_version(),
        answer: Answer::Decrement { by: 1 },
    };
    assert!(branched.advance(Some(input.clone())).accepted);
    let answered = game.advance(Some(input));
    assert!(!answered.accepted);
    assert_eq!(codes(&answered), [DiagnosticCode::RulesetFault]);
    assert_eq!(answered.game, game);
}

// Manual override (D35, D37, D38).

fn manual(game: &Game<Synthetic>, to: u32) -> ManualOverride<Change> {
    ManualOverride {
        state_version: game.state_version(),
        reason: "the table agreed".into(),
        replaces: Vec::new(),
        change: Change::SetCounter { to },
    }
}

#[test]
fn an_override_changes_the_state_withdraws_what_was_pending_and_asks_again() {
    let suspended = start(3).game;
    let withdrawn = suspended.pending()[0].id;
    let result = suspended.manual_override(manual(&suspended, 10));
    assert!(result.accepted);
    assert_eq!(result.status, Status::Suspended);
    let seq = suspended.state_version();
    assert!(matches!(
        result.game.log()[seq as usize],
        LogEntry::Override { .. }
    ));
    assert_eq!(result.events.len(), 1);
    assert_eq!(
        result.events[0].event,
        Event::Overridden { from: 3, to: 10 }
    );
    assert!(result.events[0].rules.is_empty());
    assert_eq!(result.events[0].caused_by, Some(seq));
    assert_eq!(result.game.view(), View { counter: 10 });
    assert_eq!(result.game.pending().len(), 1);
    assert_eq!(result.game.pending()[0].prompt, Prompt::JudgeSignal);

    let late = Input {
        decision: withdrawn,
        state_version: result.game.state_version(),
        answer: Answer::Decrement { by: 1 },
    };
    let answered = result.game.advance(Some(late));
    assert_eq!(codes(&answered), [DiagnosticCode::UnknownDecision]);
}

#[test]
fn refuses_a_bad_override_and_leaves_the_game_as_it_was() {
    let game = start(3).game;
    let stale = ManualOverride {
        state_version: 0,
        ..manual(&game, 10)
    };
    let blank = ManualOverride {
        reason: "  ".into(),
        ..manual(&game, 10)
    };
    let cases = [
        (stale, DiagnosticCode::StaleInput),
        (blank, DiagnosticCode::InvalidInput),
        (manual(&game, 101), DiagnosticCode::InvalidInput),
        // Setting the counter to what it is changes nothing.
        (manual(&game, 3), DiagnosticCode::InvalidInput),
    ];
    for (bad, code) in cases {
        let result = game.manual_override(bad);
        assert!(!result.accepted);
        assert_eq!(codes(&result), [code]);
        assert_eq!(result.status, Status::Suspended);
        assert_eq!(result.game, game);
    }
}

#[test]
fn an_override_continues_a_blocked_game_and_reopens_an_ended_one() {
    let blocked = start(13).game;
    assert_eq!(blocked.status(), Status::Blocked);
    let continued = blocked.manual_override(manual(&blocked, 4));
    assert!(continued.accepted);
    assert_eq!(continued.status, Status::Suspended);
    assert_eq!(continued.game.view(), View { counter: 3 });

    let ended = start(1).game;
    assert_eq!(ended.status(), Status::Terminal);
    let reopened = ended.manual_override(manual(&ended, 6));
    assert!(reopened.accepted);
    assert_eq!(reopened.status, Status::Suspended);
}

#[test]
fn an_override_is_rebuilt_replayed_and_explained_from_the_log() {
    let game = start(3).game;
    let overridden = game.manual_override(manual(&game, 10));
    let after = overridden.game;

    let rebuilt = Game::<Synthetic>::rebuild(config(), Setup { start: 3 }, after.log().to_vec())
        .expect("rebuilds");
    assert_eq!(rebuilt, after);

    let replayed =
        replay::<Synthetic>(config(), Setup { start: 3 }, after.acts()).expect("replays");
    assert_eq!(replayed.game, after);

    let chain = after.explain(overridden.events[0].seq);
    assert!(matches!(
        chain.as_slice(),
        [LogEntry::Event(_), LogEntry::Override { .. }]
    ));
}

#[test]
fn a_branch_can_undo_an_override_and_return_to_it() {
    let game = start(3).game;
    let before = game.state_version() - 1;
    let overridden = game.manual_override(manual(&game, 10)).game;
    let last = overridden.state_version() - 1;

    let undone = back(&overridden, before);
    assert!(undone.accepted);
    assert_eq!(undone.game.view(), View { counter: 3 });
    assert_eq!(undone.game.pending(), game.pending());

    let again = back(&undone.game, last);
    assert!(again.accepted);
    assert_eq!(again.game.view(), View { counter: 10 });
    assert_eq!(again.game.pending(), overridden.pending());
}

/// The synthetic game, but it asks every decision twice at once, and refuses
/// an override once the game has ended.
struct Doubled;
impl Ruleset for Doubled {
    const ID: &'static str = Synthetic::ID;
    const VERSION: &'static str = Synthetic::VERSION;
    type Setup = Setup;
    type State = State;
    type Event = Event;
    type Prompt = Prompt;
    type Answer = Answer;
    type Outcome = Outcome;
    type Change = Change;
    type View = View;
    fn init(config: &GameConfig, setup: &Setup) -> Result<State, Vec<String>> {
        Synthetic::init(config, setup)
    }
    fn apply(state: &mut State, event: &EventEntry<Event>) {
        Synthetic::apply(state, event)
    }
    fn step(state: &State) -> Step<Event, Prompt, Outcome> {
        match Synthetic::step(state) {
            Step::Suspend(drafts) => Step::Suspend([drafts.clone(), drafts].concat()),
            other => other,
        }
    }
    fn answer(
        state: &State,
        decision: &Decision<Prompt>,
        answer: &Answer,
    ) -> Result<Vec<EventDraft<Event>>, String> {
        Synthetic::answer(state, decision, answer)
    }
    fn manual_override(
        state: &State,
        status: Status,
        change: &Change,
    ) -> Result<Vec<EventDraft<Event>>, String> {
        if status == Status::Terminal {
            return Err("the game has ended".into());
        }
        Synthetic::manual_override(state, status, change)
    }
    fn view(state: &State) -> View {
        Synthetic::view(state)
    }
}

fn doubled(start: u32) -> Game<Doubled> {
    Game::<Doubled>::create(config(), Setup { start })
        .expect("setup is legal")
        .advance(None)
        .game
}

fn set(game: &Game<Doubled>, to: u32) -> ManualOverride<Change> {
    ManualOverride {
        state_version: game.state_version(),
        reason: "a gap".into(),
        replaces: Vec::new(),
        change: Change::SetCounter { to },
    }
}

#[test]
fn the_ruleset_is_told_where_the_game_stands() {
    let ended = doubled(1);
    assert_eq!(ended.status(), Status::Terminal);
    let refused = ended.manual_override(set(&ended, 4));
    assert!(!refused.accepted);
    assert_eq!(codes(&refused), [DiagnosticCode::InvalidInput]);

    let blocked = doubled(13);
    assert!(blocked.manual_override(set(&blocked, 4)).accepted);
}

#[test]
fn an_override_after_part_of_a_batch_withdraws_the_rest_and_asks_again() {
    let twice = doubled(3);
    assert_eq!(twice.pending().len(), 2);
    let half = twice
        .advance(Some(Input {
            decision: twice.pending()[0].id,
            state_version: twice.state_version(),
            answer: Answer::Decrement { by: 1 },
        }))
        .game;
    let rest = half.pending()[0].id;
    assert_eq!(half.pending().len(), 1);

    let result = half.manual_override(set(&half, 6));
    assert!(result.accepted);
    assert_eq!(result.game.view(), View { counter: 6 });
    assert_eq!(result.game.pending().len(), 2);
    assert!(result.game.pending().iter().all(|d| d.id != rest));
}

/// The synthetic game, but an override also commits what a rule requires of
/// the changed state (D93): to 0 it is only that consequence, with no change.
struct Consequent;
impl Ruleset for Consequent {
    const ID: &'static str = Synthetic::ID;
    const VERSION: &'static str = Synthetic::VERSION;
    type Setup = Setup;
    type State = State;
    type Event = Event;
    type Prompt = Prompt;
    type Answer = Answer;
    type Outcome = Outcome;
    type Change = Change;
    type View = View;
    fn init(config: &GameConfig, setup: &Setup) -> Result<State, Vec<String>> {
        Synthetic::init(config, setup)
    }
    fn apply(state: &mut State, event: &EventEntry<Event>) {
        Synthetic::apply(state, event)
    }
    fn step(state: &State) -> Step<Event, Prompt, Outcome> {
        Synthetic::step(state)
    }
    fn answer(
        state: &State,
        decision: &Decision<Prompt>,
        answer: &Answer,
    ) -> Result<Vec<EventDraft<Event>>, String> {
        Synthetic::answer(state, decision, answer)
    }
    fn manual_override(
        state: &State,
        status: Status,
        change: &Change,
    ) -> Result<Vec<EventDraft<Event>>, String> {
        let Change::SetCounter { to } = *change;
        let consequence = EventDraft::new(
            Event::Decremented {
                by: 1,
                to: to.saturating_sub(1),
            },
            "SYN-1",
        );
        if to == 0 {
            return Ok(vec![consequence]);
        }
        let mut drafts = Synthetic::manual_override(state, status, change)?;
        drafts.push(consequence);
        Ok(drafts)
    }
    fn view(state: &State) -> View {
        Synthetic::view(state)
    }
}

#[test]
fn an_overrides_consequences_cite_their_rules_and_the_override_as_cause() {
    let game = Game::<Consequent>::create(config(), Setup { start: 3 })
        .expect("setup is legal")
        .advance(None)
        .game;
    let seq = game.state_version();
    let manual = |to| ManualOverride {
        state_version: seq,
        reason: "a gap".into(),
        replaces: Vec::new(),
        change: Change::SetCounter { to },
    };
    let result = game.manual_override(manual(10));
    assert!(result.accepted, "{:?}", result.diagnostics);
    assert_eq!(
        result.events[0].event,
        Event::Overridden { from: 3, to: 10 }
    );
    assert!(result.events[0].rules.is_empty());
    assert_eq!(result.events[1].rules, [RuleId::new("SYN-1")]);
    assert!(
        result
            .events
            .iter()
            .take(2)
            .all(|e| e.caused_by == Some(seq))
    );

    // Only a consequence, no change: the override changes nothing.
    let refused = game.manual_override(manual(0));
    assert!(!refused.accepted);
    assert_eq!(codes(&refused), [DiagnosticCode::InvalidInput]);
}

#[test]
fn an_override_replaces_only_a_rule_an_event_or_decision_cited() {
    let game = start(3).game;
    // At 3 nothing ran down yet: only the decision cites a rule (SYN-CHOICE).
    let replacing = |rule: &str| ManualOverride {
        replaces: vec![RuleId::new(rule)],
        ..manual(&game, 10)
    };
    assert!(game.manual_override(replacing("SYN-CHOICE")).accepted);
    let refused = game.manual_override(replacing("SYN-AUTO"));
    assert!(!refused.accepted);
    assert_eq!(codes(&refused), [DiagnosticCode::InvalidInput]);
}
