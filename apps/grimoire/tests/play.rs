//! The grimoire's HTTP API, driven in-process: the same calls the page makes.

use clocktower_grimoire::{App, store};
use clocktower_runtime::playable;
use clocktower_synthetic::Synthetic;
use serde_json::{Value, json};
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn games(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("grimoire-play-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    dir
}

fn tb(name: &str) -> App {
    let tb = clocktower_rulesets::all()
        .into_iter()
        .find(|p| p.id() == "tb")
        .expect("tb is built in");
    App::new(root(), games(name), tb).expect("app")
}

fn call(app: &mut App, method: &str, path: &str, body: Value) -> (u16, Value) {
    let response = app.handle(method, path, body.to_string().as_bytes());
    let value = serde_json::from_slice(&response.body).unwrap_or(Value::Null);
    (response.status, value)
}

/// The five-player example's setup, as the page's setup screen sends it.
fn five_players() -> Value {
    let example: Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("examples/tb-five-players.json")).expect("example"),
    )
    .expect("json");
    json!({ "players": 5, "characters": example["characters"] })
}

fn answer(app: &mut App, state: &Value, answer: Value) -> Value {
    let (status, state) = call(
        app,
        "POST",
        "/api/answer",
        json!({
            "decision": state["pending"][0]["id"],
            "stateVersion": state["stateVersion"],
            "answer": answer,
        }),
    );
    assert_eq!(status, 200, "{state}");
    state
}

fn saved(app: &mut App) -> Value {
    store::load(app.file().expect("a game")).expect("saved game")
}

#[test]
fn the_example_game_plays_to_a_win_over_http() {
    let mut app = tb("win");
    let (status, mut state) = call(&mut app, "POST", "/api/new", five_players());
    assert_eq!(status, 200, "{state}");
    assert_eq!(state["players"][2]["name"], "3");
    let answers = std::fs::read_to_string(root().join("examples/tb-five-players-evil-wins.txt"))
        .expect("answers");
    for line in answers.lines().filter(|line| !line.trim().is_empty()) {
        state = answer(&mut app, &state, serde_json::from_str(line).expect("json"));
        assert_eq!(
            state["report"]["accepted"], true,
            "{line}: {}",
            state["report"]
        );
    }
    assert_eq!(state["report"]["status"], "TERMINAL");
    assert_eq!(
        state["report"]["outcome"],
        json!({ "Won": { "team": "Evil" } })
    );
    // Every accepted act is on disk: the saved log is the session's.
    assert_eq!(saved(&mut app)["log"], state["log"]);
    assert_eq!(saved(&mut app)["status"], "TERMINAL");
}

#[test]
fn a_stale_answer_is_refused_and_state_unchanged() {
    let mut app = tb("stale");
    let (_, first) = call(&mut app, "POST", "/api/new", five_players());
    let second = answer(&mut app, &first, json!({ "type": "EyesClosed" }));
    // A second tab still showing the first state answers again.
    let (status, refused) = call(
        &mut app,
        "POST",
        "/api/answer",
        json!({
            "decision": first["pending"][0]["id"],
            "stateVersion": first["stateVersion"],
            "answer": { "type": "EyesClosed" },
        }),
    );
    assert_eq!(status, 200);
    assert_eq!(refused["report"]["accepted"], false);
    assert_eq!(refused["report"]["diagnostics"][0]["code"], "STALE_INPUT");
    assert_eq!(refused["stateVersion"], second["stateVersion"]);
    assert_eq!(refused["log"], second["log"]);
    assert_eq!(saved(&mut app)["log"], second["log"]);
}

#[test]
fn an_illegal_setup_is_refused_with_the_engines_reason() {
    let mut app = tb("setup");
    let (status, body) = call(
        &mut app,
        "POST",
        "/api/new",
        json!({ "players": 5, "characters": { "p1": "imp" } }),
    );
    assert_eq!(status, 400);
    assert!(
        !body["diagnostics"]
            .as_array()
            .expect("diagnostics")
            .is_empty()
    );
    let (_, state) = call(&mut app, "GET", "/api/state", json!(null));
    assert_eq!(state["game"], Value::Null);
}

#[test]
fn a_blocked_engine_reports_its_stop_and_go_back_still_works() {
    // The made-up counting game stops at 13 (SYN-GAP): from 15, answering
    // "no signal" counts down to it.
    let mut app = App::new(root(), games("blocked"), playable::<Synthetic>()).expect("app");
    let (_, start) = call(
        &mut app,
        "POST",
        "/api/new",
        json!({ "players": 1, "start": 15 }),
    );
    let blocked = answer(
        &mut app,
        &start,
        json!({ "type": "Signal", "given": false }),
    );
    assert_eq!(blocked["report"]["status"], "BLOCKED");
    assert_eq!(blocked["report"]["diagnostics"][0]["code"], "UNSUPPORTED");
    assert_eq!(blocked["pending"], json!([]));
    // Back to where the game rested before the answer.
    let input = blocked["log"]
        .as_array()
        .expect("log")
        .iter()
        .position(|entry| entry["kind"] == "input")
        .expect("an input");
    let (_, back) = call(
        &mut app,
        "POST",
        "/api/branch",
        json!({ "stateVersion": blocked["stateVersion"], "to": input - 1 }),
    );
    assert_eq!(back["report"]["accepted"], true, "{}", back["report"]);
    assert_eq!(back["report"]["status"], "SUSPENDED");
    assert_eq!(back["pending"], start["pending"]);
}

#[test]
fn go_back_then_reanswer_keeps_the_left_branch_in_the_log() {
    let mut app = tb("branch");
    let (_, start) = call(&mut app, "POST", "/api/new", five_players());
    let closed = answer(&mut app, &start, json!({ "type": "EyesClosed" }));
    let poisoned = answer(
        &mut app,
        &closed,
        json!({ "type": "PoisonerChose", "target": "p2" }),
    );
    let to = poisoned["log"]
        .as_array()
        .expect("log")
        .iter()
        .rposition(|entry| entry["kind"] == "input")
        .expect("input")
        - 1;
    let (_, back) = call(
        &mut app,
        "POST",
        "/api/branch",
        json!({ "stateVersion": poisoned["stateVersion"], "to": to }),
    );
    assert_eq!(back["pending"][0]["prompt"]["type"], "PoisonerChooses");
    let again = answer(
        &mut app,
        &back,
        json!({ "type": "PoisonerChose", "target": "p3" }),
    );
    let log = again["log"].as_array().expect("log");
    let active = again["active"].as_array().expect("active");
    let on = |seq: usize| active.iter().any(|a| a.as_u64() == Some(seq as u64));
    let chose = |target: &str| {
        log.iter()
            .position(|e| e["event"]["type"] == "PoisonerChose" && e["event"]["target"] == target)
            .expect("the choice is in the log")
    };
    assert!(!on(chose("p2")), "the first choice is left");
    assert!(on(chose("p3")), "the second choice is active");
    assert_eq!(saved(&mut app)["log"], again["log"]);
}

#[test]
fn notes_and_names_are_saved_with_the_game_and_never_sent_to_the_engine() {
    let mut app = tb("notes");
    let (_, start) = call(&mut app, "POST", "/api/new", five_players());
    let notes = json!([{ "id": "n1", "player": "p3", "icon": "monk", "label": "claims Monk" }]);
    let (_, state) = call(&mut app, "POST", "/api/notes", json!({ "notes": notes }));
    assert_eq!(state["notes"], notes);
    assert_eq!(state["log"], start["log"], "a note is not an act");
    let (_, state) = call(&mut app, "POST", "/api/names", json!({ "p1": "Ann" }));
    assert_eq!(state["names"], json!({ "p1": "Ann" }));
    let file = saved(&mut app);
    assert_eq!(file["notes"], notes);
    assert_eq!(file["names"], json!({ "p1": "Ann" }));
    let (status, _) = call(&mut app, "POST", "/api/names", json!({ "p9": "X" }));
    assert_eq!(status, 400);
}

#[test]
fn an_override_needs_a_reason() {
    let mut app = App::new(root(), games("override"), playable::<Synthetic>()).expect("app");
    let (_, start) = call(
        &mut app,
        "POST",
        "/api/new",
        json!({ "players": 1, "start": 15 }),
    );
    let change = |reason: &str| {
        json!({
            "stateVersion": start["stateVersion"], "reason": reason, "replaces": [],
            "change": { "type": "SetCounter", "to": 9 },
        })
    };
    let (status, _) = call(&mut app, "POST", "/api/override", change(" "));
    assert_eq!(status, 400);
    let (_, state) = call(&mut app, "POST", "/api/override", change("miscounted"));
    assert_eq!(state["report"]["accepted"], true, "{}", state["report"]);
    assert_eq!(state["view"]["counter"], 9);
}

#[test]
fn unknown_path_is_404_and_files_stay_inside_their_folders() {
    let mut app = tb("paths");
    for path in [
        "/nope",
        "/web/../Cargo.toml",
        "/icons/../../Cargo.toml",
        "/api/nope",
    ] {
        assert_eq!(app.handle("GET", path, b"").status, 404, "{path}");
    }
    assert_eq!(app.handle("GET", "/", b"").status, 200);
    assert_eq!(app.handle("GET", "/icons/imp.webp", b"").status, 200);
    let (status, games) = call(&mut app, "GET", "/api/games", json!(null));
    assert_eq!((status, games), (200, json!([])));
    let (status, _) = call(
        &mut app,
        "POST",
        "/api/resume",
        json!({ "file": "../x.json" }),
    );
    assert_eq!(status, 400);
}

fn tb_in(dir: &std::path::Path) -> App {
    let tb = clocktower_rulesets::all()
        .into_iter()
        .find(|p| p.id() == "tb")
        .expect("tb is built in");
    App::new(root(), dir.to_path_buf(), tb).expect("app")
}

#[test]
fn resume_rebuilds_the_same_state_and_notes_survive_a_restart() {
    let mut app = tb("resume");
    let (_, start) = call(&mut app, "POST", "/api/new", five_players());
    let closed = answer(&mut app, &start, json!({ "type": "EyesClosed" }));
    let poisoned = answer(
        &mut app,
        &closed,
        json!({ "type": "PoisonerChose", "target": "p2" }),
    );
    let notes = json!([{ "id": "n1", "player": "p2", "icon": null, "label": "quiet" }]);
    call(&mut app, "POST", "/api/notes", json!({ "notes": notes }));
    call(&mut app, "POST", "/api/names", json!({ "p2": "Bo" }));
    let file = app.file().expect("a game").to_path_buf();
    let name = file.file_name().and_then(|n| n.to_str()).expect("name");

    // The grimoire is restarted: a new process sees only the games folder.
    let mut again = tb_in(file.parent().expect("dir"));
    let (_, games) = call(&mut again, "GET", "/api/games", json!(null));
    assert_eq!(games[0]["file"], name);
    assert_eq!(games[0]["status"], "SUSPENDED");
    let (status, resumed) = call(&mut again, "POST", "/api/resume", json!({ "file": name }));
    assert_eq!(status, 200, "{resumed}");
    for key in ["view", "pending", "log", "stateVersion", "active"] {
        assert_eq!(resumed[key], poisoned[key], "{key}");
    }
    assert_eq!(resumed["notes"], notes);
    assert_eq!(resumed["names"], json!({ "p2": "Bo" }));
    // And play goes on from there, into the same file.
    assert_eq!(
        resumed["pending"][0]["prompt"]["type"],
        "InvestigatorLearns"
    );
    let shown = json!({ "marked": "p4", "wrong": "p1", "character": "poisoner" });
    let next = answer(
        &mut again,
        &resumed,
        json!({ "type": "InvestigatorShown", "shown": shown }),
    );
    assert_eq!(next["report"]["accepted"], true, "{}", next["report"]);
    assert_eq!(again.file(), Some(file.as_path()));
}

#[test]
fn a_tampered_file_is_refused_and_left_unchanged() {
    let mut app = tb("tampered");
    let (_, start) = call(&mut app, "POST", "/api/new", five_players());
    answer(&mut app, &start, json!({ "type": "EyesClosed" }));
    let file = app.file().expect("a game").to_path_buf();
    let name = file
        .file_name()
        .and_then(|n| n.to_str())
        .expect("name")
        .to_string();
    // Hand-edit the history: the Dusk event now claims night 9.
    let mut saved = store::load(&file).expect("saved");
    for entry in saved["log"].as_array_mut().expect("log") {
        if entry["event"]["type"] == "Dusk" {
            entry["event"]["night"] = json!(9);
        }
    }
    store::save(&file, &saved).expect("save");
    let before = std::fs::read(&file).expect("read");

    let mut again = tb_in(file.parent().expect("dir"));
    let (status, refused) = call(&mut again, "POST", "/api/resume", json!({ "file": name }));
    assert_eq!(status, 400);
    assert_eq!(refused["error"], "file_refused");
    assert!(
        !refused["diagnostics"]
            .as_array()
            .expect("reasons")
            .is_empty()
    );
    assert_eq!(
        std::fs::read(&file).expect("read"),
        before,
        "the file is not modified"
    );
    let (_, state) = call(&mut again, "GET", "/api/state", json!(null));
    assert_eq!(state["game"], Value::Null);
}
