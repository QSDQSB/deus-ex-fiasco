//! Checks by the adapter's implementer, on the recorded games under
//! `tests/propositions/tb/recordings`: what the adapter owes whatever the game
//! (it appends nothing, its two constructors agree, it repeats the view, and
//! it gives no value for what it does not hold). The expected verdicts of
//! particular propositions about particular games are the independent
//! fixtures' (`tests/propositions/tb`), not these.

use clocktower_domain::{GameConfig, PlayerId, Seq};
use clocktower_game_context::{TbContext, tb::script};
use clocktower_propositions::{
    Alignment, CharacterId, CharacterType, DiagnosticCode, Expr, IssueCode, Limits, Lookup,
    MomentLookup, SemanticContext, TimeRef, Verdict, evaluate, parse,
};
use clocktower_rulesets::tb::Tb;
use clocktower_rulesets::tb::vocabulary::{self as words, View};
use clocktower_runtime::Session;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

struct Saved {
    name: String,
    config: GameConfig,
    setup: Value,
    log: Value,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn saved_games() -> Vec<Saved> {
    let dir = root().join("tests/propositions/tb/recordings");
    let mut paths: Vec<PathBuf> = fs::read_dir(&dir)
        .expect("the recorded games")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "no recorded game was found");
    paths
        .into_iter()
        .map(|path| {
            let file: Value =
                serde_json::from_str(&fs::read_to_string(&path).expect("readable")).expect("JSON");
            Saved {
                name: path.display().to_string(),
                config: serde_json::from_value(file["config"].clone()).expect("a config"),
                setup: file["setup"].clone(),
                log: file["log"].clone(),
            }
        })
        .collect()
}

fn restore(saved: &Saved) -> Box<dyn Session> {
    clocktower_runtime::playable::<Tb>()
        .restore(saved.config.clone(), saved.setup.clone(), saved.log.clone())
        .unwrap_or_else(|found| panic!("{} does not rebuild: {found:?}", saved.name))
}

fn tree(value: Value) -> Expr {
    parse(&value.to_string(), &Limits::default()).expect("a proposition")
}

fn alive_now(player: &str) -> Value {
    json!({"op": "alive", "player": {"op": "player", "id": player}, "basis": "actual", "at": "now"})
}

/// Propositions that touch every kind of question the context is asked.
fn probes(last: Seq) -> Vec<Value> {
    vec![
        json!({"op": "compare", "cmp": "ge", "left": {"op": "count", "of": {"op": "filter", "var": "x", "in": {"op": "allPlayers"},
            "where": {"op": "alive", "player": {"op": "var", "name": "x"}, "basis": "actual", "at": "now"}}}, "right": {"op": "int", "value": 0}}),
        json!({"op": "exists", "var": "x", "in": {"op": "allPlayers"}, "where": {"op": "compare", "cmp": "eq",
            "left": {"op": "typeOf", "player": {"op": "var", "name": "x"}, "basis": "actual", "at": "now"},
            "right": {"op": "characterType", "value": "Demon"}}}),
        json!({"op": "alive", "player": {"op": "player", "id": "p1"}, "basis": "actual", "at": {"entry": last}}),
        json!({"op": "alive", "player": {"op": "player", "id": "p1"}, "basis": "actual", "at": {"dawn": 1}}),
        json!({"op": "alive", "player": {"op": "player", "id": "p1"}, "basis": "apparent", "at": "now"}),
        json!({"op": "fact", "name": "anything"}),
    ]
}

#[test]
fn building_and_using_a_context_appends_nothing() {
    for saved in saved_games() {
        let session = restore(&saved);
        let before = (
            session.log(),
            session.pending(),
            session.view(),
            session.state_version(),
        );
        assert_eq!(before.0, saved.log, "{}: the log as recorded", saved.name);

        let context = TbContext::from_session(&saved.config, &saved.setup, session.as_ref())
            .unwrap_or_else(|found| panic!("{}: {found:?}", saved.name));
        let last = context.snapshot().state_version - 1;
        for probe in probes(last) {
            evaluate(&context, &tree(probe), &Limits::default()).expect("evaluates");
        }

        let after = (
            session.log(),
            session.pending(),
            session.view(),
            session.state_version(),
        );
        assert_eq!(before, after, "{}: the game changed", saved.name);
        assert!(session.audit().is_empty(), "{}: audit", saved.name);
        // The history still replays to the same game.
        let again = clocktower_runtime::playable::<Tb>()
            .restore(saved.config.clone(), saved.setup.clone(), after.0)
            .unwrap_or_else(|found| panic!("{}: {found:?}", saved.name));
        assert_eq!(again.log(), saved.log, "{}: the replayed log", saved.name);
        assert_eq!(again.view(), before.2, "{}: the replayed view", saved.name);
    }
}

#[test]
fn the_log_and_the_live_session_give_the_same_context() {
    for saved in saved_games() {
        let session = restore(&saved);
        let live = TbContext::from_session(&saved.config, &saved.setup, session.as_ref())
            .unwrap_or_else(|found| panic!("{}: {found:?}", saved.name));
        let replayed = TbContext::from_log(&saved.config, &saved.setup, &saved.log)
            .unwrap_or_else(|found| panic!("{}: {found:?}", saved.name));
        assert_eq!(live, replayed, "{}", saved.name);
        assert_eq!(
            live.snapshot().state_version,
            saved.log.as_array().map_or(0, Vec::len) as Seq,
            "{}: the state version is the length of the log",
            saved.name
        );
        assert!(
            live.snapshot().game.starts_with("derived."),
            "{}",
            saved.name
        );
    }
}

#[test]
fn the_context_repeats_the_view() {
    for saved in saved_games() {
        let session = restore(&saved);
        let view: View = serde_json::from_value(session.view()).expect("a view");
        let context = TbContext::from_session(&saved.config, &saved.setup, session.as_ref())
            .unwrap_or_else(|found| panic!("{}: {found:?}", saved.name));
        let MomentLookup::At(now) = context.moment(TimeRef::Now) else {
            panic!("{}: now does not resolve", saved.name);
        };
        assert_eq!(now, session.state_version() - 1, "{}", saved.name);
        assert_eq!(context.vocabulary().players, saved.config.players);
        assert_eq!(view.players.len(), saved.config.players.len());
        let mut alive = 0;
        for seen in &view.players {
            let who = &seen.player;
            assert_eq!(
                context.character(who, now),
                Lookup::Known(CharacterId(seen.character.0.clone())),
                "{}: {who}'s character",
                saved.name
            );
            let alignment = match seen.alignment {
                words::Alignment::Good => Alignment::Good,
                words::Alignment::Evil => Alignment::Evil,
            };
            assert_eq!(context.alignment(who, now), Lookup::Known(alignment));
            let lives = seen.life == words::Life::Alive;
            alive += u32::from(lives);
            assert_eq!(context.alive(who, now), Lookup::Known(lives));
            let verdict = evaluate(&context, &tree(alive_now(&who.0)), &Limits::default())
                .expect("evaluates")
                .verdict;
            assert_eq!(verdict == Verdict::True, lives, "{}: {who}", saved.name);
        }
        assert_eq!(alive, view.alive, "{}: the view's own count", saved.name);
    }
}

fn verdict_and_codes(context: &TbContext, proposition: Value) -> (Verdict, Vec<IssueCode>) {
    let evaluation = evaluate(context, &tree(proposition), &Limits::default()).expect("evaluates");
    (
        evaluation.verdict,
        evaluation.issues.iter().map(|issue| issue.code).collect(),
    )
}

#[test]
fn what_the_context_does_not_hold_is_never_a_value() {
    for saved in saved_games() {
        let context = TbContext::from_log(&saved.config, &saved.setup, &saved.log)
            .unwrap_or_else(|found| panic!("{}: {found:?}", saved.name));
        let version = context.snapshot().state_version;
        let p1 = || json!({"op": "player", "id": "p1"});
        let unknown = |proposition: Value, code: IssueCode| {
            assert_eq!(
                verdict_and_codes(&context, proposition.clone()),
                (Verdict::Unknown, vec![code]),
                "{}: {proposition}",
                saved.name
            );
        };

        // Every earlier moment, and every start of a day or a night.
        if version >= 2 {
            unknown(
                json!({"op": "alive", "player": p1(), "basis": "actual", "at": {"entry": version - 2}}),
                IssueCode::HistoryUnavailable,
            );
        }
        for at in [json!({"dawn": 1}), json!({"dusk": 1}), json!({"dawn": 40})] {
            unknown(
                json!({"op": "alive", "player": p1(), "basis": "actual", "at": at}),
                IssueCode::HistoryUnavailable,
            );
        }
        // An entry the log does not have yet.
        assert_eq!(
            verdict_and_codes(
                &context,
                json!({"op": "alive", "player": p1(), "basis": "actual", "at": {"entry": version}})
            ),
            (Verdict::Undefined, vec![IssueCode::MomentNotReached]),
            "{}",
            saved.name
        );
        // The last entry is the present.
        assert_eq!(
            verdict_and_codes(
                &context,
                json!({"op": "alive", "player": p1(), "basis": "actual", "at": {"entry": version - 1}})
            ),
            verdict_and_codes(&context, alive_now("p1")),
            "{}",
            saved.name
        );

        // What a player thinks, and how they appear: not the actual values.
        unknown(
            json!({"op": "compare", "cmp": "eq",
                "left": {"op": "characterOf", "player": p1(), "basis": "perceived", "at": "now"},
                "right": {"op": "characterOf", "player": p1(), "basis": "actual", "at": "now"}}),
            IssueCode::MissingFact,
        );
        unknown(
            json!({"op": "alive", "player": p1(), "basis": "apparent", "at": "now"}),
            IssueCode::MissingFact,
        );
        unknown(
            json!({"op": "fact", "name": "anything"}),
            IssueCode::MissingExternalFact,
        );
        unknown(
            json!({"op": "in", "player": p1(), "set": {"op": "group", "name": "anyone"}}),
            IssueCode::MissingGroup,
        );

        // No determination is named, so a registration is not a valid question here.
        let registered = tree(json!({"op": "compare", "cmp": "eq",
            "left": {"op": "alignmentOf", "player": p1(), "basis": {"registered": {"for": "any"}}},
            "right": {"op": "alignment", "value": "Good"}}));
        let refused = evaluate(&context, &registered, &Limits::default())
            .expect_err("a registration cannot be asked");
        assert_eq!(
            refused.iter().map(|d| d.code).collect::<Vec<_>>(),
            vec![DiagnosticCode::UnknownDetermination],
            "{}",
            saved.name
        );
        let p1 = PlayerId(String::from("p1"));
        let any = clocktower_propositions::DeterminationId::new("any");
        assert_eq!(context.registered_alignment(&p1, &any), Lookup::Unavailable);
        assert_eq!(context.registered_type(&p1, &any), Lookup::Unavailable);
        assert_eq!(context.registered_character(&p1, &any), Lookup::Unavailable);
    }
}

#[test]
fn the_script_is_the_rulesets_table_without_its_travellers() {
    let script = script();
    assert_eq!(script.id, "tb");
    let table = clocktower_rulesets::tb::characters();
    let travellers = table
        .iter()
        .filter(|(_, of)| *of == words::CharacterType::Traveller)
        .count();
    assert_eq!(script.characters.len() + travellers, table.len());
    for (character, of) in &table {
        let held = script.characters.get(&CharacterId(character.0.clone()));
        let expected = match of {
            words::CharacterType::Townsfolk => Some(CharacterType::Townsfolk),
            words::CharacterType::Outsider => Some(CharacterType::Outsider),
            words::CharacterType::Minion => Some(CharacterType::Minion),
            words::CharacterType::Demon => Some(CharacterType::Demon),
            words::CharacterType::Traveller | words::CharacterType::Fabled => None,
        };
        assert_eq!(held.copied(), expected, "{}", character.0);
    }
}

#[test]
fn a_game_that_cannot_be_described_is_refused() {
    let saved = saved_games().into_iter().next().expect("a game");
    let playable = clocktower_runtime::playable::<Tb>();

    // Created and never advanced: the history is empty.
    let fresh = playable
        .create(saved.config.clone(), saved.setup.clone())
        .expect("a game");
    assert_eq!(fresh.state_version(), 0);
    assert!(TbContext::from_session(&saved.config, &saved.setup, fresh.as_ref()).is_err());

    // A config that is not the game's.
    let session = restore(&saved);
    let mut other = saved.config.clone();
    other.players.pop();
    assert!(TbContext::from_session(&other, &saved.setup, session.as_ref()).is_err());
    let mut other = saved.config.clone();
    other.ruleset = String::from("synthetic");
    assert!(TbContext::from_session(&other, &saved.setup, session.as_ref()).is_err());

    // A history edited by hand.
    let mut log = saved.log.as_array().cloned().expect("a log");
    log.remove(log.len() / 2);
    assert!(TbContext::from_log(&saved.config, &saved.setup, &Value::Array(log)).is_err());

    // The id is derived from the config and the setup, and says so.
    let context = TbContext::from_log(&saved.config, &saved.setup, &saved.log).expect("a context");
    let mut renamed = saved.config.clone();
    renamed.players[0].name = String::from("someone else");
    let session = restore(&saved);
    let other =
        TbContext::from_session(&renamed, &saved.setup, session.as_ref()).expect("a context");
    assert_ne!(context.snapshot().game, other.snapshot().game);
}

/// Phase I's crates do not depend on Phase II's (D-proc-phase2-parallel-track).
#[test]
fn the_engine_does_not_depend_on_phase_two() {
    let phase_two = [
        "clocktower-propositions",
        "clocktower-mapper",
        "clocktower-game-context",
        "clocktower-prop",
    ];
    for member in [
        "crates/domain",
        "crates/engine",
        "crates/runtime",
        "crates/rulesets",
        "crates/synthetic",
        "crates/harness",
        "apps/cli",
        "apps/grimoire",
        "apps/pin",
        "apps/randsim",
    ] {
        let manifest = fs::read_to_string(root().join(member).join("Cargo.toml"))
            .unwrap_or_else(|error| panic!("{member}: {error}"));
        for name in phase_two {
            assert!(!manifest.contains(name), "{member} depends on {name}");
        }
    }
}
