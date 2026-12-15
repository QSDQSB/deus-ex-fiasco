//! A mapper that asks a language model (stage P2.5 of `specs/phase2/roadmap.md`;
//! D-arch-model-mapper). It is optional, lives outside the core, and has no
//! more authority than any other mapper: what it returns is checked like any
//! untrusted answer, and a Storyteller confirms a rendering before anything is
//! evaluated.
//!
//! It calls the Claude Messages API over raw HTTP, since Rust has no official
//! SDK, through `curl` as `cargo pin` does, so the machine's own proxy and
//! certificate settings apply. The credentials go to curl on standard input,
//! never on its command line.

use clocktower_mapper::{MapError, MapOutcome, MapRequest, Mapper};
use serde_json::{Value, json};
use std::io::Write as _;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

pub const DEFAULT_MODEL: &str = "claude-opus-5-5";
/// Claude Opus 5.5 defaults to `medium`; reading a sentence exactly is worth more.
pub const DEFAULT_EFFORT: &str = "high";
const URL: &str = "https://api.anthropic.com/v1/messages";
const VERSION: &str = "2026-10-21";
const FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";

const TASK: &str = "\
You map one sentence about a game of Blood on the Clocktower to a proposition of the language specified below, or decline it. You never decide whether the sentence is true: you are given no fact of the game, only what may be named.

The user message is a JSON map request: `language` (en or zh), `text` (the sentence), `vocabulary` (the players with their ids and seats, and the script), `names` (display names of the script's characters), `facts` and `groups` the Storyteller declared (a name and what it means, never a value), `determinations` (registrations that may be named) and `now` (the public day or night, for words such as \"yesterday\").

Answer with exactly one JSON object and nothing else, in one of these four shapes:
- {\"outcome\": \"mapped\", \"proposition\": <tree>} when the sentence has one meaning the language can say.
- {\"outcome\": \"ambiguous\", \"readings\": [<tree>, <tree>, ...]} when it has two or more materially different readings: give every one, never pick.
- {\"outcome\": \"unsupported\", \"reason\": \"...\", \"lacks\": [\"...\"]} when the language cannot say it, or it is not a statement about the state of the game. `lacks` names the reserved operators or missing primitives it would need, or is empty.
- {\"outcome\": \"unresolvedReference\", \"references\": [\"...\"]} when a phrase cannot be bound to a player, character, group, fact or determination of the request: name each such phrase as it appears in the sentence.

A tree is JSON exactly as the specification defines it. Use only operators, players, characters, facts, groups and determinations the request and the specification provide; never invent one. Read words under the conventions of the examples document. When unsure between mapping and declining, decline.";

/// The whole system prompt: the task, the language's specification, the
/// conventions, and the development items as worked examples.
#[must_use]
pub fn system_prompt(specification: &str, conventions: &str, examples: &str) -> String {
    format!(
        "{TASK}\n\n<specification>\n{specification}\n</specification>\n\n<conventions>\n{conventions}\n</conventions>\n\n<examples>\nFirst the vocabularies, one JSON object per line; then one worked example per line: the vocabulary it uses by name, `now`, the statements that mean the same, and the answer expected for each of them.\n\n{examples}</examples>"
    )
}

#[derive(Clone, Debug)]
pub struct ModelMapper {
    pub prompt: String,
    pub model: String,
    pub effort: String,
}

impl ModelMapper {
    /// The Messages API request for one sentence. The prompt is the same for
    /// every sentence, so it is one cached system block; the request is the
    /// only user message.
    ///
    /// # Errors
    /// [`MapError::Failed`] if the request cannot be serialised.
    pub fn body(&self, request: &MapRequest) -> Result<Value, MapError> {
        let request = serde_json::to_string(request).map_err(|error| MapError::Failed {
            reason: format!("the request could not be serialised: {error}"),
        })?;
        Ok(json!({
            "model": self.model,
            "max_tokens": 16000,
            "thinking": {"type": "adaptive"},
            "output_config": {"effort": self.effort},
            "fallbacks": "default",
            "system": [{"type": "text", "text": self.prompt, "cache_control": {"type": "ephemeral"}}],
            "messages": [{"role": "user", "content": request}],
        }))
    }
}

/// Read a Messages API response as a mapper's outcome.
///
/// # Errors
/// [`MapError::Failed`] for an API error, which is no answer at all;
/// [`MapError::Malformed`] for an answer that is refused, cut off, or not one
/// of the four outcomes.
pub fn read_reply(reply: &Value) -> Result<MapOutcome, MapError> {
    if reply["type"] == "error" {
        return Err(MapError::Failed {
            reason: format!(
                "{}: {}",
                reply["error"]["type"].as_str().unwrap_or("error"),
                reply["error"]["message"].as_str().unwrap_or_default()
            ),
        });
    }
    let text: String = reply["content"]
        .as_array()
        .map(|blocks| {
            blocks
                .iter()
                .filter(|block| block["type"] == "text")
                .filter_map(|block| block["text"].as_str())
                .collect()
        })
        .unwrap_or_default();
    match reply["stop_reason"].as_str() {
        Some("end_turn" | "stop_sequence") => {}
        other => {
            return Err(MapError::Malformed {
                reason: format!("stop reason {}", other.unwrap_or("missing")),
                output: text,
            });
        }
    }
    let trimmed = text.trim();
    let unfenced = trimmed
        .strip_prefix("```json")
        .or_else(|| trimmed.strip_prefix("```"))
        .and_then(|rest| rest.strip_suffix("```"))
        .unwrap_or(trimmed);
    serde_json::from_str(unfenced.trim()).map_err(|error| MapError::Malformed {
        reason: format!("not one of the four outcomes: {error}"),
        output: text.clone(),
    })
}

/// A curl config line, quoted.
fn header(line: &str) -> String {
    format!(
        "header = \"{}\"\n",
        line.replace('\\', "\\\\").replace('"', "\\\"")
    )
}

fn credential() -> Result<String, MapError> {
    if let Some(key) = std::env::var("ANTHROPIC_API_KEY")
        .ok()
        .filter(|key| !key.is_empty())
    {
        return Ok(format!("x-api-key: {key}"));
    }
    if let Some(token) = std::env::var("ANTHROPIC_AUTH_TOKEN")
        .ok()
        .filter(|token| !token.is_empty())
    {
        return Ok(format!("authorization: Bearer {token}"));
    }
    Err(MapError::Failed {
        reason: String::from(
            "no credentials: set ANTHROPIC_API_KEY (or ANTHROPIC_AUTH_TOKEN) / 未设置凭据：请设置 ANTHROPIC_API_KEY（或 ANTHROPIC_AUTH_TOKEN）",
        ),
    })
}

fn post(body: &Value) -> Result<Value, MapError> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let failed = |reason: String| MapError::Failed { reason };
    let config = [
        header("content-type: application/json"),
        header(&format!("anthropic-version: {VERSION}")),
        header(&format!("anthropic-beta: {FALLBACK_BETA}")),
        header(&credential()?),
    ]
    .concat();
    // The body holds no secret; it goes through a file so stdin can carry the credentials.
    let path = std::env::temp_dir().join(format!(
        "clocktower-map-{}-{}.json",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&path, body.to_string())
        .map_err(|error| failed(format!("{}: {error}", path.display())))?;
    let result = (|| {
        let mut child = Command::new("curl")
            .args([
                "--silent",
                "--show-error",
                "--max-time",
                "600",
                "--retry",
                "3",
            ])
            .args(["--config", "-", "--data-binary"])
            .arg(format!("@{}", path.display()))
            .arg(URL)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| failed(format!("could not run curl: {error}")))?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(config.as_bytes())
                .map_err(|error| failed(format!("curl: {error}")))?;
        }
        let output = child
            .wait_with_output()
            .map_err(|error| failed(format!("curl: {error}")))?;
        if !output.status.success() {
            return Err(failed(format!(
                "curl: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }
        serde_json::from_slice(&output.stdout).map_err(|error| {
            failed(format!(
                "the reply is not JSON ({error}): {}",
                String::from_utf8_lossy(&output.stdout)
            ))
        })
    })();
    let _ = std::fs::remove_file(&path);
    result
}

impl Mapper for ModelMapper {
    fn map(&self, request: &MapRequest) -> Result<MapOutcome, MapError> {
        read_reply(&post(&self.body(request)?)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clocktower_propositions::{Language, PublicVocabulary, Script};

    fn request() -> MapRequest {
        MapRequest {
            language: Language::En,
            text: String::from("Player 1 is alive."),
            vocabulary: PublicVocabulary {
                players: Vec::new(),
                script: Script {
                    id: String::from("s"),
                    characters: std::collections::BTreeMap::new(),
                },
            },
            names: std::collections::BTreeMap::new(),
            facts: Vec::new(),
            groups: Vec::new(),
            determinations: Vec::new(),
            now: None,
        }
    }

    fn reply(stop: &str, text: &str) -> Value {
        json!({"type": "message", "stop_reason": stop, "content": [
            {"type": "thinking", "thinking": ""},
            {"type": "text", "text": text},
        ]})
    }

    #[test]
    fn the_request_is_the_cached_prompt_and_the_map_request_alone() {
        let mapper = ModelMapper {
            prompt: String::from("PROMPT"),
            model: String::from(DEFAULT_MODEL),
            effort: String::from(DEFAULT_EFFORT),
        };
        let body = mapper.body(&request());
        let Ok(body) = body else {
            panic!("{body:?}");
        };
        assert_eq!(body["system"][0]["text"], "PROMPT");
        assert_eq!(body["system"][0]["cache_control"]["type"], "ephemeral");
        assert_eq!(body["messages"].as_array().map(Vec::len), Some(1));
        let sent: Result<MapRequest, _> =
            serde_json::from_str(body["messages"][0]["content"].as_str().unwrap_or_default());
        assert_eq!(sent.ok(), Some(request()));
        assert_eq!(body["output_config"]["effort"], "high");
    }

    #[test]
    fn a_reply_is_read_as_an_outcome_fenced_or_not() {
        let plain = r#"{"outcome": "unresolvedReference", "references": ["the baker"]}"#;
        let fenced = format!("```json\n{plain}\n```");
        for text in [plain, fenced.as_str()] {
            assert_eq!(
                read_reply(&reply("end_turn", text)),
                Ok(MapOutcome::UnresolvedReference {
                    references: vec![String::from("the baker")]
                })
            );
        }
    }

    #[test]
    fn anything_else_is_malformed_or_a_failure() {
        for (stop, text) in [
            ("end_turn", "Player 1 is alive, I think."),
            ("end_turn", r#"{"outcome": "mapped"}"#),
            ("end_turn", r#"{"outcome": "malformed", "output": ""}"#),
            ("refusal", ""),
            ("max_tokens", r#"{"outcome": "mapped", "proposition": "#),
        ] {
            assert!(
                matches!(
                    read_reply(&reply(stop, text)),
                    Err(MapError::Malformed { .. })
                ),
                "{stop}: {text}"
            );
        }
        let error = json!({"type": "error", "error": {"type": "authentication_error", "message": "bad key"}});
        assert!(matches!(read_reply(&error), Err(MapError::Failed { .. })));
    }
}
