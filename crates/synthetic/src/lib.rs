//! A made-up counting game, not Blood on the Clocktower. It exists so the
//! kernel and the conformance harness can be tested without asserting anything
//! about the official rules, and to show the smallest complete [`Ruleset`].
//!
//! Its rules are in `registry/rules/synthetic.yaml`. SYN-GAP is registered
//! there but deliberately not implemented, to exercise the unsupported path.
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

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use clocktower_domain::{
    Decision, DecisionDraft, DecisionKind, EventDraft, EventEntry, GameConfig, Owner, RuleId,
    Visibility,
};
use clocktower_engine::{Ruleset, Step};
use serde::{Deserialize, Serialize};

pub struct Synthetic;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setup {
    pub start: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub counter: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum Event {
    Decremented { by: u32, to: u32 },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum Prompt {
    /// The Storyteller picks one of `options` to subtract.
    ChooseDecrement { options: Vec<u32> },
    /// A human says whether the signal was given.
    JudgeSignal,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum Answer {
    Decrement { by: u32 },
    Signal { given: bool },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    pub finished: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    pub counter: u32,
}

fn decremented(state: &State, by: u32, rule: &str) -> Result<Vec<EventDraft<Event>>, String> {
    let to = state
        .counter
        .checked_sub(by)
        .ok_or_else(|| String::from("the counter cannot go below zero"))?;
    Ok(vec![EventDraft::new(Event::Decremented { by, to }, rule)])
}

fn ask(kind: DecisionKind, rule: &str, prompt: Prompt) -> Step<Event, Prompt, Outcome> {
    Step::Suspend(vec![DecisionDraft {
        kind,
        owner: Owner::Storyteller,
        rule: RuleId::new(rule),
        visibility: Visibility::Storyteller,
        prompt,
    }])
}

impl Ruleset for Synthetic {
    const ID: &'static str = "synthetic";
    const VERSION: &'static str = "0";

    type Setup = Setup;
    type State = State;
    type Event = Event;
    type Prompt = Prompt;
    type Answer = Answer;
    type Outcome = Outcome;
    type View = View;

    fn init(_config: &GameConfig, setup: &Setup) -> Result<State, Vec<String>> {
        if setup.start > 100 {
            return Err(vec![String::from(
                "start must be a whole number from 0 to 100",
            )]);
        }
        Ok(State {
            counter: setup.start,
        })
    }

    fn apply(state: &mut State, event: &EventEntry<Event>) {
        match event.event {
            Event::Decremented { to, .. } => state.counter = to,
        }
    }

    fn step(state: &State) -> Step<Event, Prompt, Outcome> {
        let counter = state.counter;
        if counter == 0 {
            return Step::Terminal(Outcome { finished: true });
        }
        if counter == 13 {
            return Step::Unsupported {
                rule: Some(RuleId::new("SYN-GAP")),
                message: String::from("SYN-GAP is not implemented"),
            };
        }
        if counter.is_multiple_of(5) {
            return ask(
                DecisionKind::HumanAdjudication,
                "SYN-ADJUDICATE",
                Prompt::JudgeSignal,
            );
        }
        if counter.is_multiple_of(3) {
            return ask(
                DecisionKind::StorytellerDecision,
                "SYN-CHOICE",
                Prompt::ChooseDecrement {
                    options: vec![1, 2],
                },
            );
        }
        match decremented(state, 1, "SYN-AUTO") {
            Ok(events) => Step::Commit(events),
            Err(message) => Step::Unsupported {
                rule: None,
                message,
            },
        }
    }

    fn answer(
        state: &State,
        decision: &Decision<Prompt>,
        answer: &Answer,
    ) -> Result<Vec<EventDraft<Event>>, String> {
        let rule = decision.rule.as_str();
        match (&decision.prompt, answer) {
            (Prompt::ChooseDecrement { options }, Answer::Decrement { by }) => {
                if options.contains(by) {
                    decremented(state, *by, rule)
                } else {
                    Err(String::from("by must be one of the offered options"))
                }
            }
            (Prompt::JudgeSignal, Answer::Signal { given }) => {
                decremented(state, if *given { 5 } else { 1 }, rule)
            }
            (Prompt::ChooseDecrement { .. }, Answer::Signal { .. })
            | (Prompt::JudgeSignal, Answer::Decrement { .. }) => Err(String::from(
                "that kind of answer does not fit this decision",
            )),
        }
    }

    fn view(state: &State) -> View {
        View {
            counter: state.counter,
        }
    }
}
