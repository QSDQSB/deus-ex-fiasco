//! A deterministic random player for Trouble Brewing: it generates a seeded
//! setup and answers every decision the engine asks with a near-random legal
//! answer (`policy`), through the runtime's JSON boundary, as the grimoire
//! does. It holds no game logic: the engine is the authority, and a refused
//! answer is normal. No LLM, no clock, no system randomness: the same seed
//! gives the same game.

pub mod policy;

use clocktower_domain::{Decision, DiagnosticCode, GameConfig, Input, Player, PlayerId, Status};
use clocktower_rulesets::tb::Prompt;
use clocktower_rulesets::tb::vocabulary::{Alignment, PhaseView, View};
use clocktower_runtime::{Playable, Report, Session};
use serde_json::{Value, json};

/// Tries per decision before the simulator gives up on it.
pub const MAX_TRIES: usize = 10;
/// Accepted answers per game before it is cut off.
pub const STEP_CAP: usize = 3000;

/// splitmix64: a few lines, seeded, and the same on every machine.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..n`; `n` must be positive.
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }

    /// True with probability `p`.
    pub fn chance(&mut self, p: f64) -> bool {
        ((self.next_u64() >> 11) as f64 / (1u64 << 53) as f64) < p
    }

    pub fn pick<T: Clone>(&mut self, items: &[T]) -> Option<T> {
        (!items.is_empty()).then(|| items[self.below(items.len())].clone())
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.below(i + 1));
        }
    }
}

/// Townsfolk, Outsiders, Minions, Demons before any [bracket] adjustment, for
/// 5..=15 players: the table of GEN-SETUP-TYPE-COUNTS
/// (specs/ruleset-registry/rules/general/setup.yaml, from
/// script-tool-print-template's playerCountTable).
const TYPE_COUNTS: [[usize; 4]; 11] = [
    [3, 0, 1, 1], // 5
    [3, 1, 1, 1], // 6
    [5, 0, 1, 1], // 7
    [5, 1, 1, 1], // 8
    [5, 2, 1, 1], // 9
    [7, 0, 2, 1], // 10
    [7, 1, 2, 1], // 11
    [7, 2, 2, 1], // 12
    [9, 0, 3, 1], // 13
    [9, 1, 3, 1], // 14
    [9, 2, 3, 1], // 15
];

/// The script's characters by team, read from the pinned script tool data.
pub(crate) fn script(team: &str) -> Vec<String> {
    let roles: Value = serde_json::from_str(include_str!(
        "../../../specs/sources/script-tool/roles.json"
    ))
    .unwrap_or_default();
    roles
        .as_array()
        .into_iter()
        .flatten()
        .filter(|role| role["edition"] == "tb" && role["team"] == team)
        .filter_map(|role| role["id"].as_str().map(String::from))
        .collect()
}

fn draw(rng: &mut Rng, team: &str, count: usize) -> Vec<String> {
    let mut all = script(team);
    rng.shuffle(&mut all);
    all.truncate(count);
    all
}

/// A seeded setup for `players` players `p1`..`pN`: the sheet's counts, the
/// Baron's +2 Outsiders (−2 Townsfolk), and for the Drunk a Townsfolk not in
/// play (D56).
pub fn setup(rng: &mut Rng, players: usize) -> (GameConfig, Value) {
    let players = players.clamp(5, 15);
    let [townsfolk, outsiders, minions, demons] = TYPE_COUNTS[players - 5];
    let minions = draw(rng, "minion", minions);
    let baron = if minions.iter().any(|m| m == "baron") {
        2
    } else {
        0
    };
    // All the Townsfolk, shuffled: those past the count are not in play.
    let mut tokens = draw(rng, "townsfolk", usize::MAX);
    let spares = tokens.split_off(townsfolk - baron);
    tokens.extend(draw(rng, "outsider", outsiders + baron));
    tokens.extend(minions);
    tokens.extend(draw(rng, "demon", demons));
    rng.shuffle(&mut tokens);
    let ids: Vec<String> = (1..=players).map(|n| format!("p{n}")).collect();
    let drunk: Vec<Value> = tokens
        .iter()
        .position(|t| t == "drunk")
        .map(|seat| json!({ "player": ids[seat], "townsfolk": spares[0] }))
        .into_iter()
        .collect();
    let characters: serde_json::Map<String, Value> = ids
        .iter()
        .cloned()
        .zip(tokens.into_iter().map(Value::String))
        .collect();
    let config = GameConfig {
        ruleset: String::from("tb"),
        ruleset_version: String::new(),
        players: ids
            .iter()
            .enumerate()
            .map(|(seat, id)| Player {
                id: PlayerId(id.clone()),
                seat: seat as u32 + 1,
                name: id.clone(),
            })
            .collect(),
    };
    (config, json!({ "characters": characters, "drunk": drunk }))
}

/// How a game ended.
#[derive(Clone, Debug, PartialEq)]
pub enum Ending {
    Won {
        team: Alignment,
    },
    /// The engine stopped (`Unsupported`, blocked, a refused setup) or asked
    /// something the policy cannot answer. `prompt` is the decision being
    /// asked, or the last one answered before the stop.
    EngineStop {
        prompt: Option<String>,
        code: String,
        rule: Option<String>,
        message: String,
    },
    /// Every answer the policy tried for `prompt` was refused.
    Stuck {
        prompt: String,
        message: String,
    },
    Cap,
}

/// An answer the engine refused, with its diagnostic.
#[derive(Clone, Debug, PartialEq)]
pub struct Refusal {
    pub prompt: String,
    pub message: String,
}

pub struct GameResult {
    pub seed: u64,
    pub players: usize,
    pub setup: Value,
    pub ending: Ending,
    /// Where the game stood when it ended.
    pub phase: PhaseView,
    pub refusals: Vec<Refusal>,
    /// What `Session::audit` found: empty for every sound game.
    pub audit: Vec<String>,
    pub log: Value,
}

fn prompt_type(decision: &Value) -> String {
    decision["prompt"]["type"]
        .as_str()
        .unwrap_or("?")
        .to_string()
}

fn stop(prompt: Option<String>, report: &Report) -> Ending {
    let diagnostic = report
        .diagnostics
        .iter()
        .find(|d| d.code == DiagnosticCode::Unsupported)
        .or(report.diagnostics.first());
    Ending::EngineStop {
        prompt,
        code: diagnostic.map_or_else(
            || format!("{:?}", report.status),
            |d| format!("{:?}", d.code),
        ),
        rule: diagnostic
            .and_then(|d| d.rule.as_ref())
            .map(|r| r.to_string()),
        message: diagnostic.map(|d| d.message.clone()).unwrap_or_default(),
    }
}

/// Play one game of `playable` (Trouble Brewing) from `seed`; `players` fixes
/// the count, otherwise it is drawn from 5..=15.
pub fn play(playable: &dyn Playable, seed: u64, players: Option<usize>) -> GameResult {
    let mut rng = Rng::new(seed);
    let players = players.unwrap_or_else(|| 5 + rng.below(11)).clamp(5, 15);
    let (mut config, setup) = setup(&mut rng, players);
    config.ruleset = playable.id().to_string();
    config.ruleset_version = playable.version().to_string();
    let mut result = GameResult {
        seed,
        players,
        setup: setup.clone(),
        ending: Ending::Cap,
        phase: PhaseView::Setup,
        refusals: Vec::new(),
        audit: Vec::new(),
        log: Value::Null,
    };
    let mut session = match playable.create(config, setup) {
        Ok(session) => session,
        Err(diagnostics) => {
            result.ending = Ending::EngineStop {
                prompt: Some(String::from("setup")),
                code: String::from("InvalidSetup"),
                rule: None,
                message: format!("{diagnostics:?}"),
            };
            return result;
        }
    };
    result.ending = run(session.as_mut(), &mut rng, &mut result.refusals);
    result.phase =
        serde_json::from_value::<View>(session.view()).map_or(PhaseView::Setup, |view| view.phase);
    result.audit = session.audit();
    result.log = session.log();
    result
}

fn run(session: &mut dyn Session, rng: &mut Rng, refusals: &mut Vec<Refusal>) -> Ending {
    let mut memory = policy::Memory::default();
    let mut report = session.advance(None);
    let mut last: Option<String> = None;
    for _ in 0..STEP_CAP {
        match report.status {
            Status::Terminal => {
                let team = report
                    .outcome
                    .as_ref()
                    .and_then(|o| serde_json::from_value(o["Won"]["team"].clone()).ok());
                return match team {
                    Some(team) => Ending::Won { team },
                    None => stop(last, &report),
                };
            }
            Status::Blocked => return stop(last, &report),
            Status::Suspended => {}
        }
        let Some(raw) = report.pending.first().cloned() else {
            return stop(last, &report);
        };
        let prompt = prompt_type(&raw);
        let view = match serde_json::from_value::<View>(session.view()) {
            Ok(view) => view,
            Err(error) => return no_answer(prompt, format!("unreadable view: {error}")),
        };
        let decision = match serde_json::from_value::<Decision<Prompt>>(raw) {
            Ok(decision) => decision,
            Err(error) => return no_answer(prompt, format!("unreadable decision: {error}")),
        };
        let mut accepted = None;
        for _ in 0..MAX_TRIES {
            let Some(answer) = policy::answer(rng, &mut memory, &view, &decision) else {
                return no_answer(prompt, String::from("the policy has no answer"));
            };
            let next = session.advance(Some(Input {
                decision: decision.id,
                state_version: session.state_version(),
                answer: serde_json::to_value(&answer).unwrap_or(Value::Null),
            }));
            if next.accepted {
                memory.note(&decision.prompt, &answer);
                accepted = Some(next);
                break;
            }
            refusals.push(Refusal {
                prompt: prompt.clone(),
                message: next
                    .diagnostics
                    .iter()
                    .map(|d| d.message.as_str())
                    .collect::<Vec<_>>()
                    .join("; "),
            });
        }
        match accepted {
            Some(next) => report = next,
            None => {
                let message = refusals
                    .last()
                    .map(|r| r.message.clone())
                    .unwrap_or_default();
                return Ending::Stuck { prompt, message };
            }
        }
        last = Some(prompt);
    }
    Ending::Cap
}

fn no_answer(prompt: String, message: String) -> Ending {
    Ending::EngineStop {
        prompt: Some(prompt),
        code: String::from("NoPolicy"),
        rule: None,
        message,
    }
}

/// Every entry of a log, one line each: events with their rules, decisions
/// with their rule, and inputs.
pub fn readable_log(log: &Value) -> String {
    let mut out = String::new();
    for entry in log.as_array().into_iter().flatten() {
        let seq = &entry["seq"];
        let line = match entry["kind"].as_str() {
            Some("event") => {
                let rules: Vec<&str> = entry["rules"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .collect();
                format!("{seq:>5}   {}  [{}]", entry["event"], rules.join(", "))
            }
            Some("decision") => format!(
                "{seq:>5} ? {} {} [{}]",
                entry["decision"]["kind"].as_str().unwrap_or("?"),
                entry["decision"]["prompt"],
                entry["decision"]["rule"].as_str().unwrap_or("?"),
            ),
            Some("input") => format!(
                "{seq:>5} > to {}: {}",
                entry["input"]["decision"], entry["input"]["answer"]
            ),
            _ => format!("{seq:>5}   {entry}"),
        };
        out.push_str(&line);
        out.push('\n');
    }
    out
}
