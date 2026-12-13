//! The runtime boundary (architecture §8): one JSON-speaking interface over
//! any ruleset, for whatever drives a game from outside the typed kernel, such
//! as the CLI, the conformance harness or a later user interface.
//!
//! Nothing here knows a rule. A [`Session`] only translates between JSON and a
//! ruleset's own types and forwards to the kernel.
#![no_std]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented,
    clippy::unreachable,
    clippy::indexing_slicing,
    clippy::wildcard_enum_match_arm
)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use clocktower_domain::{
    Branch, Diagnostic, DiagnosticCode, GameConfig, Input, ManualOverride, Seq, Status,
};
use clocktower_engine::{Entry, Game, Ruleset, Transition, replay};
use core::marker::PhantomData;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// A ruleset whose vocabulary can cross the JSON boundary.
pub trait JsonRuleset:
    Ruleset<
        Setup: Serialize + DeserializeOwned,
        Event: Serialize + DeserializeOwned,
        Prompt: Serialize + DeserializeOwned,
        Answer: Serialize + DeserializeOwned,
        Change: Serialize + DeserializeOwned,
        Outcome: Serialize,
        View: Serialize,
    > + 'static
{
}

impl<R> JsonRuleset for R where
    R: Ruleset<
            Setup: Serialize + DeserializeOwned,
            Event: Serialize + DeserializeOwned,
            Prompt: Serialize + DeserializeOwned,
            Answer: Serialize + DeserializeOwned,
            Change: Serialize + DeserializeOwned,
            Outcome: Serialize,
            View: Serialize,
        > + 'static
{
}

/// A ruleset that games can be started in.
pub trait Playable {
    fn id(&self) -> &'static str;
    fn version(&self) -> &'static str;
    /// Start a game. Nothing is resolved until the first [`Session::advance`].
    fn create(&self, config: GameConfig, setup: Value)
    -> Result<Box<dyn Session>, Vec<Diagnostic>>;
    /// Resume a game from its history: `log` is exactly what
    /// [`Session::log`] returned. A history that does not rebuild, or that the
    /// game's own inputs would not reproduce, is refused with the reason.
    fn restore(
        &self,
        config: GameConfig,
        setup: Value,
        log: Value,
    ) -> Result<Box<dyn Session>, Vec<Diagnostic>>;
}

/// What one transition did, in JSON.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    /// False when nothing was applied and the game is as it was.
    pub accepted: bool,
    pub status: Status,
    pub state_version: Seq,
    /// Events committed by this transition, in order.
    pub events: Vec<Value>,
    /// Every decision now pending.
    pub pending: Vec<Value>,
    pub outcome: Option<Value>,
    pub diagnostics: Vec<Diagnostic>,
}

/// A game in progress.
pub trait Session {
    /// Apply `input` if given, then resolve until a human is needed, the game
    /// ends or the engine cannot continue.
    fn advance(&mut self, input: Option<Input<Value>>) -> Report;
    /// Go back to an earlier point where the game rested and resolve from
    /// there (D40). The entries after it stay in the history, left.
    fn branch(&mut self, branch: Branch) -> Report;
    /// Change the actual state as the Storyteller says (D38), withdraw what
    /// was pending, and resolve from the changed state.
    fn manual_override(&mut self, manual: ManualOverride<Value>) -> Report;
    fn state_version(&self) -> Seq;
    fn pending(&self) -> Vec<Value>;
    /// The whole history, as a JSON array.
    fn log(&self) -> Value;
    /// The Storyteller's ground-truth snapshot.
    fn view(&self) -> Value;
    /// Check the properties every game must have, and return those that do
    /// not hold: the history survives a round trip through JSON, state and
    /// pending decisions equal those rebuilt from the history alone, and
    /// re-executing the accepted inputs, branches and overrides reproduces the same history.
    fn audit(&self) -> Vec<String>;
}

/// The [`Playable`] for ruleset `R`.
pub fn playable<R: JsonRuleset>() -> Box<dyn Playable> {
    Box::new(Typed::<R>(PhantomData))
}

struct Typed<R>(PhantomData<R>);

struct TypedSession<R: Ruleset> {
    game: Game<R>,
}

fn json<T: Serialize>(value: &T) -> Value {
    serde_json::to_value(value)
        .unwrap_or_else(|error| Value::String(format!("unserialisable: {error}")))
}

impl<R: JsonRuleset> Playable for Typed<R> {
    fn id(&self) -> &'static str {
        R::ID
    }

    fn version(&self) -> &'static str {
        R::VERSION
    }

    fn create(
        &self,
        config: GameConfig,
        setup: Value,
    ) -> Result<Box<dyn Session>, Vec<Diagnostic>> {
        let setup: R::Setup = serde_json::from_value(setup).map_err(|error| {
            vec![Diagnostic::new(
                DiagnosticCode::InvalidSetup,
                format!("setup is not of the form this ruleset takes: {error}"),
            )]
        })?;
        let game = Game::<R>::create(config, setup)?;
        Ok(Box::new(TypedSession { game }))
    }

    fn restore(
        &self,
        config: GameConfig,
        setup: Value,
        log: Value,
    ) -> Result<Box<dyn Session>, Vec<Diagnostic>> {
        let invalid =
            |message: String| vec![Diagnostic::new(DiagnosticCode::InvalidSetup, message)];
        let setup: R::Setup = serde_json::from_value(setup).map_err(|error| {
            invalid(format!(
                "setup is not of the form this ruleset takes: {error}"
            ))
        })?;
        let log: Vec<Entry<R>> = serde_json::from_value(log).map_err(|error| {
            invalid(format!(
                "the history is not of the form this ruleset writes: {error}"
            ))
        })?;
        let session = TypedSession {
            game: Game::<R>::rebuild(config, setup, log)?,
        };
        // Rebuilding folds the events as written; the audit also replays the
        // inputs, so a history edited by hand is refused rather than trusted.
        let found = session.audit();
        if !found.is_empty() {
            return Err(found.into_iter().flat_map(invalid).collect());
        }
        Ok(Box::new(session))
    }
}

impl<R: JsonRuleset> TypedSession<R> {
    /// Input the ruleset has no form for: describe the resting game without
    /// applying anything.
    fn refused(&self, message: String) -> Report {
        let resting = self.game.advance(None);
        Report {
            accepted: false,
            status: resting.status,
            state_version: self.game.state_version(),
            events: Vec::new(),
            pending: self.pending(),
            outcome: resting.outcome.as_ref().map(json),
            diagnostics: vec![Diagnostic::new(DiagnosticCode::InvalidInput, message)],
        }
    }

    fn report(&self, transition: &Transition<R>) -> Report {
        Report {
            accepted: transition.accepted,
            status: transition.status,
            state_version: transition.game.state_version(),
            events: transition.events.iter().map(json).collect(),
            pending: transition.game.pending().iter().map(json).collect(),
            outcome: transition.outcome.as_ref().map(json),
            diagnostics: transition.diagnostics.clone(),
        }
    }
}

impl<R: JsonRuleset> Session for TypedSession<R> {
    fn advance(&mut self, input: Option<Input<Value>>) -> Report {
        let input = match input {
            None => None,
            Some(input) => match serde_json::from_value::<R::Answer>(input.answer) {
                Ok(answer) => Some(Input {
                    decision: input.decision,
                    state_version: input.state_version,
                    answer,
                }),
                Err(error) => {
                    return self.refused(format!(
                        "the answer is not of a form this ruleset takes: {error}"
                    ));
                }
            },
        };
        let transition = self.game.advance(input);
        let report = self.report(&transition);
        if transition.accepted {
            self.game = transition.game;
        }
        report
    }

    fn branch(&mut self, branch: Branch) -> Report {
        let transition = self.game.branch(branch);
        let report = self.report(&transition);
        if transition.accepted {
            self.game = transition.game;
        }
        report
    }

    fn manual_override(&mut self, manual: ManualOverride<Value>) -> Report {
        let change = match serde_json::from_value::<R::Change>(manual.change) {
            Ok(change) => change,
            Err(error) => {
                return self.refused(format!(
                    "the change is not of a form this ruleset takes: {error}"
                ));
            }
        };
        let transition = self.game.manual_override(ManualOverride {
            state_version: manual.state_version,
            reason: manual.reason,
            replaces: manual.replaces,
            change,
        });
        let report = self.report(&transition);
        if transition.accepted {
            self.game = transition.game;
        }
        report
    }

    fn state_version(&self) -> Seq {
        self.game.state_version()
    }

    fn pending(&self) -> Vec<Value> {
        self.game.pending().iter().map(json).collect()
    }

    fn log(&self) -> Value {
        json(&self.game.log())
    }

    fn view(&self) -> Value {
        json(&self.game.view())
    }

    fn audit(&self) -> Vec<String> {
        let game = &self.game;
        let mut found = Vec::new();

        let restored: Vec<Entry<R>> = match serde_json::from_value(self.log()) {
            Ok(log) => log,
            Err(error) => {
                found.push(format!(
                    "the history cannot be read back from JSON: {error}"
                ));
                return found;
            }
        };
        if restored != game.log() {
            found.push(String::from(
                "the history changes when stored as JSON and read back",
            ));
        }

        match Game::<R>::rebuild(game.config().clone(), game.setup().clone(), restored) {
            Ok(rebuilt) => {
                if rebuilt.state() != game.state() {
                    found.push(String::from(
                        "state differs from the state rebuilt from the event log",
                    ));
                }
                if rebuilt.pending() != game.pending() {
                    found.push(String::from(
                        "pending decisions differ from those rebuilt from the log",
                    ));
                }
            }
            Err(_) => found.push(String::from("the game cannot be rebuilt from its log")),
        }

        let replayed = replay::<R>(game.config().clone(), game.setup().clone(), game.acts());
        if !replayed.is_ok_and(|transition| transition.game.log() == game.log()) {
            found.push(String::from(
                "replaying the accepted inputs, branches and overrides did not reproduce the history",
            ));
        }
        found
    }
}
