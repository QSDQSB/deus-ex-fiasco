//! Trouble Brewing: nights and days in turn, as far as the Poisoner, the
//! Empath, the Drunk and the Spy reach at night and nominations reach by day
//! (M1b, M1c). Everything else stops with [`Step::Unsupported`] at its place in
//! the night order or the day.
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
use state::{Choice, Nominations, Phase, PlayerState, State};
use vocabulary::*;

pub struct Tb;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Event {
    Phase(PhaseEvent),
    Nomination(NominationEvent),
    Execution(ExecutionEvent),
    Poisoner(PoisonerEvent),
    Empath(EmpathEvent),
    Spy(SpyEvent),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Prompt {
    Phase(PhasePrompt),
    Nomination(NominationPrompt),
    Poisoner(PoisonerPrompt),
    Empath(EmpathPrompt),
    Spy(SpyPrompt),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Answer {
    Phase(PhaseAnswer),
    Nomination(NominationAnswer),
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

fn draft(kind: DecisionKind, owner: Owner, rule: &str, prompt: Prompt) -> DecisionDraft<Prompt> {
    DecisionDraft {
        kind,
        owner,
        rule: RuleId::new(rule),
        visibility: Visibility::Storyteller,
        prompt,
    }
}

fn ask(kind: DecisionKind, owner: Owner, rule: &str, prompt: Prompt) -> TbStep {
    Step::Suspend(vec![draft(kind, owner, rule, prompt)])
}

fn storyteller(rule: &str, prompt: Prompt) -> TbStep {
    ask(
        DecisionKind::StorytellerDecision,
        Owner::Storyteller,
        rule,
        prompt,
    )
}

fn phase_control(rule: &str, prompt: Prompt) -> TbStep {
    ask(DecisionKind::PhaseControl, Owner::Storyteller, rule, prompt)
}

/// The first night's order for Trouble Brewing's characters, from
/// zh-wiki-night-order, 首个夜晚 (D26), after dusk and Minion and Demon info
/// and before dawn (GEN-PHASE-NIGHT-ORDER). The Imp, the Outsiders other than
/// the Butler and the Townsfolk not listed here have no entry on the first
/// night.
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

/// Every other night's order for Trouble Brewing's characters, from
/// zh-wiki-night-order, 其他夜晚 (D26), after dusk and before dawn
/// (GEN-PHASE-NIGHT-ORDER).
const OTHER_NIGHTS: [&str; 10] = [
    "poisoner",
    "monk",
    "scarletwoman",
    "imp",
    "ravenkeeper",
    "empath",
    "fortuneteller",
    "butler",
    "undertaker",
    "spy",
];

/// zh-wiki-night-order, 首个夜晚, 爪牙信息 and 恶魔信息: "如果有七名或更多玩家".
const EVIL_INFO_FROM: usize = 7;

/// GEN-PHASE-DEMON-INFO: three good characters not in play.
const BLUFFS: usize = 3;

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
    let Some(target) = state.player(&choice.target) else {
        return Some(unsupported(
            None,
            "The chosen player is not in the game. / 被选择的玩家不在游戏中。",
        ));
    };
    if target.is("recluse") {
        return Some(unsupported(
            Some("TB-RECLUSE-ASKED-ONLY-WHEN-IT-MATTERS"),
            "The Poisoner chose the Recluse, whose rules are not implemented. Storyteller, decide. / 投毒者选择了陌客，其规则尚未实现。请说书人裁定。",
        ));
    }
    // The Spy is poisoned like anyone: the Poisoner's effect does not depend
    // on registration, so none is asked (D65).
    let mut draft = EventDraft::new(
        Event::Poisoner(PoisonerEvent::PoisonedByPoisoner {
            player: target.id.clone(),
            poisoner: poisoner.id.clone(),
        }),
        "TB-POISONER-POISONS",
    );
    if target.id == poisoner.id {
        // D66: poisoned until dusk like any target; by D68 losing the ability
        // afterwards does not undo it.
        draft.rules.push(RuleId::new("TB-POISONER-CHOOSES-SELF"));
    }
    Some(Step::Commit(vec![draft]))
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
        // A poisoned Empath is asked as usual, and offered every number
        // (GEN-DRUNK-POISON-NOT-TOLD, GEN-DRUNK-POISON-FALSE-INFO); only a
        // sober and healthy one is held to the true count.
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
/// that must come first. A drunk or poisoned neighbor is looked at normally
/// (GEN-DRUNK-POISON-TARGET-NORMAL).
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
    // A poisoned Spy has no ability to register otherwise
    // (GEN-DRUNK-POISON-NO-ABILITY), so nothing is asked.
    if !neighbor.is("spy") || neighbor.poisoned_by.is_some() {
        return Ok(neighbor.alignment);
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

/// Minion info, then Demon info, on night 1 with seven or more players
/// (GEN-PHASE-MINION-INFO, GEN-PHASE-DEMON-INFO). They are not abilities, so
/// each player is shown by their actual character, with no registration.
fn evil_info(state: &State) -> Option<TbStep> {
    if state.players.len() < EVIL_INFO_FROM || state.demon_info_shown {
        return None;
    }
    let (minions, demons) = (state.minions(), state.demons());
    let [demon] = demons.as_slice() else {
        return Some(unsupported(
            Some("GEN-PHASE-MINION-INFO"),
            "Minion and Demon info need exactly one Demon in play. / 爪牙信息与恶魔信息需要恰好一名恶魔在场。",
        ));
    };
    let demon = demon.clone();
    if !state.minion_info_shown {
        return Some(ask(
            DecisionKind::DeliveryConfirmation,
            Owner::Storyteller,
            "GEN-PHASE-MINION-INFO",
            Prompt::Phase(PhasePrompt::ShowMinionInfo { minions, demon }),
        ));
    }
    Some(storyteller(
        "GEN-PHASE-DEMON-INFO",
        Prompt::Phase(PhasePrompt::ShowDemonInfo {
            demon,
            minions,
            options: state.good_characters_not_in_play(),
        }),
    ))
}

/// The next entry of night `night` with work to do, or its dawn
/// (GEN-PHASE-NIGHT-ORDER, GEN-PHASE-DAWN).
fn night_step(state: &State, night: u32) -> TbStep {
    let order: &[&str] = if night == 1 {
        if let Some(step) = evil_info(state) {
            return step;
        }
        &FIRST_NIGHT
    } else {
        &OTHER_NIGHTS
    };
    for character in order {
        for player in state.players.iter() {
            if player.life == Life::Dead || player.wakes_as() != *character {
                continue;
            }
            let turn = match *character {
                "poisoner" => poisoner_turn(state, player),
                "empath" if !state.acted.contains(&player.id) => Some(empath_turn(state, player)),
                "spy" if !state.acted.contains(&player.id) => Some(spy_turn(player)),
                "empath" | "spy" => None,
                _ => Some(unsupported(
                    None,
                    "A character acting at this point of the night is not implemented. / 夜晚此时行动的角色尚未实现。",
                )),
            };
            if let Some(turn) = turn {
                return turn;
            }
        }
    }
    // shortcut: no event here kills anyone, so nobody can have died tonight;
    // announce deaths at dawn (GEN-PHASE-DAWN-ANNOUNCE) once a death is applied.
    Step::Commit(vec![
        EventDraft::new(Event::Phase(PhaseEvent::Dawn { night }), "GEN-PHASE-DAWN"),
        EventDraft::new(
            Event::Phase(PhaseEvent::NobodyDiedAnnounced { night }),
            "GEN-PHASE-DAWN-NOBODY-DIED",
        ),
    ])
}

/// The Storyteller's signal that the players have closed their eyes for
/// night `night` (GEN-PHASE-DUSK).
fn close_eyes(night: u32) -> TbStep {
    phase_control(
        "GEN-PHASE-DUSK",
        Prompt::Phase(PhasePrompt::CloseEyes { night }),
    )
}

fn day_step(state: &State, day: u32, nominations: Nominations) -> TbStep {
    match nominations {
        Nominations::NotOpened => phase_control(
            "GEN-NOM-OPEN",
            Prompt::Nomination(NominationPrompt::OpenNominations { day }),
        ),
        Nominations::Open => {
            let all = || state.players.iter();
            Step::Suspend(vec![
                draft(
                    DecisionKind::PlayerAction,
                    Owner::Storyteller,
                    "GEN-NOM-ONE-AT-A-TIME",
                    Prompt::Nomination(NominationPrompt::Nominate {
                        day,
                        // Only the alive may nominate (GEN-DEATH-CANNOT-NOMINATE);
                        // anyone may be nominated (GEN-NOM-ONCE-EACH). Nobody
                        // has nominated today: a nomination stops at its vote.
                        nominators: all()
                            .filter(|p| p.life == Life::Alive)
                            .map(|p| p.id.clone())
                            .collect(),
                        nominees: all().map(|p| p.id.clone()).collect(),
                    }),
                ),
                draft(
                    DecisionKind::PhaseControl,
                    Owner::Storyteller,
                    "GEN-NOM-CLOSE",
                    Prompt::Nomination(NominationPrompt::CloseNominations { day }),
                ),
            ])
        }
        Nominations::AwaitingVote => unsupported(
            Some("GEN-NOM-NOMINATION"),
            "The vote on a nomination is not implemented. Storyteller, decide. / 对提名的投票尚未实现。请说书人裁定。",
        ),
        // Nobody can be about to die without a vote, so nobody is executed
        // (GEN-EXEC-AT-CLOSE) and the day ends at the next dusk signal
        // (GEN-EXEC-ENDS-DAY).
        Nominations::Closed => close_eyes(day + 1),
    }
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

/// The events of the dusk of night `night`: the end of the day before it
/// (GEN-EXEC-ENDS-DAY), dusk (GEN-PHASE-DUSK), then every Poisoner's poisoning
/// ending (TB-POISONER-ENDS), in that order (D68).
fn dusk(state: &State, night: u32) -> Vec<EventDraft<Event>> {
    let mut events = Vec::new();
    if night > 1 {
        events.push(EventDraft::new(
            Event::Execution(ExecutionEvent::DayEnded { day: night - 1 }),
            "GEN-EXEC-ENDS-DAY",
        ));
    }
    events.push(EventDraft::new(
        Event::Phase(PhaseEvent::Dusk { night }),
        "GEN-PHASE-DUSK",
    ));
    for player in state.players.iter().filter(|p| p.poisoned_by.is_some()) {
        events.push(EventDraft::new(
            Event::Poisoner(PoisonerEvent::PoisonEnded {
                player: player.id.clone(),
                reason: PoisonEndReason::Dusk,
            }),
            "TB-POISONER-ENDS",
        ));
    }
    events
}

fn answer_phase(
    state: &State,
    prompt: &PhasePrompt,
    answer: &Answer,
    rule: &str,
) -> Result<Vec<EventDraft<Event>>, String> {
    let one = |event: PhaseEvent| Ok(vec![EventDraft::new(Event::Phase(event), rule)]);
    match prompt {
        PhasePrompt::CloseEyes { night } => {
            let Answer::Phase(PhaseAnswer::EyesClosed) = answer else {
                return mismatched();
            };
            Ok(dusk(state, *night))
        }
        PhasePrompt::ShowMinionInfo { minions, demon } => {
            let Answer::Phase(PhaseAnswer::MinionInfoShown) = answer else {
                return mismatched();
            };
            one(PhaseEvent::MinionInfoShown {
                minions: minions.clone(),
                demon: demon.clone(),
            })
        }
        PhasePrompt::ShowDemonInfo {
            demon,
            minions,
            options,
        } => {
            let Answer::Phase(PhaseAnswer::DemonInfoShown { bluffs }) = answer else {
                return mismatched();
            };
            for (at, bluff) in bluffs.iter().enumerate() {
                offered(options, bluff)?;
                if bluffs.iter().skip(at + 1).any(|other| other == bluff) {
                    return Err(String::from(
                        "A character is shown twice. / 同一角色被展示了两次。",
                    ));
                }
            }
            if bluffs.len() != BLUFFS {
                return Err(String::from(
                    "Show exactly three characters. / 必须恰好展示三个角色。",
                ));
            }
            one(PhaseEvent::DemonInfoShown {
                demon: demon.clone(),
                minions: minions.clone(),
                bluffs: bluffs.clone(),
            })
        }
    }
}

fn answer_nomination(
    prompt: &NominationPrompt,
    answer: &Answer,
    rule: &str,
) -> Result<Vec<EventDraft<Event>>, String> {
    let one = |event: NominationEvent| Ok(vec![EventDraft::new(Event::Nomination(event), rule)]);
    match prompt {
        NominationPrompt::OpenNominations { day } => {
            let Answer::Nomination(NominationAnswer::OpenNominations) = answer else {
                return mismatched();
            };
            one(NominationEvent::NominationsOpened { day: *day })
        }
        NominationPrompt::Nominate {
            nominators,
            nominees,
            ..
        } => {
            let Answer::Nomination(NominationAnswer::Nominated { nominator, nominee }) = answer
            else {
                return mismatched();
            };
            offered(nominators, nominator)?;
            offered(nominees, nominee)?;
            Ok(vec![EventDraft::new(
                Event::Nomination(NominationEvent::Nominated {
                    nominator: nominator.clone(),
                    nominee: nominee.clone(),
                }),
                "GEN-NOM-NOMINATION",
            )])
        }
        NominationPrompt::CloseNominations { day } => {
            let Answer::Nomination(NominationAnswer::CloseNominations) = answer else {
                return mismatched();
            };
            one(NominationEvent::NominationsClosed { day: *day })
        }
    }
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
            Event::Phase(PhaseEvent::Dusk { night }) => {
                state.phase = Phase::Night(*night);
                state.choices.clear();
                state.acted.clear();
                state.registrations.clear();
            }
            Event::Phase(PhaseEvent::Dawn { night }) => {
                state.phase = Phase::Day(*night, Nominations::NotOpened);
            }
            Event::Phase(PhaseEvent::MinionInfoShown { .. }) => state.minion_info_shown = true,
            Event::Phase(PhaseEvent::DemonInfoShown { .. }) => state.demon_info_shown = true,
            // An announcement changes nothing the engine tracks.
            Event::Phase(PhaseEvent::NobodyDiedAnnounced { .. }) => {}
            Event::Nomination(NominationEvent::NominationsOpened { day }) => {
                state.phase = Phase::Day(*day, Nominations::Open);
            }
            Event::Nomination(NominationEvent::Nominated { .. }) => {
                if let Phase::Day(day, _) = state.phase {
                    state.phase = Phase::Day(day, Nominations::AwaitingVote);
                }
            }
            Event::Nomination(NominationEvent::NominationsClosed { day }) => {
                state.phase = Phase::Day(*day, Nominations::Closed);
            }
            // The day's end is followed at once by dusk, which moves the phase.
            Event::Execution(ExecutionEvent::DayEnded { .. }) => {}
            // Never committed: no vote or execution is implemented.
            Event::Execution(
                ExecutionEvent::AboutToDie { .. }
                | ExecutionEvent::NoLongerAboutToDie { .. }
                | ExecutionEvent::Executed { .. }
                | ExecutionEvent::ExecutionAnnounced { .. },
            ) => {}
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
        match state.phase {
            // The game begins with night 1, at its dusk (GEN-PHASE-ALTERNATE).
            Phase::Start => close_eyes(1),
            Phase::Night(night) => night_step(state, night),
            Phase::Day(day, nominations) => day_step(state, day, nominations),
        }
    }

    fn answer(
        state: &State,
        decision: &Decision<Prompt>,
        answer: &Answer,
    ) -> Result<Vec<EventDraft<Event>>, String> {
        let rule = decision.rule.as_str();
        let one = |event: Event| Ok(vec![EventDraft::new(event, rule)]);
        match &decision.prompt {
            Prompt::Phase(prompt) => answer_phase(state, prompt, answer, rule),
            Prompt::Nomination(prompt) => answer_nomination(prompt, answer, rule),
            Prompt::Poisoner(PoisonerPrompt::PoisonerChooses { poisoner, options }) => {
                let Answer::Poisoner(PoisonerAnswer::PoisonerChose { target }) = answer else {
                    return mismatched();
                };
                offered(options, target)?;
                one(Event::Poisoner(PoisonerEvent::PoisonerChose {
                    poisoner: poisoner.clone(),
                    target: target.clone(),
                }))
            }
            Prompt::Empath(EmpathPrompt::EmpathLearns {
                empath, options, ..
            }) => {
                let Answer::Empath(EmpathAnswer::EmpathShown { number }) = answer else {
                    return mismatched();
                };
                offered(options, number)?;
                one(Event::Empath(EmpathEvent::EmpathShown {
                    empath: empath.clone(),
                    number: *number,
                }))
            }
            Prompt::Spy(SpyPrompt::ShowSpyGrimoire { spy, options }) => {
                let Answer::Spy(SpyAnswer::SpyShownGrimoire { shown }) = answer else {
                    return mismatched();
                };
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
            Prompt::Spy(SpyPrompt::SpyAlignmentRegistration {
                spy,
                context,
                options,
            }) => {
                let Answer::Spy(SpyAnswer::SpyRegisteredAlignment { alignment }) = answer else {
                    return mismatched();
                };
                offered(options, alignment)?;
                one(Event::Spy(SpyEvent::SpyRegisteredAlignment {
                    spy: spy.clone(),
                    context: context.clone(),
                    alignment: *alignment,
                }))
            }
            Prompt::Spy(SpyPrompt::SpyCharacterRegistration {
                spy,
                context,
                options,
            }) => {
                let Answer::Spy(SpyAnswer::SpyRegisteredCharacter { character }) = answer else {
                    return mismatched();
                };
                offered(options, character)?;
                one(Event::Spy(SpyEvent::SpyRegisteredCharacter {
                    spy: spy.clone(),
                    context: context.clone(),
                    character: character.clone(),
                }))
            }
        }
    }

    /// The call for nominations and their close are pending side by side; each
    /// stops asking once the day's nominations are no longer open and idle:
    /// closed (GEN-NOM-CLOSE), or a nomination awaiting its vote
    /// (GEN-NOM-ONE-AT-A-TIME).
    fn withdrawn(state: &State, decision: &Decision<Prompt>) -> bool {
        match &decision.prompt {
            Prompt::Nomination(
                NominationPrompt::Nominate { day, .. } | NominationPrompt::CloseNominations { day },
            ) => state.phase != Phase::Day(*day, Nominations::Open),
            Prompt::Nomination(NominationPrompt::OpenNominations { .. })
            | Prompt::Phase(_)
            | Prompt::Poisoner(_)
            | Prompt::Empath(_)
            | Prompt::Spy(_) => false,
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
