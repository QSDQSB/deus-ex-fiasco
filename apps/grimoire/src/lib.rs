//! The Storyteller's grimoire (D92): one live game held in a runtime
//! [`Session`], served to the owner's own browser. It holds no game logic:
//! every state it shows comes from the session, every act it sends is checked
//! by the engine, and the game is on disk after every accepted act.

pub mod http;
pub mod store;

use clocktower_domain::{
    Branch, DecisionId, GameConfig, Input, ManualOverride, Player, PlayerId, Seq,
};
use clocktower_runtime::{Playable, Report, Session};
use http::Response;
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};

/// Whether the engine's Trouble Brewing override vocabulary exists yet (plan
/// task E3). Until it does, every change is refused by the engine anyway; the
/// page disables Override and says why.
pub const OVERRIDE_AVAILABLE: bool = false;
/// Whether the runtime can rebuild a session from a saved log (plan task E1).
pub const RESUME_AVAILABLE: bool = false;

/// The teams a game is set up from, in the order the setup lists them.
/// Travellers are outside Phase 1 and are not offered.
const TEAMS: [&str; 4] = ["townsfolk", "outsider", "minion", "demon"];

pub struct App {
    root: PathBuf,
    games: PathBuf,
    playable: Box<dyn Playable>,
    characters: Value,
    game: Option<Game>,
}

struct Game {
    file: PathBuf,
    config: GameConfig,
    setup: Value,
    session: Box<dyn Session>,
    /// The last transition: shown until the next act, a refusal included.
    report: Report,
    notes: Value,
    names: Map<String, Value>,
    save_error: Option<String>,
}

impl Game {
    fn save(&mut self) {
        let file = json!({
            "config": self.config,
            "setup": self.setup,
            "log": self.session.log(),
            "notes": self.notes,
            "names": self.names,
            "status": self.report.status,
        });
        self.save_error = store::save(&self.file, &file)
            .err()
            .map(|error| format!("{}: {error}", self.file.display()));
    }
}

/// The script's characters, for the page: name, team and ability in English
/// (`script-tool/roles.json`) and Chinese (each zh-wiki page's link name and
/// its 角色能力 paragraph). A character without both is an error; a
/// ruleset that is not a script (the made-up counting game) has none.
pub fn characters(root: &Path, edition: &str) -> Result<Value, String> {
    let roles = store::load(&root.join("specs/sources/script-tool/roles.json"))?;
    let mut out = Vec::new();
    for team in TEAMS {
        for role in roles.as_array().into_iter().flatten() {
            if role["edition"] != edition || role["team"] != team {
                continue;
            }
            let id = role["id"].as_str().unwrap_or_default();
            let page = root.join(format!("specs/sources/zh-wiki/{id}.wiki"));
            let wiki = std::fs::read_to_string(&page)
                .map_err(|error| format!("{}: {error}", page.display()))?;
            let zh = wiki
                .split_once("link=")
                .and_then(|(_, rest)| rest.split_once('|'))
                .map(|(name, _)| name.trim().to_string())
                .filter(|name| !name.is_empty())
                .ok_or_else(|| format!("{}: no link= name", page.display()))?;
            let ability_zh = wiki
                .split_once("== 角色能力 ==")
                .map(|(_, rest)| {
                    rest.lines()
                        .skip_while(|line| line.trim().is_empty())
                        .take_while(|line| !line.trim().is_empty() && !line.starts_with("=="))
                        .map(|line| line.trim().trim_matches('\''))
                        .collect::<Vec<_>>()
                        .join("")
                })
                .filter(|ability| !ability.is_empty())
                .ok_or_else(|| format!("{}: no 角色能力 paragraph", page.display()))?;
            out.push(json!({
                "id": id,
                "team": team,
                "en": role["name"],
                "zh": zh,
                "ability_en": role["ability"],
                "ability_zh": ability_zh,
            }));
        }
    }
    Ok(Value::Array(out))
}

/// The entries of the active branch of a log (D53): from the last entry back,
/// each entry's parent is the one before it, a branch's the entry it returns
/// to. The kernel's `active_path`, read from the JSON log; every other entry
/// is left.
pub fn active(log: &Value) -> Vec<Seq> {
    let entries = log.as_array().map_or(&[][..], Vec::as_slice);
    let mut path = Vec::new();
    let mut cursor = entries.len().checked_sub(1);
    while let Some(at) = cursor {
        path.push(at as Seq);
        cursor = match entries.get(at) {
            Some(entry) if entry["kind"] == "branch" => entry["branch"]["to"]
                .as_u64()
                .and_then(|to| usize::try_from(to).ok())
                .filter(|to| *to < at),
            Some(_) => at.checked_sub(1),
            None => None,
        };
    }
    path.reverse();
    path
}

fn body(raw: &[u8]) -> Result<Value, Response> {
    serde_json::from_slice(raw).map_err(|error| Response::error(400, "bad_json", error.to_string()))
}

fn seq(value: &Value, key: &str) -> Result<Seq, Response> {
    value[key]
        .as_u64()
        .ok_or_else(|| Response::error(400, "bad_json", format!("{key} must be a number")))
}

impl App {
    pub fn new(root: PathBuf, games: PathBuf, playable: Box<dyn Playable>) -> Result<Self, String> {
        let characters = characters(&root, playable.id())?;
        std::fs::create_dir_all(&games).map_err(|error| format!("{}: {error}", games.display()))?;
        Ok(Self {
            root,
            games,
            playable,
            characters,
            game: None,
        })
    }

    pub fn handle(&mut self, method: &str, path: &str, raw: &[u8]) -> Response {
        let result = match (method, path) {
            ("GET", "/") => Ok(Response::file(
                &self.root.join("apps/grimoire/web/index.html"),
            )),
            ("GET", _) if path.starts_with("/web/") => Ok(self.web(path)),
            ("GET", _) if path.starts_with("/icons/") => Ok(self.icon(path)),
            ("GET", "/api/state") => Ok(self.state()),
            ("GET", "/api/strings") => Ok(self.strings()),
            ("GET", "/api/games") => {
                Ok(Response::json(200, &Value::Array(store::list(&self.games))))
            }
            ("POST", "/api/new") => body(raw).and_then(|b| self.new_game(&b)),
            ("POST", "/api/answer") => body(raw).and_then(|b| self.answer(&b)),
            ("POST", "/api/branch") => body(raw).and_then(|b| self.branch(&b)),
            ("POST", "/api/override") => body(raw).and_then(|b| self.manual_override(b)),
            ("POST", "/api/notes") => body(raw).and_then(|b| self.notes(b)),
            ("POST", "/api/names") => body(raw).and_then(|b| self.names(b)),
            ("POST", "/api/resume") => body(raw).and_then(|b| self.resume(&b)),
            _ => Ok(Response::not_found()),
        };
        result.unwrap_or_else(|response| response)
    }

    /// The current game's file, if a game is open.
    pub fn file(&self) -> Option<&Path> {
        self.game.as_ref().map(|game| game.file.as_path())
    }

    fn web(&self, path: &str) -> Response {
        let name = path.trim_start_matches("/web/");
        let plain = !name.starts_with('.')
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.');
        if plain && !name.is_empty() {
            Response::file(&self.root.join("apps/grimoire/web").join(name))
        } else {
            Response::not_found()
        }
    }

    fn icon(&self, path: &str) -> Response {
        match path.trim_start_matches("/icons/").strip_suffix(".webp") {
            Some(id) if !id.is_empty() && id.chars().all(|c| c.is_ascii_lowercase()) => {
                Response::file(&self.root.join("assets/icons").join(format!("{id}.webp")))
            }
            _ => Response::not_found(),
        }
    }

    fn strings(&self) -> Response {
        let file = self.root.join("apps/grimoire/strings.yaml");
        match std::fs::read_to_string(&file)
            .map_err(|error| error.to_string())
            .and_then(|text| serde_saphyr::from_str::<Value>(&text).map_err(|e| e.to_string()))
        {
            Ok(strings) => Response::json(200, &strings),
            Err(error) => Response::error(500, "strings", error),
        }
    }

    /// Everything the page draws: the page keeps no state of its own.
    pub fn state(&self) -> Response {
        let features = json!({ "resume": RESUME_AVAILABLE, "override": OVERRIDE_AVAILABLE });
        let Some(game) = &self.game else {
            return Response::json(
                200,
                &json!({
                    "game": null, "characters": self.characters, "features": features,
                }),
            );
        };
        let log = game.session.log();
        Response::json(
            200,
            &json!({
                "game": game.file.file_name().and_then(|n| n.to_str()),
                "ruleset": self.playable.id(),
                "players": game.config.players,
                "report": game.report,
                "stateVersion": game.session.state_version(),
                "view": game.session.view(),
                "pending": game.session.pending(),
                "active": active(&log),
                "log": log,
                "notes": game.notes,
                "names": game.names,
                "saveError": game.save_error,
                "characters": self.characters,
                "features": features,
            }),
        )
    }

    fn game(&mut self) -> Result<&mut Game, Response> {
        self.game
            .as_mut()
            .ok_or_else(|| Response::error(409, "no_game", ""))
    }

    /// Record what an act did; save the game if the engine accepted it.
    fn acted(&mut self, report: Report) -> Result<Response, Response> {
        let game = self.game()?;
        let accepted = report.accepted;
        game.report = report;
        if accepted {
            game.save();
        }
        Ok(self.state())
    }

    /// `{ players: N, ...setup }`: players `p1`..`pN` in seats 1..N, named
    /// "1".."N"; the rest of the body is the ruleset's own setup.
    fn new_game(&mut self, body: &Value) -> Result<Response, Response> {
        let mut setup = body.clone();
        let count = setup
            .as_object_mut()
            .and_then(|setup| setup.remove("players"))
            .and_then(|n| n.as_u64())
            .ok_or_else(|| Response::error(400, "bad_json", "players must be a number"))?;
        let players = (1..=count.min(100))
            .map(|n| Player {
                id: PlayerId(format!("p{n}")),
                seat: n as u32,
                name: n.to_string(),
            })
            .collect();
        let config = GameConfig {
            ruleset: self.playable.id().to_string(),
            ruleset_version: self.playable.version().to_string(),
            players,
        };
        let mut session = self
            .playable
            .create(config.clone(), setup.clone())
            .map_err(|diagnostics| Response::json(400, &json!({ "diagnostics": diagnostics })))?;
        let report = session.advance(None);
        let mut game = Game {
            file: store::new_file(&self.games),
            config,
            setup,
            session,
            report,
            notes: json!([]),
            names: Map::new(),
            save_error: None,
        };
        game.save();
        self.game = Some(game);
        Ok(self.state())
    }

    fn answer(&mut self, body: &Value) -> Result<Response, Response> {
        let input = Input {
            decision: DecisionId(seq(body, "decision")?),
            state_version: seq(body, "stateVersion")?,
            answer: body["answer"].clone(),
        };
        let report = self.game()?.session.advance(Some(input));
        self.acted(report)
    }

    fn branch(&mut self, body: &Value) -> Result<Response, Response> {
        let branch = Branch {
            state_version: seq(body, "stateVersion")?,
            to: seq(body, "to")?,
        };
        let report = self.game()?.session.branch(branch);
        self.acted(report)
    }

    fn manual_override(&mut self, body: Value) -> Result<Response, Response> {
        let manual: ManualOverride<Value> = serde_json::from_value(body)
            .map_err(|error| Response::error(400, "bad_json", error.to_string()))?;
        if manual.reason.trim().is_empty() {
            return Err(Response::error(400, "reason_required", ""));
        }
        let report = self.game()?.session.manual_override(manual);
        self.acted(report)
    }

    /// The owner's notes: never sent to the engine, only saved with the game.
    fn notes(&mut self, body: Value) -> Result<Response, Response> {
        let notes = body["notes"].clone();
        if !notes.is_array() {
            return Err(Response::error(400, "bad_json", "notes must be a list"));
        }
        let game = self.game()?;
        game.notes = notes;
        game.save();
        Ok(self.state())
    }

    /// Display names by player id; an empty name goes back to the seat number.
    fn names(&mut self, body: Value) -> Result<Response, Response> {
        let Value::Object(names) = body else {
            return Err(Response::error(400, "bad_json", "names must be an object"));
        };
        let game = self.game()?;
        for (player, name) in names {
            if !game.config.players.iter().any(|p| p.id.0 == player) {
                return Err(Response::error(
                    400,
                    "bad_json",
                    format!("no player {player}"),
                ));
            }
            match name.as_str().map(str::trim) {
                Some("") | None => game.names.remove(&player),
                Some(name) => game.names.insert(player, Value::String(name.to_string())),
            };
        }
        game.save();
        Ok(self.state())
    }

    fn resume(&mut self, body: &Value) -> Result<Response, Response> {
        let name = body["file"].as_str().unwrap_or_default();
        if !store::is_game_name(name) {
            return Err(Response::error(
                400,
                "bad_json",
                "file must be a saved game's name",
            ));
        }
        let file = self.games.join(name);
        let saved =
            store::load(&file).map_err(|error| Response::error(400, "file_refused", error))?;
        let config: GameConfig = serde_json::from_value(saved["config"].clone())
            .map_err(|error| Response::error(400, "file_refused", error.to_string()))?;
        let mut session = self
            .restore(config.clone(), saved["setup"].clone(), saved["log"].clone())
            .map_err(|diagnostics| {
                Response::json(
                    400,
                    &json!({ "error": "file_refused", "diagnostics": diagnostics }),
                )
            })?;
        // The game rests where it was saved; this resolves nothing new, and
        // gives the status and outcome to show.
        let report = session.advance(None);
        self.game = Some(Game {
            file,
            config,
            setup: saved["setup"].clone(),
            session,
            report,
            notes: if saved["notes"].is_array() {
                saved["notes"].clone()
            } else {
                json!([])
            },
            names: saved["names"].as_object().cloned().unwrap_or_default(),
            save_error: None,
        });
        Ok(self.state())
    }

    /// shortcut: until `Playable::restore` (plan E1) is on main, a saved game
    /// cannot be resumed; wire `self.playable.restore(config, setup, log)` then.
    fn restore(
        &self,
        _config: GameConfig,
        _setup: Value,
        _log: Value,
    ) -> Result<Box<dyn Session>, Vec<clocktower_domain::Diagnostic>> {
        Err(vec![clocktower_domain::Diagnostic::new(
            clocktower_domain::DiagnosticCode::InvalidSetup,
            "resuming is not available yet: the engine cannot rebuild a game from its log (plan E1). / 尚不能继续已保存的游戏：引擎还不能从日志重建游戏（计划 E1）。",
        )])
    }
}
