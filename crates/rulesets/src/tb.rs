//! Trouble Brewing: the first night, as far as the Poisoner, the Empath, the
//! Drunk and the Spy reach (M1b). Everything else stops with
//! [`Step::Unsupported`] at its place in the night order.
//!
//! The script's own `Event`, `Prompt` and `Answer` are assembled here from the
//! per-character words in [`vocabulary`]; untagged, so each serialises as the
//! character's own word, `{ type: PoisonerChose, ... }`.

mod state;
pub mod vocabulary;

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use clocktower_domain::{
    Decision, DecisionDraft, DecisionKind, EventDraft, EventEntry, GameConfig, Owner, RuleId,
    Status, Visibility,
};
use clocktower_engine::{Ruleset, Step};
use serde::{Deserialize, Serialize};
use state::{Choice, PlayerState, State};
use vocabulary::*;

pub struct Tb;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Event {
    Poisoner(PoisonerEvent),
    Empath(EmpathEvent),
    Spy(SpyEvent),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Prompt {
    Poisoner(PoisonerPrompt),
    Empath(EmpathPrompt),
    Spy(SpyPrompt),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Answer {
    Poisoner(PoisonerAnswer),
    Empath(EmpathAnswer),
    Spy(SpyAnswer),
}

/// How a game ends. No rule that ends the game is implemented, so there is none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {}

/// What a manual override may change (D54). The Trouble Brewing changes are
/// not written yet, so every override is refused as not of this form.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Change {}

type TbStep = Step<Event, Prompt, Outcome>;

fn unsupported(rule: Option<&str>, message: &str) -> TbStep {
    Step::Unsupported {
        rule: rule.map(RuleId::new),
        message: String::from(message),
    }
}

fn ask(kind: DecisionKind, owner: Owner, rule: &str, prompt: Prompt) -> TbStep {
    Step::Suspend(vec![DecisionDraft {
        kind,
        owner,
        rule: RuleId::new(rule),
        visibility: Visibility::Storyteller,
        prompt,
    }])
}

fn storyteller(rule: &str, prompt: Prompt) -> TbStep {
    ask(
        DecisionKind::StorytellerDecision,
        Owner::Storyteller,
        rule,
        prompt,
    )
}

fn commit(event: Event, rule: &str) -> TbStep {
    Step::Commit(vec![EventDraft::new(event, rule)])
}

/// The first night's order for Trouble Brewing's characters, from
/// zh-wiki-night-order, 首个夜晚 (D26), after dusk and Minion and Demon info
/// and before dawn. The Imp, the Outsiders other than the Butler and the
/// Townsfolk not listed here have no entry on the first night.
const FIRST_NIGHT: [&str; 9] = [
    "poisoner",
    "washerwoman",
    "librarian",
    "investigator",
    "chef",
    "empath",
    "fortuneteller",
    "butler",
    "spy",
];

/// zh-wiki-night-order, 首个夜晚, 爪牙信息 and 恶魔信息: "如果有七名或更多玩家".
const EVIL_INFO_FROM: usize = 7;

fn poisoner_turn(state: &State, poisoner: &PlayerState) -> Option<TbStep> {
    let Some(choice) = state.choice_of(&poisoner.id) else {
        return Some(ask(
            DecisionKind::PlayerAction,
            Owner::Player {
                player: poisoner.id.clone(),
            },
            "TB-POISONER-CHOICE",
            Prompt::Poisoner(PoisonerPrompt::PoisonerChooses {
                poisoner: poisoner.id.clone(),
                options: state.players.iter().map(|p| p.id.clone()).collect(),
            }),
        ));
    };
    if choice.resolved {
        return None;
    }
    if poisoner.poisoned_by.is_some() {
        return Some(unsupported(
            Some("TB-POISONER-MALFUNCTION"),
            "A poisoned Poisoner's choice is not implemented. / 中毒的投毒者的选择尚未实现。",
        ));
    }
    if choice.target == poisoner.id {
        return Some(unsupported(
            // shortcut: D66 (with D68) settles this; resolve it once an independent fixture covers it.
            Some("TB-POISONER-CHOOSES-SELF"),
            "The Poisoner chose themself (house rule D66): not implemented until a fixture covers it. Storyteller, decide. / 投毒者选择了自己（房规 D66）：在有测试用例覆盖之前尚未实现。请说书人裁定。",
        ));
    }
    let Some(target) = state.player(&choice.target) else {
        return Some(unsupported(
            None,
            "The chosen player is not in the game. / 被选择的玩家不在游戏中。",
        ));
    };
    if target.is("spy") || target.is("recluse") {
        return Some(unsupported(
            // shortcut: D65 settles this (nothing is asked); resolve it once an independent fixture covers it.
            Some("TB-SPY-REGISTERS-ONLY-WHEN-OUTCOME-DEPENDS"),
            "The Poisoner chose the Spy or the Recluse, so no registration is asked (house rule D65), but this is not implemented until a fixture covers it. Storyteller, decide. / 投毒者选择了间谍或陌客，因此不询问登记（房规 D65）；但在有测试用例覆盖之前尚未实现。请说书人裁定。",
        ));
    }
    Some(commit(
        Event::Poisoner(PoisonerEvent::PoisonedByPoisoner {
            player: target.id.clone(),
            poisoner: poisoner.id.clone(),
        }),
        "TB-POISONER-POISONS",
    ))
}

fn empath_turn(state: &State, empath: &PlayerState) -> TbStep {
    let Some((clockwise, counterclockwise)) = state.alive_neighbors(&empath.id) else {
        return unsupported(
            // shortcut: D67 settles the one-neighbour case; resolve it once an independent fixture covers it.
            Some("TB-EMPATH-ONE-ALIVE-NEIGHBOR"),
            "The Empath's closest alive player is the same in both directions, or there is none (house rule D67): not implemented until a fixture covers it. Storyteller, decide. / 共情者两侧最近的存活玩家为同一人或不存在（房规 D67）：在有测试用例覆盖之前尚未实现。请说书人裁定。",
        );
    };
    let prompt = |options: Vec<u8>| {
        Prompt::Empath(EmpathPrompt::EmpathLearns {
            empath: empath.id.clone(),
            clockwise: clockwise.id.clone(),
            counterclockwise: counterclockwise.id.clone(),
            options,
        })
    };
    if empath.is("drunk") {
        return storyteller("TB-DRUNK-FALSE-INFO", prompt(vec![0, 1, 2]));
    }
    if empath.poisoned_by.is_some() {
        // A poisoned Empath is asked as usual; only a sober and healthy one is
        // held to the true count (TB-EMPATH-COUNT, interactions and forbidden).
        return storyteller("TB-EMPATH-COUNT", prompt(vec![0, 1, 2]));
    }
    let mut evil = 0;
    for neighbor in [clockwise, counterclockwise] {
        match registered_to_empath(state, empath, neighbor) {
            Ok(Alignment::Evil) => evil += 1,
            Ok(Alignment::Good) => {}
            Err(step) => return step,
        }
    }
    storyteller("TB-EMPATH-COUNT", prompt(vec![evil]))
}

/// The alignment `neighbor` registers as to the Empath's ability, or the step
/// that must come first.
fn registered_to_empath(
    state: &State,
    empath: &PlayerState,
    neighbor: &PlayerState,
) -> Result<Alignment, TbStep> {
    if neighbor.is("recluse") {
        return Err(unsupported(
            None,
            "The Recluse's registration is not implemented. / 陌客的登记方式尚未实现。",
        ));
    }
    if !neighbor.is("spy") {
        return Ok(neighbor.alignment);
    }
    if neighbor.poisoned_by.is_some() {
        return Err(unsupported(
            Some("TB-SPY-REGISTERS-GOOD"),
            "How a poisoned Spy registers is the general rule of poisoning, not implemented. / 中毒的间谍如何被登记属于中毒的通用规则，尚未实现。",
        ));
    }
    let context = RegistrationContext {
        ability_of: empath.id.clone(),
        character: CharacterId(String::from("empath")),
    };
    match state.registered_alignment(&neighbor.id, &context) {
        Some(RegisteredAlignment::Good) => Ok(Alignment::Good),
        Some(RegisteredAlignment::Evil) => Ok(Alignment::Evil),
        None => {
            let mut options = vec![RegisteredAlignment::Good];
            if neighbor.alignment == Alignment::Evil {
                options.push(RegisteredAlignment::Evil);
            }
            Err(storyteller(
                "TB-SPY-REGISTERS-GOOD",
                Prompt::Spy(SpyPrompt::SpyAlignmentRegistration {
                    spy: neighbor.id.clone(),
                    context,
                    options,
                }),
            ))
        }
    }
}

fn spy_turn(spy: &PlayerState) -> TbStep {
    let mut options = vec![GrimoireShown::True];
    if spy.poisoned_by.is_some() {
        options.push(GrimoireShown::False);
    }
    storyteller(
        "TB-SPY-SEES-GRIMOIRE",
        Prompt::Spy(SpyPrompt::ShowSpyGrimoire {
            spy: spy.id.clone(),
            options,
        }),
    )
}

fn offered<T: PartialEq>(options: &[T], chosen: &T) -> Result<(), String> {
    if options.contains(chosen) {
        Ok(())
    } else {
        Err(String::from(
            "That answer is not one of the legal options. / 该答案不在合法选项之中。",
        ))
    }
}

fn mismatched() -> Result<Vec<EventDraft<Event>>, String> {
    Err(String::from(
        "That kind of answer does not fit this decision. / 该类答案与此决定不符。",
    ))
}

impl Ruleset for Tb {
    const ID: &'static str = "tb";
    const VERSION: &'static str = "2026-12-11";

    type Setup = Setup;
    type State = State;
    type Event = Event;
    type Prompt = Prompt;
    type Answer = Answer;
    type Outcome = Outcome;
    type Change = Change;
    type View = View;

    fn init(config: &GameConfig, setup: &Setup) -> Result<State, Vec<String>> {
        State::new(config, setup)
    }

    fn apply(state: &mut State, entry: &EventEntry<Event>) {
        match &entry.event {
            Event::Poisoner(PoisonerEvent::PoisonerChose { poisoner, target }) => {
                state.choices.push(Choice {
                    poisoner: poisoner.clone(),
                    target: target.clone(),
                    resolved: false,
                });
            }
            Event::Poisoner(PoisonerEvent::PoisonedByPoisoner { player, poisoner }) => {
                if let Some(target) = state.player_mut(player) {
                    target.poisoned_by = Some(poisoner.clone());
                }
                for choice in state.choices.iter_mut() {
                    if &choice.poisoner == poisoner {
                        choice.resolved = true;
                    }
                }
            }
            Event::Poisoner(PoisonerEvent::PoisonEnded { player, .. }) => {
                if let Some(target) = state.player_mut(player) {
                    target.poisoned_by = None;
                }
            }
            Event::Empath(EmpathEvent::EmpathShown { empath: player, .. })
            | Event::Spy(SpyEvent::SpyShownGrimoire { spy: player, .. }) => {
                state.acted.insert(player.clone());
            }
            Event::Spy(SpyEvent::SpyRegisteredAlignment {
                spy,
                context,
                alignment,
            }) => {
                state
                    .registrations
                    .push((spy.clone(), context.clone(), *alignment));
            }
            // Never asked: TB-SPY-REGISTERS-TOWNSFOLK-OR-OUTSIDER is not implemented.
            Event::Spy(SpyEvent::SpyRegisteredCharacter { .. }) => {}
        }
    }

    fn step(state: &State) -> TbStep {
        if state.players.len() >= EVIL_INFO_FROM {
            return unsupported(
                None,
                "Minion and Demon info on the first night is not implemented. / 首个夜晚的爪牙信息与恶魔信息尚未实现。",
            );
        }
        for character in FIRST_NIGHT {
            for player in state.players.iter() {
                if player.life == Life::Dead || player.wakes_as() != character {
                    continue;
                }
                let turn = match character {
                    "poisoner" => poisoner_turn(state, player),
                    "empath" if !state.acted.contains(&player.id) => {
                        Some(empath_turn(state, player))
                    }
                    "spy" if !state.acted.contains(&player.id) => Some(spy_turn(player)),
                    "empath" | "spy" => None,
                    _ => Some(unsupported(
                        None,
                        "A character acting at this point of the first night is not implemented. / 首个夜晚此时行动的角色尚未实现。",
                    )),
                };
                if let Some(turn) = turn {
                    return turn;
                }
            }
        }
        unsupported(None, "Dawn is not implemented. / 黎明尚未实现。")
    }

    fn answer(
        _state: &State,
        decision: &Decision<Prompt>,
        answer: &Answer,
    ) -> Result<Vec<EventDraft<Event>>, String> {
        let rule = decision.rule.as_str();
        let one = |event: Event| Ok(vec![EventDraft::new(event, rule)]);
        match &decision.prompt {
            Prompt::Poisoner(PoisonerPrompt::PoisonerChooses { poisoner, options }) => match answer
            {
                Answer::Poisoner(PoisonerAnswer::PoisonerChose { target }) => {
                    offered(options, target)?;
                    one(Event::Poisoner(PoisonerEvent::PoisonerChose {
                        poisoner: poisoner.clone(),
                        target: target.clone(),
                    }))
                }
                Answer::Empath(_) | Answer::Spy(_) => mismatched(),
            },
            Prompt::Empath(EmpathPrompt::EmpathLearns {
                empath, options, ..
            }) => match answer {
                Answer::Empath(EmpathAnswer::EmpathShown { number }) => {
                    offered(options, number)?;
                    one(Event::Empath(EmpathEvent::EmpathShown {
                        empath: empath.clone(),
                        number: *number,
                    }))
                }
                Answer::Poisoner(_) | Answer::Spy(_) => mismatched(),
            },
            Prompt::Spy(SpyPrompt::ShowSpyGrimoire { spy, options }) => match answer {
                Answer::Spy(SpyAnswer::SpyShownGrimoire { shown }) => {
                    offered(options, shown)?;
                    let mut draft = EventDraft::new(
                        Event::Spy(SpyEvent::SpyShownGrimoire {
                            spy: spy.clone(),
                            shown: *shown,
                        }),
                        rule,
                    );
                    if *shown == GrimoireShown::False {
                        draft.rules.push(RuleId::new("TB-SPY-GRIMOIRE-MALFUNCTION"));
                    }
                    Ok(vec![draft])
                }
                Answer::Spy(
                    SpyAnswer::SpyRegisteredAlignment { .. }
                    | SpyAnswer::SpyRegisteredCharacter { .. },
                )
                | Answer::Poisoner(_)
                | Answer::Empath(_) => mismatched(),
            },
            Prompt::Spy(SpyPrompt::SpyAlignmentRegistration {
                spy,
                context,
                options,
            }) => match answer {
                Answer::Spy(SpyAnswer::SpyRegisteredAlignment { alignment }) => {
                    offered(options, alignment)?;
                    one(Event::Spy(SpyEvent::SpyRegisteredAlignment {
                        spy: spy.clone(),
                        context: context.clone(),
                        alignment: *alignment,
                    }))
                }
                Answer::Spy(
                    SpyAnswer::SpyShownGrimoire { .. } | SpyAnswer::SpyRegisteredCharacter { .. },
                )
                | Answer::Poisoner(_)
                | Answer::Empath(_) => mismatched(),
            },
            Prompt::Spy(SpyPrompt::SpyCharacterRegistration {
                spy,
                context,
                options,
            }) => match answer {
                Answer::Spy(SpyAnswer::SpyRegisteredCharacter { character }) => {
                    offered(options, character)?;
                    one(Event::Spy(SpyEvent::SpyRegisteredCharacter {
                        spy: spy.clone(),
                        context: context.clone(),
                        character: character.clone(),
                    }))
                }
                Answer::Spy(
                    SpyAnswer::SpyShownGrimoire { .. } | SpyAnswer::SpyRegisteredAlignment { .. },
                )
                | Answer::Poisoner(_)
                | Answer::Empath(_) => mismatched(),
            },
        }
    }

    fn manual_override(
        _state: &State,
        _status: Status,
        change: &Change,
    ) -> Result<Vec<Event>, String> {
        match *change {}
    }

    fn view(state: &State) -> View {
        state.view()
    }
}
