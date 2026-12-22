//! Trouble Brewing: nights and days in turn, as far as the Poisoner, the
//! Washerwoman, the Librarian, the Chef, the Investigator, the Empath, the
//! Drunk, the Spy, the Recluse's registrations, the Monk, the Soldier, the
//! Undertaker, the Ravenkeeper, the Imp, the Mayor's redirect, the Butler and
//! the Fortune Teller (with the Red Herring chosen before night 1) reach at
//! night, and nominations, the vote, the execution and the death it causes
//! reach by day (M1b, M1c), with the Virgin, the Saint and the Slayer, the
//! Scarlet Woman becoming the Demon and being told, the Mayor's win at dusk
//! and the end of the game after any death; the setup (player count, the
//! setup sheet's counts, the Baron's and the Drunk's adjustments) is checked
//! when the game is created. Everything else stops with
//! [`Step::Unsupported`] at
//! its place in the night order or the day.
//!
//! The script's own `Event`, `Prompt` and `Answer` are assembled here from the
//! per-character words in [`vocabulary`]; untagged, so each serialises as the
//! character's own word, `{ type: PoisonerChose, ... }`.

mod state;
pub mod vocabulary;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use clocktower_domain::{
    Decision, DecisionDraft, DecisionKind, EventDraft, EventEntry, GameConfig, Owner, RuleId,
    Status, Visibility,
};
use clocktower_engine::{Ruleset, Step};
use serde::{Deserialize, Serialize};
use state::{
    Choice, Nominations, Phase, PlayerState, State, Today, is_demon, is_minion, is_outsider,
    is_townsfolk,
};
use vocabulary::*;

pub struct Tb;

/// Trouble Brewing's characters with the type of each, by id, sorted
/// (GEN-TYPE-TB-CHARACTERS): the script's public table, for a reader that has
/// no game (D-arch-tb-script-table).
pub fn characters() -> Vec<(CharacterId, CharacterType)> {
    state::characters()
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Event {
    Phase(PhaseEvent),
    Nomination(NominationEvent),
    Vote(VoteEvent),
    Execution(ExecutionEvent),
    Death(DeathEvent),
    Poisoner(PoisonerEvent),
    Empath(EmpathEvent),
    Spy(SpyEvent),
    Chef(ChefEvent),
    Investigator(InvestigatorEvent),
    Recluse(RecluseEvent),
    Washerwoman(WasherwomanEvent),
    Librarian(LibrarianEvent),
    Imp(ImpEvent),
    Monk(MonkEvent),
    Undertaker(UndertakerEvent),
    Ravenkeeper(RavenkeeperEvent),
    Ability(AbilityEvent),
    ScarletWoman(ScarletWomanEvent),
    Butler(ButlerEvent),
    Saint(SaintEvent),
    Virgin(VirginEvent),
    Slayer(SlayerEvent),
    Mayor(MayorEvent),
    FortuneTeller(FortuneTellerEvent),
    GameEnd(GameEndEvent),
    Override(OverrideEvent),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Prompt {
    Phase(PhasePrompt),
    Nomination(NominationPrompt),
    Vote(VotePrompt),
    Poisoner(PoisonerPrompt),
    Empath(EmpathPrompt),
    Spy(SpyPrompt),
    Chef(ChefPrompt),
    Investigator(InvestigatorPrompt),
    Recluse(ReclusePrompt),
    Washerwoman(WasherwomanPrompt),
    Librarian(LibrarianPrompt),
    Imp(ImpPrompt),
    Monk(MonkPrompt),
    Butler(ButlerPrompt),
    Undertaker(UndertakerPrompt),
    Ravenkeeper(RavenkeeperPrompt),
    Ability(AbilityPrompt),
    ScarletWoman(ScarletWomanPrompt),
    Mayor(MayorPrompt),
    FortuneTeller(FortuneTellerPrompt),
    GameEnd(GameEndPrompt),
    Override(OverridePrompt),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Answer {
    Phase(PhaseAnswer),
    Nomination(NominationAnswer),
    Vote(VoteAnswer),
    Poisoner(PoisonerAnswer),
    Empath(EmpathAnswer),
    Spy(SpyAnswer),
    Chef(ChefAnswer),
    Investigator(InvestigatorAnswer),
    Recluse(RecluseAnswer),
    Washerwoman(WasherwomanAnswer),
    Librarian(LibrarianAnswer),
    Imp(ImpAnswer),
    Monk(MonkAnswer),
    Butler(ButlerAnswer),
    Undertaker(UndertakerAnswer),
    Ravenkeeper(RavenkeeperAnswer),
    Ability(AbilityAnswer),
    ScarletWoman(ScarletWomanAnswer),
    Mayor(MayorAnswer),
    Slayer(SlayerAnswer),
    FortuneTeller(FortuneTellerAnswer),
    GameEnd(GameEndAnswer),
    Override(OverrideAnswer),
}

/// How a game ended: `team` won (GEN-END-TEAM-WINS).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Won { team: Alignment },
}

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

/// zh-wiki-night-order, 其他夜晚, 信息类角色行动开始: the place, in every
/// other night's order, where a first-night information ability gained during
/// the game acts (GEN-ABILITY-NEW-CHARACTER-INFORMATION-PLACE). It is no
/// character's entry, so it is not in [`OTHER_NIGHTS`]; in that page it comes
/// after the Ravenkeeper (守鸦人) and just before the Empath (共情者), so it
/// stands just before this entry.
const INFORMATION_ABILITIES_START_BEFORE: &str = "empath";

/// zh-wiki-night-order, 首个夜晚, 爪牙信息 and 恶魔信息: "如果有七名或更多玩家".
const EVIL_INFO_FROM: usize = 7;

/// GEN-PHASE-DEMON-INFO: three good characters not in play.
const BLUFFS: usize = 3;

/// TB-SCARLETWOMAN-BECOMES-DEMON: "five or more players just before the Demon
/// dies".
const SCARLET_WOMAN_FROM: usize = 5;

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
    // A poisoned Poisoner's choice was resolved as wasted when it was
    // recorded (TB-POISONER-MALFUNCTION); a resolved choice returned above.
    let Some(target) = state.player(&choice.target) else {
        return Some(unsupported(
            None,
            "The chosen player is not in the game. / 被选择的玩家不在游戏中。",
        ));
    };
    // The Spy and the Recluse are poisoned like anyone: the Poisoner's effect
    // does not depend on registration, so none is asked (D65,
    // TB-RECLUSE-ASKED-ONLY-WHEN-IT-MATTERS).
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
    if empath.is_poisoned() {
        // A poisoned Empath is asked as usual, and offered every number
        // (GEN-DRUNK-POISON-NOT-TOLD, GEN-DRUNK-POISON-FALSE-INFO); only a
        // sober and healthy one is held to the true count.
        return storyteller("TB-EMPATH-COUNT", prompt(vec![0, 1, 2]));
    }
    let context = registration_context(empath, "empath");
    let mut evil = 0;
    let mut asks = Vec::new();
    for neighbor in [clockwise, counterclockwise] {
        match registered(state, &context, neighbor) {
            Ok(Alignment::Evil) => evil += 1,
            Ok(Alignment::Good) => {}
            Err(ask) => asks.push(*ask),
        }
    }
    if !asks.is_empty() {
        return Step::Suspend(asks);
    }
    storyteller("TB-EMPATH-COUNT", prompt(vec![evil]))
}

fn registration_context(of: &PlayerState, character: &str) -> RegistrationContext {
    RegistrationContext {
        ability_of: of.id.clone(),
        character: CharacterId(String::from(character)),
    }
}

/// Whether `player` may register as an alignment other than their own: a Spy
/// (TB-SPY-REGISTERS-GOOD) or Recluse (TB-RECLUSE-REGISTERS-EVIL) who has the
/// ability, which a poisoned one has not (GEN-DRUNK-POISON-NO-ABILITY).
fn may_register_otherwise(player: &PlayerState) -> bool {
    (player.is("spy") || player.is("recluse")) && !player.is_poisoned()
}

/// The alignment `player` registers as for `context`, or the question to ask
/// the Storyteller first. Call it only where the outcome depends on it (D65).
/// A drunk or poisoned player is looked at normally
/// (GEN-DRUNK-POISON-TARGET-NORMAL).
fn registered(
    state: &State,
    context: &RegistrationContext,
    player: &PlayerState,
) -> Result<Alignment, Box<DecisionDraft<Prompt>>> {
    if !may_register_otherwise(player) {
        return Ok(player.alignment);
    }
    let (rule, prompt) = match state.registered_alignment(&player.id, context) {
        Some(RegisteredAlignment::Good) => return Ok(Alignment::Good),
        Some(RegisteredAlignment::Evil) => return Ok(Alignment::Evil),
        // The Spy: good, or its actual alignment.
        None if player.is("spy") => {
            let mut options = vec![RegisteredAlignment::Good];
            if player.alignment == Alignment::Evil {
                options.push(RegisteredAlignment::Evil);
            }
            (
                "TB-SPY-REGISTERS-GOOD",
                Prompt::Spy(SpyPrompt::SpyAlignmentRegistration {
                    spy: player.id.clone(),
                    context: context.clone(),
                    options,
                }),
            )
        }
        // The Recluse: evil, or its actual alignment.
        None => {
            let mut options = vec![RegisteredAlignment::Evil];
            if player.alignment == Alignment::Good {
                options.push(RegisteredAlignment::Good);
            }
            (
                "TB-RECLUSE-REGISTERS-EVIL",
                Prompt::Recluse(ReclusePrompt::RecluseAlignmentRegistration {
                    recluse: player.id.clone(),
                    context: context.clone(),
                    options,
                }),
            )
        }
    };
    Err(Box::new(draft(
        DecisionKind::StorytellerDecision,
        Owner::Storyteller,
        rule,
        prompt,
    )))
}

fn chef_turn(state: &State, chef: &PlayerState) -> TbStep {
    let prompt = |options: Vec<u8>| {
        Prompt::Chef(ChefPrompt::ChefLearns {
            chef: chef.id.clone(),
            options,
        })
    };
    let count = state.players.len();
    if count < 3 {
        return unsupported(
            Some("TB-CHEF-PAIRS"),
            "Fewer than three players: which pairs are neighbours is not settled. / 玩家少于三名：相邻关系无法确定。",
        );
    }
    // False information: every number a working Chef could get at a table of
    // this size, never one that tells them they are drunk or poisoned
    // (TB-CHEF-YBD-POSSIBLE-NUMBER, D106).
    let Some(most) = State::most_chef_pairs(count) else {
        return unsupported(
            Some("TB-CHEF-YBD-POSSIBLE-NUMBER"),
            "No setup counts for this number of players. / 该人数没有开局配置。",
        );
    };
    let every = || (0..=most).collect();
    if chef.is("drunk") {
        return storyteller("TB-DRUNK-FALSE-INFO", prompt(every()));
    }
    if chef.is_poisoned() {
        // Asked as usual and offered every number (GEN-DRUNK-POISON-NOT-TOLD,
        // GEN-DRUNK-POISON-FALSE-INFO); no registration changes that (D65).
        return storyteller("TB-CHEF-PAIRS", prompt(every()));
    }
    // Neighbours in seat order, the last next to the first (D61); nobody is
    // skipped, alive or dead (TB-CHEF-DEAD-NEIGHBORS-COUNT).
    let maybe_evil = |i: usize| {
        state
            .players
            .get(i % count)
            .is_some_and(|p| p.alignment == Alignment::Evil || may_register_otherwise(p))
    };
    // A player who may register otherwise between two players who may be
    // evil: the players may have been told beforehand
    // (TB-CHEF-PER-PAIR-IF-TOLD-BEFOREHAND).
    let between_evil = (0..count).any(|i| {
        state.players.get(i).is_some_and(may_register_otherwise)
            && maybe_evil(i + count - 1)
            && maybe_evil(i + 1)
    });
    if between_evil {
        match state.told_beforehand.get(&chef.id) {
            None => {
                return ask(
                    DecisionKind::HumanAdjudication,
                    Owner::Storyteller,
                    "TB-CHEF-PER-PAIR-IF-TOLD-BEFOREHAND",
                    Prompt::Chef(ChefPrompt::ChefToldBeforehand {
                        chef: chef.id.clone(),
                    }),
                );
            }
            // Every count some choice of per-pair registrations could give;
            // the Storyteller picks one and no registration is asked (D86).
            // Pairs are independent, so the counts run from the pairs that
            // must be evil to those that may be.
            Some(true) => {
                let surely_evil = |i: usize| {
                    state.players.get(i % count).is_some_and(|p| {
                        p.alignment == Alignment::Evil && !may_register_otherwise(p)
                    })
                };
                let (least, most) = (0..count).fold((0u8, 0u8), |(least, most), i| {
                    (
                        least + u8::from(surely_evil(i) && surely_evil(i + 1)),
                        most + u8::from(maybe_evil(i) && maybe_evil(i + 1)),
                    )
                });
                return storyteller(
                    "TB-CHEF-PER-PAIR-IF-TOLD-BEFOREHAND",
                    prompt((least..=most).collect()),
                );
            }
            Some(false) => {}
        }
    }
    let context = registration_context(chef, "chef");
    let mut evil = Vec::new();
    let mut asks = Vec::new();
    for (i, player) in state.players.iter().enumerate() {
        // Asked only next to a player who may be evil, where the count
        // depends on it (D65, TB-RECLUSE-ASKED-ONLY-WHEN-IT-MATTERS).
        if !may_register_otherwise(player) || !(maybe_evil(i + count - 1) || maybe_evil(i + 1)) {
            evil.push(player.alignment == Alignment::Evil);
            continue;
        }
        // One alignment for every pair of the reading
        // (TB-CHEF-ONE-ALIGNMENT-PER-READING).
        match registered(state, &context, player) {
            Ok(alignment) => evil.push(alignment == Alignment::Evil),
            Err(ask) => asks.push(*ask),
        }
    }
    if !asks.is_empty() {
        return Step::Suspend(asks);
    }
    let pairs = (0..count)
        .filter(|&i| evil.get(i) == Some(&true) && evil.get((i + 1) % count) == Some(&true))
        .count();
    storyteller(
        "TB-CHEF-PAIRS",
        prompt(vec![u8::try_from(pairs).unwrap_or(u8::MAX)]),
    )
}

fn investigator_turn(state: &State, investigator: &PlayerState) -> TbStep {
    let prompt = |options: Vec<OneOfTwoOption>, no_minions: bool| {
        Prompt::Investigator(InvestigatorPrompt::InvestigatorLearns {
            investigator: investigator.id.clone(),
            options,
            no_minions,
        })
    };
    if investigator.is("drunk") || investigator.is_poisoned() {
        // Any two players and any Minion (TB-INVESTIGATOR-MALFUNCTION), or no
        // Minions (TB-INVESTIGATOR-MALFUNCTION-ZERO, D63); no registration
        // changes that (D65).
        let options = any_one_of_two(state, investigator, State::minion_characters());
        let rule = if investigator.is("drunk") {
            "TB-DRUNK-FALSE-INFO"
        } else {
            "TB-INVESTIGATOR-LEARNS"
        };
        return storyteller(rule, prompt(options, true));
    }
    let context = registration_context(investigator, "investigator");
    let mut options = Vec::new();
    for minion in state.players.iter() {
        // The Recluse's character registration is asked first, and a Recluse
        // registered as a Minion may be marked as that Minion (D76, D64,
        // TB-RECLUSE-REGISTERS-MINION-OR-DEMON).
        if minion.is("recluse") && may_register_otherwise(minion) {
            match registered_character(state, &context, minion) {
                Ok(character) if is_minion(&character) => options.push(OneOfTwoOption {
                    marked: minion.id.clone(),
                    characters: vec![character],
                }),
                Ok(_) => {}
                Err(ask) => return Step::Suspend(vec![*ask]),
            }
            continue;
        }
        if !State::is_minion(minion) {
            continue;
        }
        // Asked whether or not another Minion is in play (D79): either way
        // the answer changes which players may be marked (D65, D76).
        if minion.is("spy") && may_register_otherwise(minion) {
            match state.registered_minion(&minion.id, &context) {
                None => {
                    return storyteller(
                        "TB-INVESTIGATOR-SPY-AS-NON-MINION",
                        Prompt::Investigator(InvestigatorPrompt::SpyMinionRegistration {
                            spy: minion.id.clone(),
                            context,
                            options: vec![
                                MinionRegistration::Minion,
                                MinionRegistration::NotAMinion,
                            ],
                        }),
                    );
                }
                Some(MinionRegistration::NotAMinion) => continue,
                Some(MinionRegistration::Minion) => {}
            }
        }
        options.push(OneOfTwoOption {
            marked: minion.id.clone(),
            characters: vec![minion.character.clone()],
        });
    }
    let no_minions = options.is_empty();
    storyteller("TB-INVESTIGATOR-LEARNS", prompt(options, no_minions))
}

/// The character `player` registers as for `context`, or the question to ask
/// the Storyteller first (D76). Call it only for a player who
/// [`may_register_otherwise`], where the outcome depends on it (D65).
fn registered_character(
    state: &State,
    context: &RegistrationContext,
    player: &PlayerState,
) -> Result<CharacterId, Box<DecisionDraft<Prompt>>> {
    if let Some(RegisteredCharacter(character)) = state.registered_character(&player.id, context) {
        return Ok(character.clone());
    }
    let (rule, prompt) = if player.is("spy") {
        (
            "TB-SPY-REGISTERS-TOWNSFOLK-OR-OUTSIDER",
            Prompt::Spy(SpyPrompt::SpyCharacterRegistration {
                spy: player.id.clone(),
                context: context.clone(),
                options: State::spy_character_options()
                    .into_iter()
                    .map(RegisteredCharacter)
                    .collect(),
            }),
        )
    } else {
        (
            "TB-RECLUSE-REGISTERS-MINION-OR-DEMON",
            Prompt::Recluse(ReclusePrompt::RecluseCharacterRegistration {
                recluse: player.id.clone(),
                context: context.clone(),
                options: State::recluse_character_options()
                    .into_iter()
                    .map(RegisteredCharacter)
                    .collect(),
            }),
        )
    };
    Err(Box::new(draft(
        DecisionKind::StorytellerDecision,
        Owner::Storyteller,
        rule,
        prompt,
    )))
}

/// The players a sober and healthy Washerwoman or Librarian (`of`, as
/// `character`) may mark: each player whose character, or the character they
/// register as, is `wanted`, shown as that character. A Spy or Recluse for whom
/// `may_change` holds is asked first (D76), all such questions together.
fn one_of_two_options(
    state: &State,
    of: &PlayerState,
    character: &str,
    wanted: fn(&CharacterId) -> bool,
    may_change: fn(&PlayerState) -> bool,
) -> Result<Vec<OneOfTwoOption>, TbStep> {
    let context = registration_context(of, character);
    let mut options = Vec::new();
    let mut asks = Vec::new();
    for player in state.players.iter() {
        let shown = if may_register_otherwise(player) && may_change(player) {
            match registered_character(state, &context, player) {
                Ok(character) => character,
                Err(ask) => {
                    asks.push(*ask);
                    continue;
                }
            }
        } else {
            player.character.clone()
        };
        if wanted(&shown) {
            options.push(OneOfTwoOption {
                marked: player.id.clone(),
                characters: vec![shown],
            });
        }
    }
    if asks.is_empty() {
        Ok(options)
    } else {
        Err(Step::Suspend(asks))
    }
}

/// Any player but the holder may be marked, as any of `characters`: a drunk
/// or poisoned player's information, the Drunk's included (D108, which also
/// covers D99's Drunk's own seat).
fn any_one_of_two(
    state: &State,
    holder: &PlayerState,
    characters: Vec<CharacterId>,
) -> Vec<OneOfTwoOption> {
    state
        .players
        .iter()
        .filter(|p| p.id != holder.id)
        .map(|p| OneOfTwoOption {
            marked: p.id.clone(),
            characters: characters.clone(),
        })
        .collect()
}

/// `shown` marks a player `options` allows, as a character allowed for them,
/// and another player of the game, never the `holder`, as WRONG
/// (TB-INVESTIGATOR-YBD-NOT-IN-PAIR and its Librarian and Washerwoman twins,
/// D108).
fn check_one_of_two(
    state: &State,
    holder: &PlayerId,
    options: &[OneOfTwoOption],
    shown: &OneOfTwo,
) -> Result<(), String> {
    let allowed = options.iter().any(|option| {
        option.marked == shown.marked && option.characters.contains(&shown.character)
    });
    if !allowed
        || shown.marked == shown.wrong
        || &shown.wrong == holder
        || state.player(&shown.wrong).is_none()
    {
        return Err(String::from(
            "Show a player who may be marked with a character they may be shown as, and one other player. / 须展示一名可被标记的玩家及其可被展示的角色，以及另一名玩家。",
        ));
    }
    Ok(())
}

fn washerwoman_turn(state: &State, washerwoman: &PlayerState) -> TbStep {
    let prompt = |options| {
        Prompt::Washerwoman(WasherwomanPrompt::WasherwomanLearns {
            washerwoman: washerwoman.id.clone(),
            options,
        })
    };
    if washerwoman.is("drunk") || washerwoman.is_poisoned() {
        // Any two players and any Townsfolk, never a character of another type
        // (TB-WASHERWOMAN-MALFUNCTION); no registration changes that (D76).
        let rule = if washerwoman.is("drunk") {
            "TB-DRUNK-FALSE-INFO"
        } else {
            "TB-WASHERWOMAN-LEARNS"
        };
        return storyteller(
            rule,
            prompt(any_one_of_two(
                state,
                washerwoman,
                State::townsfolk_characters(),
            )),
        );
    }
    // Only the Spy can register as a Townsfolk; the Recluse never does (D64),
    // so it is not asked (D65).
    match one_of_two_options(state, washerwoman, "washerwoman", is_townsfolk, |p| {
        p.is("spy")
    }) {
        // Never herself (TB-WASHERWOMAN-YBD-NOT-IN-PAIR, D108), unless she
        // is the only Townsfolk: never empty while she is a sober Townsfolk
        // herself (TB-WASHERWOMAN-NEVER-NONE).
        Ok(mut options) => {
            if options.iter().any(|o| o.marked != washerwoman.id) {
                options.retain(|o| o.marked != washerwoman.id);
            }
            storyteller("TB-WASHERWOMAN-LEARNS", prompt(options))
        }
        Err(asks) => asks,
    }
}

fn librarian_turn(state: &State, librarian: &PlayerState) -> TbStep {
    let prompt = |options, zero| {
        Prompt::Librarian(LibrarianPrompt::LibrarianLearns {
            librarian: librarian.id.clone(),
            options,
            zero,
        })
    };
    if librarian.is("drunk") || librarian.is_poisoned() {
        // Any two players and any Outsider (TB-LIBRARIAN-MALFUNCTION), or "0"
        // (TB-LIBRARIAN-MALFUNCTION-ZERO); no registration changes that (D76).
        let rule = if librarian.is("drunk") {
            "TB-DRUNK-FALSE-INFO"
        } else {
            "TB-LIBRARIAN-LEARNS"
        };
        return storyteller(
            rule,
            prompt(
                any_one_of_two(state, librarian, State::outsider_characters()),
                true,
            ),
        );
    }
    // The Drunk is shown as the Drunk, an Outsider
    // (TB-LIBRARIAN-DRUNK-IS-AN-OUTSIDER); the Spy may register as an
    // Outsider and the Recluse as something else, so both are asked (D76).
    match one_of_two_options(state, librarian, "librarian", is_outsider, |_| true) {
        Ok(options) => {
            let zero = options.is_empty();
            storyteller("TB-LIBRARIAN-LEARNS", prompt(options, zero))
        }
        Err(asks) => asks,
    }
}

fn spy_turn(spy: &PlayerState) -> TbStep {
    let mut options = vec![GrimoireShown::True];
    if spy.is_poisoned() {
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

fn every_player(state: &State) -> Vec<PlayerId> {
    state.players.iter().map(|p| p.id.clone()).collect()
}

/// The Butler's choice of any player but themself (TB-BUTLER-CHOICE); the
/// Master it makes is committed with the answer (TB-BUTLER-MASTER).
fn butler_turn(state: &State, butler: &PlayerState) -> TbStep {
    ask(
        DecisionKind::PlayerAction,
        Owner::Player {
            player: butler.id.clone(),
        },
        "TB-BUTLER-CHOICE",
        Prompt::Butler(ButlerPrompt::ButlerChooses {
            butler: butler.id.clone(),
            options: every_player(state)
                .into_iter()
                .filter(|p| p != &butler.id)
                .collect(),
        }),
    )
}

/// The Monk's choice of any player but themself (TB-MONK-CHOICE), then the
/// protection it gives (TB-MONK-PROTECTS).
fn monk_turn(state: &State, monk: &PlayerState) -> Option<TbStep> {
    let Some(choice) = state.choice_of(&monk.id) else {
        return Some(ask(
            DecisionKind::PlayerAction,
            Owner::Player {
                player: monk.id.clone(),
            },
            "TB-MONK-CHOICE",
            Prompt::Monk(MonkPrompt::MonkChooses {
                monk: monk.id.clone(),
                options: every_player(state)
                    .into_iter()
                    .filter(|p| p != &monk.id)
                    .collect(),
            }),
        ));
    };
    // A drunk or poisoned Monk's choice was resolved as wasted when it was
    // recorded (TB-MONK-MALFUNCTION).
    if choice.resolved {
        return None;
    }
    Some(Step::Commit(vec![EventDraft::new(
        Event::Monk(MonkEvent::ProtectedByMonk {
            player: choice.target.clone(),
            monk: monk.id.clone(),
        }),
        "TB-MONK-PROTECTS",
    )]))
}

/// When `player`'s death-triggered ability is resolved tonight, if chosen.
fn death_trigger(state: &State, player: &PlayerId) -> Option<DeathTriggerTiming> {
    state
        .death_triggers
        .iter()
        .find(|(who, _)| who == player)
        .map(|(_, timing)| *timing)
}

/// The Storyteller's choice of when the Ravenkeeper's ability, triggered by
/// their death tonight, is resolved (GEN-ABILITY-DEATH-TRIGGER-TIMING): at
/// once or at their place in the night order, or, once that place has passed,
/// at once only, still confirmed by the Storyteller.
fn death_trigger_timing(state: &State, player: &PlayerState) -> TbStep {
    storyteller(
        "GEN-ABILITY-DEATH-TRIGGER-TIMING",
        Prompt::Ability(AbilityPrompt::ChooseDeathTriggerTiming {
            player: player.id.clone(),
            character: CharacterId(String::from(player.wakes_as())),
            night_order_place_open: !place_passed(state, &OTHER_NIGHTS, "ravenkeeper"),
        }),
    )
}

/// Whether tonight has gone past `character`'s place in `order`: a player
/// woken by a later entry has begun to act: a decision of their ability has
/// been answered, a registration for it included (D100). A pending,
/// unanswered decision does not count; an override withdraws it and it is
/// asked again in order.
fn place_passed(state: &State, order: &[&str], character: &str) -> bool {
    let later = order
        .iter()
        .position(|c| *c == character)
        .and_then(|at| order.get(at + 1..))
        .unwrap_or_default();
    entries_begun(state, later)
}

/// Whether tonight has gone past 信息类角色行动开始, which stands just before
/// [`INFORMATION_ABILITIES_START_BEFORE`] in the other nights' order: a player
/// woken by that entry or a later one has begun to act, as [`place_passed`]
/// reads it (D-rule-first-night-ability-at-information-place, as D100 on night
/// 1). Read on a night other than the first.
fn information_place_passed(state: &State) -> bool {
    let later = OTHER_NIGHTS
        .iter()
        .position(|c| *c == INFORMATION_ABILITIES_START_BEFORE)
        .and_then(|at| OTHER_NIGHTS.get(at..))
        .unwrap_or_default();
    entries_begun(state, later)
}

/// Whether a player woken by one of `later` has begun to act tonight: a
/// decision of their ability has been answered, a registration for it
/// included (D100).
fn entries_begun(state: &State, later: &[&str]) -> bool {
    let begun = |id: &PlayerId| {
        state.acted.contains(id)
            || state.fortune_teller_choices.contains_key(id)
            // Kept past night 1, but answered only on it, as the Chef acts.
            || (state.phase == Phase::Night(1) && state.told_beforehand.contains_key(id))
            || state
                .registrations
                .iter()
                .any(|(_, c, _)| &c.ability_of == id)
            || state
                .minion_registrations
                .iter()
                .any(|(_, c, _)| &c.ability_of == id)
            || state
                .character_registrations
                .iter()
                .any(|(_, c, _)| &c.ability_of == id)
    };
    state
        .players
        .iter()
        .any(|p| later.contains(&p.wakes_as()) && begun(&p.id))
}

/// The characters a character token shown to `of` (as `character`) for
/// `target` may be, with the rule that offers them, or the registration to
/// ask first (D76). `rule` is the ability's own.
fn token_options(
    state: &State,
    of: &PlayerState,
    character: &str,
    rule: &'static str,
    target: &PlayerState,
) -> Result<(&'static str, Vec<CharacterId>), TbStep> {
    // False information may be any character token of the script
    // (GEN-DRUNK-POISON-FALSE-INFO, TB-DRUNK-FALSE-INFO; a game is contained
    // within its script, D84); no registration changes that (D76).
    if of.is("drunk") {
        // Shown their own character, the Drunk may be shown any Townsfolk of
        // the script that is not another player's character, the one they
        // think they are included; another one tells them they have become
        // it (TB-DRUNK-SELF-SHOWN-OTHER-TOWNSFOLK,
        // D-rule-drunk-shown-any-townsfolk). The Drunk token would tell them
        // they are the Drunk (TB-DRUNK-IS-THE-DRUNK), and any other type
        // takes them out of their belief (TB-DRUNK-BELIEF-SCOPE).
        if target.id == of.id {
            let options = State::townsfolk_characters()
                .into_iter()
                .filter(|townsfolk| {
                    !state
                        .players
                        .iter()
                        .any(|p| p.id != of.id && &p.character == townsfolk)
                })
                .collect();
            return Ok(("TB-DRUNK-SELF-SHOWN-OTHER-TOWNSFOLK", options));
        }
        return Ok(("TB-DRUNK-FALSE-INFO", State::script_character_ids()));
    }
    if of.is_poisoned() {
        return Ok((rule, State::script_character_ids()));
    }
    if may_register_otherwise(target) {
        return match registered_character(state, &registration_context(of, character), target) {
            Ok(shown) => Ok((rule, vec![shown])),
            Err(ask) => Err(Step::Suspend(vec![*ask])),
        };
    }
    Ok((rule, vec![target.character.clone()]))
}

/// The dead Ravenkeeper's choice of any player (TB-RAVENKEEPER-WAKES,
/// GEN-ABILITY-ANY-PLAYER), then the character they are shown
/// (TB-RAVENKEEPER-LEARNS). A drunk or poisoned one, or the Drunk, is woken
/// the same way (TB-RAVENKEEPER-WHEN-DRUNK).
fn ravenkeeper_turn(state: &State, ravenkeeper: &PlayerState) -> Option<TbStep> {
    if state.acted.contains(&ravenkeeper.id) {
        return None;
    }
    let Some(choice) = state.choice_of(&ravenkeeper.id) else {
        let rule = if ravenkeeper.is("drunk") || ravenkeeper.is_poisoned() {
            "TB-RAVENKEEPER-WHEN-DRUNK"
        } else {
            "TB-RAVENKEEPER-WAKES"
        };
        return Some(ask(
            DecisionKind::PlayerAction,
            Owner::Player {
                player: ravenkeeper.id.clone(),
            },
            rule,
            Prompt::Ravenkeeper(RavenkeeperPrompt::RavenkeeperChooses {
                ravenkeeper: ravenkeeper.id.clone(),
                options: every_player(state),
            }),
        ));
    };
    let Some(target) = state.player(&choice.target) else {
        return Some(unsupported(
            None,
            "The chosen player is not in the game. / 被选择的玩家不在游戏中。",
        ));
    };
    Some(
        match token_options(
            state,
            ravenkeeper,
            "ravenkeeper",
            "TB-RAVENKEEPER-LEARNS",
            target,
        ) {
            Ok((rule, options)) => storyteller(
                rule,
                Prompt::Ravenkeeper(RavenkeeperPrompt::RavenkeeperLearns {
                    ravenkeeper: ravenkeeper.id.clone(),
                    target: target.id.clone(),
                    options,
                }),
            ),
            Err(ask) => ask,
        },
    )
}

/// The Undertaker is shown the character of the player who died by execution
/// today (TB-UNDERTAKER-LEARNS), or, with none, woken and shown nothing
/// (TB-UNDERTAKER-NOTHING-TO-LEARN). A drunk or poisoned Undertaker after a
/// death by execution is offered every character of the script by
/// `token_options` and never nothing (TB-UNDERTAKER-DRUNK-AFTER-EXECUTION).
fn undertaker_turn(state: &State, undertaker: &PlayerState) -> TbStep {
    // Whatever the Undertaker's state at the execution
    // (TB-UNDERTAKER-MARKED-WHEN-DRUNK).
    let Some(executed) = state
        .today
        .died_by_execution
        .as_ref()
        .and_then(|id| state.player(id))
    else {
        // Drunk or poisoned, shown nothing all the same (D98).
        return ask(
            DecisionKind::DeliveryConfirmation,
            Owner::Storyteller,
            "TB-UNDERTAKER-NOTHING-TO-LEARN",
            Prompt::Undertaker(UndertakerPrompt::UndertakerShowNothing {
                undertaker: undertaker.id.clone(),
            }),
        );
    };
    match token_options(
        state,
        undertaker,
        "undertaker",
        "TB-UNDERTAKER-LEARNS",
        executed,
    ) {
        Ok((rule, options)) => storyteller(
            rule,
            Prompt::Undertaker(UndertakerPrompt::UndertakerLearns {
                undertaker: undertaker.id.clone(),
                executed: executed.id.clone(),
                options,
            }),
        ),
        Err(ask) => ask,
    }
}

/// Why the engine stops on a second alive Imp at night (TB-IMP-CHOICE): not
/// implemented.
const SECOND_IMP: &str = "A second alive Imp at night is not implemented. Storyteller, decide. / 夜晚有第二名存活的小恶魔尚未实现。请说书人裁定。";

/// The Imp's choice of any player, alive or dead, themself included
/// (TB-IMP-CHOICE), then what the attack does (TB-IMP-KILLS).
fn imp_turn(state: &State, imp: &PlayerState) -> Option<TbStep> {
    // A Minion who became the Imp tonight does not act (TB-IMP-NEW-IMP-WAITS).
    if state
        .new_imp
        .as_ref()
        .is_some_and(|(new, _)| new == &imp.id)
    {
        return None;
    }
    let Some((attacker, target)) = &state.attack else {
        // Which of two alive Imps acts is not settled: stop before asking
        // either (TB-IMP-CHOICE, an implementation gap; reached by override).
        let waiting = |p: &PlayerState| state.new_imp.as_ref().is_some_and(|(new, _)| new == &p.id);
        if state.players.iter().any(|p| {
            p.id != imp.id && p.life == Life::Alive && p.wakes_as() == "imp" && !waiting(p)
        }) {
            return Some(unsupported(Some("TB-IMP-CHOICE"), SECOND_IMP));
        }
        return Some(ask(
            DecisionKind::PlayerAction,
            Owner::Player {
                player: imp.id.clone(),
            },
            "TB-IMP-CHOICE",
            Prompt::Imp(ImpPrompt::ImpChooses {
                imp: imp.id.clone(),
                options: every_player(state),
            }),
        ));
    };
    if attacker != &imp.id {
        return Some(unsupported(Some("TB-IMP-CHOICE"), SECOND_IMP));
    }
    let Some(target) = state.player(target) else {
        return Some(unsupported(
            None,
            "The chosen player is not in the game. / 被选择的玩家不在游戏中。",
        ));
    };
    // Nobody dies, and the Imp attacks nobody else (TB-IMP-KILLS): the target
    // is dead (GEN-DEATH-CANNOT-DIE-AGAIN) or has died of this attack, the
    // poisoned Imp's ability is wasted, or the Monk protects the target.
    if target.life == Life::Dead || imp.is_poisoned() || target.is_protected() {
        return None;
    }
    // TB-SOLDIER-SAFE: the attack is recorded, and nothing happens; a
    // poisoned Soldier has no ability and dies (TB-SOLDIER-MALFUNCTION).
    let soldier_malfunction = target.is("soldier");
    if soldier_malfunction && !target.is_poisoned() {
        return None;
    }
    // A sober and healthy Mayor who would die: the Storyteller chooses
    // whether the Mayor dies or another player instead (TB-MAYOR-REDIRECT);
    // the answer commits what follows. A poisoned Mayor has no ability
    // (GEN-DRUNK-POISON-NO-ABILITY) and dies below.
    if target.is("mayor") && !target.is_poisoned() {
        if state.mayor_substitute.is_some() {
            return None;
        }
        return Some(storyteller(
            "TB-MAYOR-REDIRECT",
            Prompt::Mayor(MayorPrompt::MayorWouldDie {
                mayor: target.id.clone(),
                options: every_player(state)
                    .into_iter()
                    .filter(|p| p != &target.id && !decides_game(state, target, imp, p))
                    .collect(),
            }),
        ));
    }
    Some(
        match died(state, target, "TB-IMP-KILLS", target.id == imp.id) {
            Ok((mut events, _)) => {
                if soldier_malfunction && let Some(death) = events.first_mut() {
                    death.rules.push(RuleId::new("TB-SOLDIER-MALFUNCTION"));
                }
                Step::Commit(events)
            }
            Err(stop) => stop,
        },
    )
}

/// Whether `substitute`'s death of the Imp's attack, in the Mayor's place,
/// would make a team win that the Mayor's own death would not
/// (TB-MAYOR-YBD-NO-WINNING-SUBSTITUTE, D105). A substitute who cannot die of
/// it (TB-MAYOR-REDIRECT-CANNOT-DIE) decides nothing.
fn decides_game(
    state: &State,
    mayor: &PlayerState,
    imp: &PlayerState,
    substitute: &PlayerId,
) -> bool {
    let winner = |player: &PlayerState, self_kill: bool| {
        died(state, player, "TB-IMP-KILLS", self_kill)
            .ok()
            .and_then(|(events, _)| {
                events.into_iter().find_map(|e| {
                    if let Event::GameEnd(GameEndEvent::GameWon { team }) = e.event {
                        Some(team)
                    } else {
                        None
                    }
                })
            })
    };
    let Some(sub) = state.player(substitute) else {
        return false;
    };
    if sub.life == Life::Dead || (sub.is("soldier") && !sub.is_poisoned()) || sub.is_protected() {
        return false;
    }
    let won = winner(sub, sub.id == imp.id);
    won.is_some() && won != winner(mayor, false)
}

/// The Imp's attack this night as (Imp, target), the target being the
/// player who dies in the Mayor's place once the Storyteller chose one: that
/// player counts as the target of the Imp's ability (TB-MAYOR-SUBSTITUTE).
fn attacked(state: &State) -> Option<(&PlayerId, &PlayerId)> {
    let (imp, target) = state.attack.as_ref()?;
    Some((imp, state.mayor_substitute.as_ref().unwrap_or(target)))
}

/// What the Storyteller's answer to the Mayor's redirect commits
/// (TB-MAYOR-REDIRECT): the Mayor's death, or the redirection, then the
/// substitute's death of the Imp's attack (TB-MAYOR-SUBSTITUTE), unless the
/// substitute cannot die of it (TB-MAYOR-REDIRECT-CANNOT-DIE).
fn answer_mayor(
    state: &State,
    mayor: &PlayerId,
    options: &[PlayerId],
    answer: &Answer,
) -> Result<Vec<EventDraft<Event>>, String> {
    let Some((imp, _)) = state.attack.as_ref() else {
        return Err(String::from(
            "No attack on the Mayor is recorded tonight. / 今晚没有记录对镇长的攻击。",
        ));
    };
    let stop = |step: TbStep| match step {
        Step::Unsupported { message, .. } => message,
        Step::Commit(_) | Step::Suspend(_) | Step::Terminal(_) => String::from(
            "This death cannot be resolved here. Storyteller, decide. / 此次死亡无法在此结算。请说书人裁定。",
        ),
    };
    match answer {
        Answer::Mayor(MayorAnswer::MayorDies) => {
            let Some(mayor) = state.player(mayor) else {
                return mismatched();
            };
            let (mut events, _) = died(state, mayor, "TB-IMP-KILLS", false).map_err(stop)?;
            if let Some(death) = events.first_mut() {
                death.rules.push(RuleId::new("TB-MAYOR-REDIRECT"));
            }
            Ok(events)
        }
        Answer::Mayor(MayorAnswer::SubstituteDies { player }) => {
            offered(options, player)?;
            let Some(substitute) = state.player(player) else {
                return mismatched();
            };
            let mut events = vec![EventDraft::new(
                Event::Mayor(MayorEvent::MayorDeathRedirected {
                    mayor: mayor.clone(),
                    substitute: player.clone(),
                }),
                "TB-MAYOR-REDIRECT",
            )];
            // Judged as if the Imp had chosen the substitute: a dead player,
            // a sober and healthy Soldier or a Monk-protected player does not
            // die, and nobody dies (TB-MAYOR-REDIRECT-CANNOT-DIE).
            let soldier = substitute.is("soldier");
            if substitute.life == Life::Dead
                || (soldier && !substitute.is_poisoned())
                || substitute.is_protected()
            {
                return Ok(events);
            }
            // The Imp as the substitute has chosen themself
            // (TB-MAYOR-SUBSTITUTE), so dies as by their own attack
            // (TB-IMP-SELF-KILL).
            let (deaths, _) =
                died(state, substitute, "TB-IMP-KILLS", player == imp).map_err(stop)?;
            events.extend(deaths);
            if let Some(death) = events.get_mut(1) {
                death.rules.push(RuleId::new("TB-MAYOR-SUBSTITUTE"));
                if soldier {
                    death.rules.push(RuleId::new("TB-SOLDIER-MALFUNCTION"));
                }
            }
            Ok(events)
        }
        Answer::Phase(_)
        | Answer::Nomination(_)
        | Answer::Vote(_)
        | Answer::Poisoner(_)
        | Answer::Empath(_)
        | Answer::Spy(_)
        | Answer::Chef(_)
        | Answer::Investigator(_)
        | Answer::Recluse(_)
        | Answer::Washerwoman(_)
        | Answer::Librarian(_)
        | Answer::Imp(_)
        | Answer::Monk(_)
        | Answer::Butler(_)
        | Answer::Undertaker(_)
        | Answer::Ravenkeeper(_)
        | Answer::Ability(_)
        | Answer::ScarletWoman(_)
        | Answer::Slayer(_)
        | Answer::FortuneTeller(_)
        | Answer::GameEnd(_)
        | Answer::Override(_) => mismatched(),
    }
}

/// The alive Scarlet Woman who becomes the Demon when it dies with
/// `alive_before` players alive just before (TB-SCARLETWOMAN-BECOMES-DEMON),
/// if her ability works (GEN-DRUNK-POISON-NO-ABILITY).
fn scarlet_woman(state: &State, alive_before: usize) -> Option<PlayerId> {
    if alive_before < SCARLET_WOMAN_FROM {
        return None;
    }
    state
        .players
        .iter()
        .find(|p| p.is("scarletwoman") && p.life == Life::Alive && !p.is_poisoned())
        .map(|p| p.id.clone())
}

/// After the Imp died of their own attack tonight: the Storyteller's choice of
/// the new Imp (TB-IMP-SELF-KILL), then showing it to them
/// (TB-IMP-NEW-IMP-LEARNS), at the Imp's place in the night order.
fn new_imp_step(state: &State) -> Option<TbStep> {
    if let Some((player, shown)) = &state.new_imp {
        return (!shown).then(|| {
            ask(
                DecisionKind::DeliveryConfirmation,
                Owner::Storyteller,
                "TB-IMP-NEW-IMP-LEARNS",
                Prompt::Imp(ImpPrompt::ShowNewImp {
                    player: player.clone(),
                }),
            )
        });
    }
    let (imp, target) = attacked(state)?;
    if imp != target || state.player(imp)?.life == Life::Alive {
        return None;
    }
    let options = new_imp_options(state);
    // With no alive Minion, nobody becomes the Imp (D62,
    // TB-IMP-SELF-KILL-NO-MINION); the death's win was checked when it died.
    if options.is_empty() {
        return None;
    }
    Some(storyteller(
        "TB-IMP-SELF-KILL",
        Prompt::Imp(ImpPrompt::ChooseNewImp {
            imp: imp.clone(),
            options,
        }),
    ))
}

/// The alive Minions who may become the Imp (TB-IMP-SELF-KILL): only the
/// Scarlet Woman while her rule applies (TB-SCARLETWOMAN-IMP-KILLS-SELF).
fn new_imp_options(state: &State) -> Vec<PlayerId> {
    if let Some(scarlet_woman) = scarlet_woman(state, alive_before_self_kill(state)) {
        return vec![scarlet_woman];
    }
    state
        .players
        .iter()
        .filter(|p| p.life == Life::Alive && State::is_minion(p))
        .map(|p| p.id.clone())
        .collect()
}

/// The players alive just before the Imp died of their own attack, the Imp
/// included: that attack killed nobody else, and nothing has died since.
fn alive_before_self_kill(state: &State) -> usize {
    alive(state) + 1
}

/// The death of the alive `player` (GEN-DEATH-DIES), caused under `cause`, and
/// what follows from it at once, in this order (D68): the Scarlet Woman
/// becoming the Demon, which is checked before the win
/// (TB-SCARLETWOMAN-BECOMES-DEMON); else a win, after which nothing follows
/// (GEN-END-TEAM-WINS, D72); else a dead Poisoner's poisoning ending
/// (TB-POISONER-ENDS) and a dead Monk's protection ending (TB-MONK-ENDS).
/// With `self_kill` the Imp died of their own attack, and
/// while a Minion is alive the Imp's own rule picks the new Imp
/// (TB-IMP-SELF-KILL). Returns the events and whether the game was won.
fn died(
    state: &State,
    player: &PlayerState,
    cause: &str,
    self_kill: bool,
) -> Result<(Vec<EventDraft<Event>>, bool), TbStep> {
    let mut death = EventDraft::new(
        Event::Death(DeathEvent::Died {
            player: player.id.clone(),
        }),
        cause,
    );
    death.rules.push(RuleId::new("GEN-DEATH-DIES"));
    let mut events = vec![death];
    let before = alive(state);
    let after = before.saturating_sub(1);
    let demon = State::is_demon(player);
    let replaced = self_kill
        && state
            .players
            .iter()
            .any(|p| p.life == Life::Alive && State::is_minion(p));
    if demon
        && !self_kill
        && let Some(scarlet_woman) = scarlet_woman(state, before)
    {
        events.push(EventDraft::new(
            Event::ScarletWoman(ScarletWomanEvent::ScarletWomanBecameDemon {
                scarlet_woman,
                demon: player.character.clone(),
            }),
            "TB-SCARLETWOMAN-BECOMES-DEMON",
        ));
        return Ok((events, false));
    }
    if after < 2 {
        return Err(unsupported(
            Some("GEN-END-EVIL-WINS"),
            "This death would leave fewer than two players alive, which neither text covers. Storyteller, decide. / 此次死亡后存活玩家将少于两名，两种文本均未涉及。请说书人裁定。",
        ));
    }
    // Good wins once no alive player's actual character is a Demon
    // (GEN-END-GOOD-WINS, GEN-END-EVERY-DEMON); evil at two alive
    // (GEN-END-EVIL-WINS); good if both (GEN-END-BOTH-MET). An Imp replaced
    // by a Minion is not counted as a dead Demon: at two alive, evil wins once
    // the Storyteller's chosen Minion has become the Imp (D97).
    let good = demon
        && !replaced
        && !state
            .players
            .iter()
            .any(|p| p.id != player.id && p.life == Life::Alive && State::is_demon(p));
    let evil = after == 2 && !replaced;
    let won = match (good, evil) {
        (true, true) => Some((Alignment::Good, "GEN-END-BOTH-MET")),
        (true, false) => Some((Alignment::Good, "GEN-END-GOOD-WINS")),
        (false, true) => Some((Alignment::Evil, "GEN-END-EVIL-WINS")),
        (false, false) => None,
    };
    if let Some((team, condition)) = won {
        let mut win = EventDraft::new(
            Event::GameEnd(GameEndEvent::GameWon { team }),
            "GEN-END-TEAM-WINS",
        );
        win.rules.push(RuleId::new(condition));
        if self_kill {
            win.rules.push(RuleId::new("TB-IMP-SELF-KILL-NO-MINION"));
        }
        events.push(win);
        return Ok((events, true));
    }
    for protected in state
        .players
        .iter()
        .filter(|p| p.protected_by.as_ref() == Some(&player.id))
    {
        events.push(EventDraft::new(
            Event::Monk(MonkEvent::ProtectionEnded {
                player: protected.id.clone(),
                reason: ProtectionEndReason::MonkDied,
            }),
            "TB-MONK-ENDS",
        ));
    }
    for poisoned in state
        .players
        .iter()
        .filter(|p| p.poisoned_by.as_ref() == Some(&player.id))
    {
        events.push(EventDraft::new(
            Event::Poisoner(PoisonerEvent::PoisonEnded {
                player: poisoned.id.clone(),
                reason: PoisonEndReason::PoisonerDied,
            }),
            "TB-POISONER-ENDS",
        ));
    }
    // The dead Butler has no ability, so the Master ends at once
    // (TB-BUTLER-MASTER-ENDS).
    if let Some((master, butler)) = &state.master
        && butler == &player.id
    {
        events.push(master_ended(master, butler, MasterEndReason::ButlerDied));
    }
    // A dead Fortune Teller's Red Herring ends, and none replaces it
    // (TB-FORTUNETELLER-RED-HERRING-ENDS).
    if let Some(red_herring) = state.red_herrings.get(&player.id) {
        events.push(EventDraft::new(
            Event::FortuneTeller(FortuneTellerEvent::RedHerringEnded {
                fortune_teller: player.id.clone(),
                player: red_herring.clone(),
                reason: RedHerringEndReason::FortuneTellerDied,
            }),
            "TB-FORTUNETELLER-RED-HERRING-ENDS",
        ));
    }
    Ok((events, false))
}

fn master_ended(
    master: &PlayerId,
    butler: &PlayerId,
    reason: MasterEndReason,
) -> EventDraft<Event> {
    EventDraft::new(
        Event::Butler(ButlerEvent::MasterEnded {
            master: master.clone(),
            butler: butler.clone(),
            reason,
        }),
        "TB-BUTLER-MASTER-ENDS",
    )
}

/// Minion info, then Demon info, on night 1 with seven or more players
/// (GEN-PHASE-MINION-INFO, GEN-PHASE-DEMON-INFO). They are not abilities, so
/// each player is shown by their actual character, with no registration (D73).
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
    // An ability triggered by a death tonight: first the Storyteller's choice
    // of when, then at once if so chosen (GEN-ABILITY-DEATH-TRIGGER-TIMING).
    for player in state.died_tonight.iter().filter_map(|id| state.player(id)) {
        if player.wakes_as() != "ravenkeeper" {
            continue;
        }
        match death_trigger(state, &player.id) {
            None => return death_trigger_timing(state, player),
            Some(DeathTriggerTiming::AtOnce) => {
                if let Some(step) = ravenkeeper_turn(state, player) {
                    return step;
                }
            }
            Some(DeathTriggerTiming::AtNightOrderPlace) => {}
        }
    }
    for character in order {
        // 信息类角色行动开始, just before this entry on every night but the
        // first (GEN-ABILITY-NEW-CHARACTER-INFORMATION-PLACE).
        if night > 1
            && *character == INFORMATION_ABILITIES_START_BEFORE
            && let Some(step) = information_abilities_step(state, night)
        {
            return step;
        }
        if *character == "imp"
            && let Some(step) = new_imp_step(state)
        {
            return step;
        }
        // She acts as the Demon she became at her own place in the night
        // order (D74, GEN-ABILITY-NEW-CHARACTER-FIRST-NIGHT-ORDER), once told.
        if *character == "scarletwoman"
            && let Some(player) = &state.scarlet_woman_to_tell
        {
            let Some(told) = state.player(player).filter(|p| p.life == Life::Alive) else {
                return unsupported(
                    Some("TB-SCARLETWOMAN-TOLD-NEW-DEMON"),
                    "The Scarlet Woman who became the Demon is dead or not in the game; whether she is still told is not settled. Storyteller, decide. / 已成为恶魔的红唇女郎已死亡或不在游戏中；是否仍需告知尚未确定。请说书人裁定。",
                );
            };
            return ask(
                DecisionKind::DeliveryConfirmation,
                Owner::Storyteller,
                "TB-SCARLETWOMAN-TOLD-NEW-DEMON",
                Prompt::ScarletWoman(ScarletWomanPrompt::ShowScarletWomanDemon {
                    player: told.id.clone(),
                    demon: told.character.clone(),
                }),
            );
        }
        for player in state.players.iter() {
            if player.wakes_as() != *character {
                continue;
            }
            if player.life == Life::Dead {
                // A dead player is not woken (GEN-DEATH-NOT-WOKEN), but a
                // Ravenkeeper who died tonight is, at their place if the
                // Storyteller chose it (TB-RAVENKEEPER-WAKES).
                if *character == "ravenkeeper"
                    && state.died_tonight.contains(&player.id)
                    && death_trigger(state, &player.id)
                        == Some(DeathTriggerTiming::AtNightOrderPlace)
                    && let Some(step) = ravenkeeper_turn(state, player)
                {
                    return step;
                }
                continue;
            }
            // A first-night ability gained too late does not act, and its
            // player is not woken for it (GEN-ABILITY-NEW-CHARACTER-FIRST-NIGHT-LATE).
            if state.first_night_ability_lapsed.contains(&player.id) {
                continue;
            }
            let turn = match *character {
                "poisoner" => poisoner_turn(state, player),
                "monk" => monk_turn(state, player),
                "imp" => imp_turn(state, player),
                // The Scarlet Woman's entry wakes her only once she became the
                // Demon (TB-SCARLETWOMAN-TOLD-NEW-DEMON), above; the
                // Ravenkeeper's only on the night they died
                // (TB-RAVENKEEPER-WAKES).
                "scarletwoman" | "ravenkeeper" => None,
                "empath" if !state.acted.contains(&player.id) => Some(empath_turn(state, player)),
                "spy" if !state.acted.contains(&player.id) => Some(spy_turn(player)),
                "chef" if !state.acted.contains(&player.id) => Some(chef_turn(state, player)),
                "investigator" if !state.acted.contains(&player.id) => {
                    Some(investigator_turn(state, player))
                }
                "washerwoman" if !state.acted.contains(&player.id) => {
                    Some(washerwoman_turn(state, player))
                }
                "librarian" if !state.acted.contains(&player.id) => {
                    Some(librarian_turn(state, player))
                }
                "butler" if !state.acted.contains(&player.id) => Some(butler_turn(state, player)),
                "undertaker" if !state.acted.contains(&player.id) => {
                    Some(undertaker_turn(state, player))
                }
                "fortuneteller" if !state.acted.contains(&player.id) => {
                    Some(fortune_teller_turn(state, player))
                }
                "empath" | "spy" | "chef" | "investigator" | "washerwoman" | "librarian"
                | "butler" | "undertaker" | "fortuneteller" => None,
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
    let mut events = vec![EventDraft::new(
        Event::Phase(PhaseEvent::Dawn { night }),
        "GEN-PHASE-DAWN",
    )];
    // The Monk's protection ends at dawn (TB-MONK-ENDS), after the Dawn it
    // follows from (D68) and before the announcement. shortcut: the sources do
    // not order the token's removal against the announcement; neither tells
    // the players anything about it.
    for player in state.players.iter().filter(|p| p.protected_by.is_some()) {
        events.push(EventDraft::new(
            Event::Monk(MonkEvent::ProtectionEnded {
                player: player.id.clone(),
                reason: ProtectionEndReason::Dawn,
            }),
            "TB-MONK-ENDS",
        ));
    }
    if state.died_tonight.is_empty() {
        events.push(EventDraft::new(
            Event::Phase(PhaseEvent::NobodyDiedAnnounced { night }),
            "GEN-PHASE-DAWN-NOBODY-DIED",
        ));
    }
    // Who died, never how (GEN-PHASE-DAWN-ANNOUNCE, GEN-DEATH-ANNOUNCED-NOT-HOW).
    for player in &state.died_tonight {
        let mut announced = EventDraft::new(
            Event::Death(DeathEvent::DeathAnnounced {
                player: player.clone(),
            }),
            "GEN-PHASE-DAWN-ANNOUNCE",
        );
        announced
            .rules
            .push(RuleId::new("GEN-DEATH-ANNOUNCED-NOT-HOW"));
        events.push(announced);
    }
    Step::Commit(events)
}

/// 信息类角色行动开始 on night `night`, not the first: the next first-night
/// information ability gained during the game to act here tonight, or the
/// Storyteller's order of them first when two or more are still to act and the
/// order decided tonight does not cover them all
/// (GEN-ABILITY-NEW-CHARACTER-INFORMATION-PLACE,
/// GEN-ABILITY-NEW-CHARACTER-INFORMATION-PLACE-ORDER); `None` once none is
/// left. A dead player is not woken (GEN-DEATH-NOT-WOKEN).
fn information_abilities_step(state: &State, night: u32) -> Option<TbStep> {
    let waiting: Vec<&PlayerState> = state
        .players
        .iter()
        .filter(|p| {
            state.information_place_due.get(&p.id) == Some(&night)
                && p.life == Life::Alive
                && !state.acted.contains(&p.id)
        })
        .collect();
    let next = match waiting.as_slice() {
        [] => return None,
        [only] => *only,
        several => {
            let ordered = several
                .iter()
                .all(|p| state.information_order.contains(&p.id));
            let first = state
                .information_order
                .iter()
                .find_map(|id| several.iter().find(|p| &p.id == id));
            match first {
                Some(first) if ordered => *first,
                Some(_) | None => {
                    return Some(storyteller(
                        "GEN-ABILITY-NEW-CHARACTER-INFORMATION-PLACE-ORDER",
                        Prompt::Ability(AbilityPrompt::OrderInformationAbilities {
                            night,
                            players: several.iter().map(|p| p.id.clone()).collect(),
                        }),
                    ));
                }
            }
        }
    };
    Some(match next.wakes_as() {
        "washerwoman" => washerwoman_turn(state, next),
        "librarian" => librarian_turn(state, next),
        "investigator" => investigator_turn(state, next),
        "chef" => chef_turn(state, next),
        _ => unsupported(
            Some("GEN-ABILITY-NEW-CHARACTER-INFORMATION-PLACE"),
            "A first-night ability acting at 信息类角色行动开始 other than the Washerwoman's, Librarian's, Investigator's or Chef's is not implemented. Storyteller, decide. / 在“信息类角色行动开始”发动的首夜能力，除洗衣妇、图书管理员、调查员和厨师外尚未实现。请说书人裁定。",
        ),
    })
}

/// While preparing the first night, before the call to close eyes (D80): each
/// Fortune Teller's Red Herring, chosen by the Storyteller from the good
/// players and the Spy (TB-FORTUNETELLER-RED-HERRING-SETUP, D83); then night
/// 1's dusk.
fn start_step(state: &State) -> TbStep {
    // By actual character: the Drunk who thinks they are the Fortune Teller
    // has no Red Herring (TB-FORTUNETELLER-DRUNK-NO-RED-HERRING).
    let Some(fortune_teller) = state
        .players
        .iter()
        .find(|p| p.is("fortuneteller") && !state.red_herrings.contains_key(&p.id))
    else {
        return close_eyes(1);
    };
    // The actually good players plus the Spy, who may register as good; no
    // registration is asked for it (D83).
    storyteller(
        "TB-FORTUNETELLER-RED-HERRING-SETUP",
        Prompt::FortuneTeller(FortuneTellerPrompt::ChooseRedHerring {
            fortune_teller: fortune_teller.id.clone(),
            options: state
                .players
                .iter()
                .filter(|p| p.alignment == Alignment::Good || p.is("spy"))
                .map(|p| p.id.clone())
                .collect(),
        }),
    )
}

/// The Storyteller's choice of a new Red Herring for `fortune_teller`, whose
/// Red Herring `former` turned evil (TB-FORTUNETELLER-RED-HERRING-TURNS-EVIL).
/// The options are those of setup, the actually good players (the Fortune
/// Teller included) and the Spy (D83), other than `former`, alive or dead, in
/// seat order; with none, the Fortune Teller has no Red Herring from then on
/// and nothing is asked (TB-FORTUNETELLER-RED-HERRING-RECHOICE-OPTIONS,
/// D-rule-red-herring-rechoice-as-setup).
fn red_herring_rechoice(state: &State, fortune_teller: &PlayerId, former: &PlayerId) -> TbStep {
    let options: Vec<PlayerId> = state
        .players
        .iter()
        .filter(|p| (p.alignment == Alignment::Good || p.is("spy")) && &p.id != former)
        .map(|p| p.id.clone())
        .collect();
    if options.is_empty() {
        return Step::Commit(vec![EventDraft::new(
            Event::FortuneTeller(FortuneTellerEvent::NoRedHerringLeft {
                fortune_teller: fortune_teller.clone(),
            }),
            "TB-FORTUNETELLER-RED-HERRING-RECHOICE-OPTIONS",
        )]);
    }
    storyteller(
        "TB-FORTUNETELLER-RED-HERRING-TURNS-EVIL",
        Prompt::FortuneTeller(FortuneTellerPrompt::ChooseRedHerring {
            fortune_teller: fortune_teller.clone(),
            options,
        }),
    )
}

/// The Fortune Teller's choice of any two players, alive or dead, themself
/// included (TB-FORTUNETELLER-CHOICE), then the answer they are shown
/// (TB-FORTUNETELLER-LEARNS). The Drunk who thinks they are the Fortune
/// Teller is woken the same way (TB-DRUNK-ACTS-AS-TOWNSFOLK).
fn fortune_teller_turn(state: &State, fortune_teller: &PlayerState) -> TbStep {
    let drunk = fortune_teller.is("drunk");
    let Some(players) = state.fortune_teller_choices.get(&fortune_teller.id) else {
        return ask(
            DecisionKind::PlayerAction,
            Owner::Player {
                player: fortune_teller.id.clone(),
            },
            if drunk {
                "TB-DRUNK-ACTS-AS-TOWNSFOLK"
            } else {
                "TB-FORTUNETELLER-CHOICE"
            },
            Prompt::FortuneTeller(FortuneTellerPrompt::FortuneTellerChooses {
                fortune_teller: fortune_teller.id.clone(),
                options: every_player(state),
            }),
        );
    };
    let prompt = |options| {
        Prompt::FortuneTeller(FortuneTellerPrompt::FortuneTellerLearns {
            fortune_teller: fortune_teller.id.clone(),
            players: players.clone(),
            options,
        })
    };
    let both = || vec![FortuneTellerResult::Yes, FortuneTellerResult::No];
    // Either answer may be shown (TB-DRUNK-FALSE-INFO,
    // GEN-DRUNK-POISON-FALSE-INFO); no registration changes that (D76).
    if drunk {
        return storyteller("TB-DRUNK-FALSE-INFO", prompt(both()));
    }
    if fortune_teller.is_poisoned() {
        return storyteller("TB-FORTUNETELLER-LEARNS", prompt(both()));
    }
    let red_herring = state.red_herrings.get(&fortune_teller.id);
    let chosen: Vec<&PlayerState> = players.iter().filter_map(|id| state.player(id)).collect();
    // A dead Demon counts, and the Red Herring stays one after its death
    // (TB-FORTUNETELLER-RED-HERRING-STAYS).
    let mut yes = chosen
        .iter()
        .any(|p| Some(&p.id) == red_herring || State::is_demon(p));
    // Only the Recluse may register as a Demon (D64; the Spy never does,
    // D76), asked first and only while the answer still depends on it (D65).
    if !yes {
        let context = registration_context(fortune_teller, "fortuneteller");
        for recluse in chosen
            .iter()
            .filter(|p| p.is("recluse") && may_register_otherwise(p))
        {
            match registered_character(state, &context, recluse) {
                Ok(character) if is_demon(&character) => {
                    yes = true;
                    break;
                }
                Ok(_) => {}
                Err(ask) => return Step::Suspend(vec![*ask]),
            }
        }
    }
    let result = if yes {
        FortuneTellerResult::Yes
    } else {
        FortuneTellerResult::No
    };
    storyteller("TB-FORTUNETELLER-LEARNS", prompt(vec![result]))
}

fn answer_fortune_teller(
    state: &State,
    prompt: &FortuneTellerPrompt,
    answer: &Answer,
    rule: &str,
) -> Result<Vec<EventDraft<Event>>, String> {
    let one = |event| Ok(vec![EventDraft::new(Event::FortuneTeller(event), rule)]);
    match prompt {
        FortuneTellerPrompt::ChooseRedHerring {
            fortune_teller,
            options,
        } => {
            let Answer::FortuneTeller(FortuneTellerAnswer::RedHerringChosen { player }) = answer
            else {
                return mismatched();
            };
            offered(options, player)?;
            one(FortuneTellerEvent::RedHerringChosen {
                fortune_teller: fortune_teller.clone(),
                player: player.clone(),
            })
        }
        FortuneTellerPrompt::FortuneTellerChooses {
            fortune_teller,
            options,
        } => {
            let Answer::FortuneTeller(FortuneTellerAnswer::FortuneTellerChose { players }) = answer
            else {
                return mismatched();
            };
            let [first, second] = players;
            offered(options, first)?;
            offered(options, second)?;
            if first == second {
                return Err(String::from(
                    "Choose two different players. / 须选择两名不同的玩家。",
                ));
            }
            one(FortuneTellerEvent::FortuneTellerChose {
                fortune_teller: fortune_teller.clone(),
                players: players.clone(),
            })
        }
        FortuneTellerPrompt::FortuneTellerLearns {
            fortune_teller,
            players,
            options,
        } => {
            let Answer::FortuneTeller(FortuneTellerAnswer::FortuneTellerShown { result }) = answer
            else {
                return mismatched();
            };
            offered(options, result)?;
            let mut draft = EventDraft::new(
                Event::FortuneTeller(FortuneTellerEvent::FortuneTellerShown {
                    fortune_teller: fortune_teller.clone(),
                    result: *result,
                }),
                rule,
            );
            if rule == "TB-FORTUNETELLER-LEARNS" {
                if poisoned(state, fortune_teller) {
                    draft.rules.push(RuleId::new("GEN-DRUNK-POISON-FALSE-INFO"));
                } else if state
                    .red_herrings
                    .get(fortune_teller)
                    .is_some_and(|red_herring| players.contains(red_herring))
                {
                    draft
                        .rules
                        .push(RuleId::new("TB-FORTUNETELLER-RED-HERRING-STAYS"));
                }
            }
            Ok(vec![draft])
        }
    }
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
    let today = &state.today;
    // A shot is resolved before the day decision it answered is asked again
    // (D81).
    if let Some((slayer, target)) = &today.shot {
        return slayer_step(state, slayer, target);
    }
    // A death or revival since a vote today changes nothing about that vote:
    // it was judged once, at its tally, and the day goes on without a stop
    // (GEN-EXEC-THRESHOLD-CHANGES-MID-DAY).
    match nominations {
        Nominations::NotOpened => phase_control(
            "GEN-NOM-OPEN",
            Prompt::Nomination(NominationPrompt::OpenNominations { day }),
        ),
        Nominations::Open => {
            let all = || state.players.iter();
            phase_control(
                "GEN-NOM-CLOSE",
                Prompt::Nomination(NominationPrompt::NominationsOpen {
                    day,
                    // Only the alive may nominate (GEN-DEATH-CANNOT-NOMINATE),
                    // the player about to die included
                    // (GEN-NOM-ABOUT-TO-DIE-MAY-NOMINATE); anyone may be
                    // nominated; each once a day (GEN-NOM-ONCE-EACH).
                    nominators: all()
                        .filter(|p| p.life == Life::Alive && !today.nominators.contains(&p.id))
                        .map(|p| p.id.clone())
                        .collect(),
                    nominees: all()
                        .filter(|p| !today.nominees.contains(&p.id))
                        .map(|p| p.id.clone())
                        .collect(),
                }),
            )
        }
        Nominations::AwaitingVote => vote_step(state),
        Nominations::Closed => close_step(state, day),
    }
}

/// The vote on the nomination just made (GEN-VOTE-COUNT).
fn vote_step(state: &State) -> TbStep {
    let Some(nominee) = state.today.nominees.last().and_then(|id| state.player(id)) else {
        return unsupported(
            Some("GEN-VOTE-COUNT"),
            "The nominee is not in the game. / 被提名的玩家不在游戏中。",
        );
    };
    if let Some(step) = virgin_step(state, nominee) {
        return step;
    }
    // A Butler is offered like anyone: their limit is their own to keep, and
    // a vote they cast is counted (TB-BUTLER-VOTES-WITH-MASTER,
    // TB-BUTLER-ILLEGAL-VOTE-COUNTED).
    ask(
        DecisionKind::PlayerAction,
        Owner::Storyteller,
        "GEN-VOTE-COUNT",
        Prompt::Vote(VotePrompt::RecordVote {
            nominee: nominee.id.clone(),
            // Every alive player (GEN-VOTE-ALIVE-ANY-NUMBER), the nominee
            // included (GEN-VOTE-NOMINEE-MAY-VOTE), and every dead player
            // with their vote token (GEN-DEATH-ONE-VOTE), in seat order.
            may_vote: state
                .players
                .iter()
                .filter(|p| p.life == Life::Alive || p.vote_token)
                .map(|p| p.id.clone())
                .collect(),
        }),
    )
}

/// The Virgin's first nomination, before any vote on it: a Townsfolk
/// nominator is executed and the day ends
/// (TB-VIRGIN-EXECUTES-TOWNSFOLK-NOMINATOR), anyone else changes nothing
/// (TB-VIRGIN-NON-TOWNSFOLK-NOMINATOR), and the ability is spent either way
/// (TB-VIRGIN-LOSES-ABILITY). `None` once there is no Virgin's ability here.
fn virgin_step(state: &State, nominee: &PlayerState) -> Option<TbStep> {
    // A dead Virgin has no ability (GEN-DEATH-LOSES-ABILITY), and the Drunk
    // who thinks they are the Virgin never had it (TB-DRUNK-IS-THE-DRUNK), so
    // the vote goes on with nothing recorded.
    if !nominee.is("virgin")
        || nominee.life == Life::Dead
        || state.spent_virgins.contains(&nominee.id)
    {
        return None;
    }
    let lost = EventDraft::new(
        Event::Virgin(VirginEvent::VirginLostAbility {
            virgin: nominee.id.clone(),
        }),
        "TB-VIRGIN-LOSES-ABILITY",
    );
    // Poisoned, the ability does nothing, but the first nomination is spent;
    // no registration changes that (D65).
    if nominee.is_poisoned() {
        return Some(Step::Commit(vec![lost]));
    }
    let Some(nominator) = state
        .today
        .nominators
        .last()
        .and_then(|id| state.player(id))
    else {
        return Some(unsupported(
            Some("TB-VIRGIN-EXECUTES-TOWNSFOLK-NOMINATOR"),
            "The nominator is not in the game. / 提名者不在游戏中。",
        ));
    };
    // The Spy may register as a Townsfolk, and is asked (D76); the Recluse
    // never does (D64), and the Drunk is an Outsider.
    let townsfolk = if nominator.is("spy") && may_register_otherwise(nominator) {
        match registered_character(state, &registration_context(nominee, "virgin"), nominator) {
            Ok(character) => is_townsfolk(&character),
            Err(ask) => return Some(Step::Suspend(vec![*ask])),
        }
    } else {
        is_townsfolk(&nominator.character)
    };
    if !townsfolk {
        return Some(Step::Commit(vec![lost]));
    }
    let mut events = vec![EventDraft::new(
        Event::Virgin(VirginEvent::NominatorExecutedByVirgin {
            virgin: nominee.id.clone(),
            nominator: nominator.id.clone(),
        }),
        "TB-VIRGIN-EXECUTES-TOWNSFOLK-NOMINATOR",
    )];
    let (deaths, won) = match died(state, nominator, "GEN-EXEC-KILLS", false) {
        Ok(outcome) => outcome,
        Err(stop) => return Some(stop),
    };
    events.extend(deaths);
    // Nothing follows the win but its announcement (D72).
    if won {
        return Some(Step::Commit(events));
    }
    // Declared at once; no vote, no further nomination and no other execution
    // today, so the day ends (TB-VIRGIN-EXECUTES-TOWNSFOLK-NOMINATOR).
    events.push(EventDraft::new(
        Event::Execution(ExecutionEvent::ExecutionAnnounced {
            player: nominator.id.clone(),
            died: true,
        }),
        "GEN-EXEC-ANNOUNCED",
    ));
    events.push(lost);
    let Phase::Day(day, _) = state.phase else {
        return Some(unsupported(
            Some("TB-VIRGIN-EXECUTES-TOWNSFOLK-NOMINATOR"),
            "The Virgin was nominated outside a day. / 贞洁者在白天以外被提名。",
        ));
    };
    events.push(EventDraft::new(
        Event::Execution(ExecutionEvent::DayEnded { day }),
        "GEN-EXEC-ENDS-DAY",
    ));
    Some(Step::Commit(events))
}

fn alive(state: &State) -> usize {
    state
        .players
        .iter()
        .filter(|p| p.life == Life::Alive)
        .count()
}

/// After nominations close: the execution of the player about to die
/// (GEN-EXEC-AT-CLOSE), or, with none, the signal for the next night.
fn close_step(state: &State, day: u32) -> TbStep {
    let today = &state.today;
    if today.ended || today.executed.is_some() {
        return close_eyes(day + 1);
    }
    let Some((player, _)) = &today.about_to_die else {
        // Nobody is executed; the day ends at the next dusk signal
        // (GEN-EXEC-ENDS-DAY), where the Mayor's win is checked (TB-MAYOR-WIN).
        return close_eyes(day + 1);
    };
    let Some(target) = state.player(player) else {
        return unsupported(
            Some("GEN-EXEC-AT-CLOSE"),
            "The player about to die is not in the game. / 即将被处决的玩家不在游戏中。",
        );
    };
    let mut executed = EventDraft::new(
        Event::Execution(ExecutionEvent::Executed {
            player: target.id.clone(),
        }),
        "GEN-EXEC-AT-CLOSE",
    );
    let dies = target.life == Life::Alive;
    let mut events = Vec::new();
    if dies {
        events.push(executed);
        // A sober and healthy Saint dying by execution loses the game for
        // their team at once (TB-SAINT-EXECUTED-TEAM-LOSES, D72).
        if target.is("saint") && !target.is_poisoned() {
            let mut death = EventDraft::new(
                Event::Death(DeathEvent::Died {
                    player: target.id.clone(),
                }),
                "GEN-EXEC-KILLS",
            );
            death.rules.push(RuleId::new("GEN-DEATH-DIES"));
            let mut win = EventDraft::new(
                Event::GameEnd(GameEndEvent::GameWon {
                    team: match target.alignment {
                        Alignment::Good => Alignment::Evil,
                        Alignment::Evil => Alignment::Good,
                    },
                }),
                "GEN-END-TEAM-WINS",
            );
            win.rules.push(RuleId::new("TB-SAINT-EXECUTED-TEAM-LOSES"));
            events.extend([
                death,
                EventDraft::new(
                    Event::Saint(SaintEvent::SaintTeamLost {
                        saint: target.id.clone(),
                    }),
                    "TB-SAINT-EXECUTED-TEAM-LOSES",
                ),
                win,
            ]);
            return Step::Commit(events);
        }
        let (deaths, won) = match died(state, target, "GEN-EXEC-KILLS", false) {
            Ok(outcome) => outcome,
            Err(stop) => return stop,
        };
        events.extend(deaths);
        // Nothing follows the win but its announcement (D72).
        if won {
            return Step::Commit(events);
        }
    } else {
        // A dead player is executed and does not die again.
        executed.rules.push(RuleId::new("GEN-EXEC-DEAD-PLAYER"));
        events.push(executed);
    }
    events.push(EventDraft::new(
        Event::Execution(ExecutionEvent::ExecutionAnnounced {
            player: target.id.clone(),
            died: dies,
        }),
        "GEN-EXEC-ANNOUNCED",
    ));
    events.push(EventDraft::new(
        Event::Execution(ExecutionEvent::DayEnded { day }),
        "GEN-EXEC-ENDS-DAY",
    ));
    Step::Commit(events)
}

/// The events of a count (GEN-VOTE-COUNT): the tally, the dead voters' spent
/// tokens, then who is about to die (GEN-EXEC-ABOUT-TO-DIE, GEN-EXEC-TIE).
fn tally(
    state: &State,
    nominee: &PlayerId,
    may_vote: &[PlayerId],
    voters: &[PlayerId],
) -> Result<Vec<EventDraft<Event>>, String> {
    for (at, voter) in voters.iter().enumerate() {
        offered(may_vote, voter)?;
        if voters.iter().skip(at + 1).any(|other| other == voter) {
            return Err(String::from(
                "A player is counted twice. / 同一玩家被计票两次。",
            ));
        }
    }
    let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
    let votes = count(voters.len());
    // Half the alive players, rounded up; dead players' votes count toward
    // the total (GEN-EXEC-ABOUT-TO-DIE).
    let needed = count(alive(state)).div_ceil(2);
    let today = &state.today;
    // Counted now, at this tally, even when a death or revival since an
    // earlier vote today makes it differ from that vote's threshold; the
    // earlier vote is not judged again (GEN-EXEC-THRESHOLD-CHANGES-MID-DAY).
    let threshold_changed = today.tallies.iter().any(|(_, then)| *then != needed);
    let counted_at_tally = |mut draft: EventDraft<Event>| {
        if threshold_changed {
            draft
                .rules
                .push(RuleId::new("GEN-EXEC-THRESHOLD-CHANGES-MID-DAY"));
        }
        draft
    };
    let mut events = vec![counted_at_tally(EventDraft::new(
        Event::Vote(VoteEvent::VoteTallied {
            nominee: nominee.clone(),
            voters: voters.to_vec(),
            votes,
            needed,
        }),
        "GEN-VOTE-COUNT",
    ))];
    // The token is removed after the count (GEN-DEATH-ONE-VOTE).
    for voter in voters {
        if state.player(voter).is_some_and(|p| p.life == Life::Dead) {
            events.push(EventDraft::new(
                Event::Death(DeathEvent::VoteTokenRemoved {
                    player: voter.clone(),
                }),
                "GEN-DEATH-ONE-VOTE",
            ));
        }
    }
    let no_longer = |player: &PlayerId, rule: &str| {
        EventDraft::new(
            Event::Execution(ExecutionEvent::NoLongerAboutToDie {
                player: player.clone(),
            }),
            rule,
        )
    };
    // More than every count today, judged at its own threshold or not
    // (GEN-EXEC-ABOUT-TO-DIE, GEN-EXEC-THRESHOLD-CHANGES-MID-DAY).
    if votes >= needed && today.highest.is_none_or(|highest| votes > highest) {
        events.push(counted_at_tally(EventDraft::new(
            Event::Execution(ExecutionEvent::AboutToDie {
                player: nominee.clone(),
                votes,
            }),
            "GEN-EXEC-ABOUT-TO-DIE",
        )));
        if let Some((before, _)) = &today.about_to_die {
            events.push(no_longer(before, "GEN-EXEC-ABOUT-TO-DIE"));
        }
    } else if let Some((before, tied)) = &today.about_to_die
        && votes == *tied
    {
        events.push(no_longer(before, "GEN-EXEC-TIE"));
    }
    Ok(events)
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

fn poisoned(state: &State, player: &PlayerId) -> bool {
    state.player(player).is_some_and(|p| p.is_poisoned())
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
    // After an execution the day has already ended (GEN-EXEC-ENDS-DAY).
    if night > 1 && !state.today.ended {
        events.push(EventDraft::new(
            Event::Execution(ExecutionEvent::DayEnded { day: night - 1 }),
            "GEN-EXEC-ENDS-DAY",
        ));
    }
    events.push(EventDraft::new(
        Event::Phase(PhaseEvent::Dusk { night }),
        "GEN-PHASE-DUSK",
    ));
    // Declared at dusk (TB-MAYOR-WIN), with the Mayor's ability as it stood
    // during the day, before any poisoning ends at this dusk
    // (TB-MAYOR-WIN-SETTLED-BY-DAY); nothing follows the win (D72).
    if night > 1
        && state.today.executed.is_none()
        && alive(state) == 3
        && let Some(mayor) = state
            .players
            .iter()
            .find(|p| p.is("mayor") && p.life == Life::Alive && !p.is_poisoned())
    {
        events.push(EventDraft::new(
            Event::Mayor(MayorEvent::MayorWon {
                mayor: mayor.id.clone(),
            }),
            "TB-MAYOR-WIN",
        ));
        let mut win = EventDraft::new(
            Event::GameEnd(GameEndEvent::GameWon {
                team: mayor.alignment,
            }),
            "GEN-END-TEAM-WINS",
        );
        win.rules.push(RuleId::new("TB-MAYOR-WIN"));
        win.rules.push(RuleId::new("TB-MAYOR-WIN-SETTLED-BY-DAY"));
        events.push(win);
        return events;
    }
    for player in state.players.iter().filter(|p| p.poisoned_by.is_some()) {
        events.push(EventDraft::new(
            Event::Poisoner(PoisonerEvent::PoisonEnded {
                player: player.id.clone(),
                reason: PoisonEndReason::Dusk,
            }),
            "TB-POISONER-ENDS",
        ));
    }
    // Independent of the poisonings ending: a Master exists only for a Butler
    // who was sober and healthy when choosing.
    if let Some((master, butler)) = &state.master {
        events.push(master_ended(master, butler, MasterEndReason::Dusk));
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

/// A public shot, answering whichever day decision is pending (D71, D77,
/// D81): a use of the Slayer's
/// ability by the alive Slayer who has not spent it (TB-SLAYER-CHOICE), whose
/// effect the next step resolves, or else a claim that does nothing
/// (TB-SLAYER-CLAIM-WITHOUT-ABILITY).
fn slayer_shot(
    state: &State,
    player: &PlayerId,
    target: &PlayerId,
) -> Result<Vec<EventDraft<Event>>, String> {
    let (Some(shooter), Some(_)) = (state.player(player), state.player(target)) else {
        return Err(String::from(
            "That player is not in the game. / 该玩家不在游戏中。",
        ));
    };
    // The Drunk who thinks they are the Slayer makes a claim like anyone
    // else, and spends nothing (D77). A dead Slayer has no ability (GEN-DEATH-LOSES-ABILITY), and a spent
    // one cannot use it again (TB-SLAYER-SPENT).
    if shooter.is("slayer") && shooter.life == Life::Alive && !state.spent_slayers.contains(player)
    {
        return Ok(vec![EventDraft::new(
            Event::Slayer(SlayerEvent::SlayerChose {
                slayer: player.clone(),
                target: target.clone(),
            }),
            "TB-SLAYER-CHOICE",
        )]);
    }
    let rule = "TB-SLAYER-CLAIM-WITHOUT-ABILITY";
    Ok(vec![
        EventDraft::new(
            Event::Slayer(SlayerEvent::SlayerClaimWithoutAbility {
                player: player.clone(),
                target: target.clone(),
            }),
            rule,
        ),
        EventDraft::new(Event::Slayer(SlayerEvent::NothingHappened), rule),
    ])
}

/// What the Slayer's shot today does, after the choice (TB-SLAYER-KILLS-DEMON):
/// the chosen player's death if they are, or register as, an alive Demon,
/// announced at once; otherwise "Nothing happens". Then the ability is spent
/// (TB-SLAYER-SPENT), unless the death won the game (D72).
fn slayer_step(state: &State, slayer: &PlayerId, target: &PlayerId) -> TbStep {
    let (Some(slayer), Some(target)) = (state.player(slayer), state.player(target)) else {
        return unsupported(
            Some("TB-SLAYER-KILLS-DEMON"),
            "The Slayer or the chosen player is not in the game. / 猎手或被选择的玩家不在游戏中。",
        );
    };
    let spent = EventDraft::new(
        Event::Slayer(SlayerEvent::SlayerAbilitySpent {
            slayer: slayer.id.clone(),
        }),
        "TB-SLAYER-SPENT",
    );
    let nothing = || {
        EventDraft::new(
            Event::Slayer(SlayerEvent::NothingHappened),
            "TB-SLAYER-KILLS-DEMON",
        )
    };
    // A poisoned Slayer's shot does nothing, and a dead player cannot die
    // again (TB-SLAYER-KILLS-DEMON).
    if slayer.is_poisoned() || target.life == Life::Dead {
        return Step::Commit(vec![nothing(), spent]);
    }
    // A Recluse may register as a Demon, asked first (D76,
    // TB-RECLUSE-REGISTERS-MINION-OR-DEMON); the Spy never registers as one.
    let demon = if target.is("recluse") && may_register_otherwise(target) {
        match registered_character(state, &registration_context(slayer, "slayer"), target) {
            Ok(character) => is_demon(&character),
            Err(ask) => return Step::Suspend(vec![*ask]),
        }
    } else {
        State::is_demon(target)
    };
    if !demon {
        return Step::Commit(vec![nothing(), spent]);
    }
    let (mut events, won) = match died(state, target, "TB-SLAYER-KILLS-DEMON", false) {
        Ok(outcome) => outcome,
        Err(stop) => return stop,
    };
    if won {
        return Step::Commit(events);
    }
    // "declare that the chosen player dies" (TB-SLAYER-KILLS-DEMON).
    events.push(EventDraft::new(
        Event::Death(DeathEvent::DeathAnnounced {
            player: target.id.clone(),
        }),
        "TB-SLAYER-KILLS-DEMON",
    ));
    events.push(spent);
    Step::Commit(events)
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
        NominationPrompt::NominationsOpen {
            day,
            nominators,
            nominees,
        } => match answer {
            Answer::Nomination(NominationAnswer::Nominated { nominator, nominee }) => {
                offered(nominators, nominator)?;
                offered(nominees, nominee)?;
                let mut draft = EventDraft::new(
                    Event::Nomination(NominationEvent::Nominated {
                        nominator: nominator.clone(),
                        nominee: nominee.clone(),
                    }),
                    "GEN-NOM-NOMINATION",
                );
                if nominator == nominee {
                    draft.rules.push(RuleId::new("GEN-NOM-SELF"));
                }
                Ok(vec![draft])
            }
            Answer::Nomination(NominationAnswer::CloseNominations) => {
                one(NominationEvent::NominationsClosed { day: *day })
            }
            Answer::Slayer(_)
            | Answer::Nomination(NominationAnswer::OpenNominations)
            | Answer::Phase(_)
            | Answer::Vote(_)
            | Answer::Poisoner(_)
            | Answer::Empath(_)
            | Answer::Spy(_)
            | Answer::Chef(_)
            | Answer::Investigator(_)
            | Answer::Recluse(_)
            | Answer::Washerwoman(_)
            | Answer::Librarian(_)
            | Answer::Imp(_)
            | Answer::Monk(_)
            | Answer::Butler(_)
            | Answer::Undertaker(_)
            | Answer::Ravenkeeper(_)
            | Answer::Ability(_)
            | Answer::ScarletWoman(_)
            | Answer::Mayor(_)
            | Answer::FortuneTeller(_)
            | Answer::GameEnd(_)
            | Answer::Override(_) => mismatched(),
        },
    }
}

/// The information `event` delivers, one record per player who received it,
/// for the grimoire's view. Mechanical bookkeeping: no rule reads it.
fn told(state: &State, event: &Event) -> Vec<Told> {
    let to = |recipient: &PlayerId, character: &str| Told {
        recipient: recipient.clone(),
        character: CharacterId(String::from(character)),
        phase: state.phase_view(),
        event: event.clone(),
    };
    // Minion and Demon info is for each recipient's own character.
    let own = |recipient: &PlayerId| {
        let character = state
            .player(recipient)
            .map_or("", |p| p.character.0.as_str());
        to(recipient, character)
    };
    match event {
        Event::Phase(PhaseEvent::MinionInfoShown { minions, .. }) => {
            minions.iter().map(own).collect()
        }
        Event::Phase(PhaseEvent::DemonInfoShown { demon, .. }) => vec![own(demon)],
        Event::Phase(
            PhaseEvent::Dusk { .. }
            | PhaseEvent::Dawn { .. }
            | PhaseEvent::NobodyDiedAnnounced { .. },
        ) => Vec::new(),
        Event::Empath(EmpathEvent::EmpathShown { empath, .. }) => vec![to(empath, "empath")],
        Event::Spy(SpyEvent::SpyShownGrimoire { spy, .. }) => vec![to(spy, "spy")],
        Event::Spy(
            SpyEvent::SpyRegisteredAlignment { .. } | SpyEvent::SpyRegisteredCharacter { .. },
        ) => Vec::new(),
        Event::Chef(ChefEvent::ChefShown { chef, .. }) => vec![to(chef, "chef")],
        Event::Chef(ChefEvent::ChefToldBeforehand { .. }) => Vec::new(),
        Event::Investigator(
            InvestigatorEvent::InvestigatorShown { investigator, .. }
            | InvestigatorEvent::InvestigatorShownNoMinions { investigator },
        ) => vec![to(investigator, "investigator")],
        Event::Investigator(InvestigatorEvent::SpyRegisteredMinion { .. }) => Vec::new(),
        Event::Washerwoman(WasherwomanEvent::WasherwomanShown { washerwoman, .. }) => {
            vec![to(washerwoman, "washerwoman")]
        }
        Event::Librarian(
            LibrarianEvent::LibrarianShown { librarian, .. }
            | LibrarianEvent::LibrarianShownZero { librarian },
        ) => vec![to(librarian, "librarian")],
        Event::Imp(ImpEvent::NewImpShown { player }) => vec![to(player, "imp")],
        Event::Imp(ImpEvent::ImpAttacked { .. } | ImpEvent::BecameTheImp { .. }) => Vec::new(),
        Event::Undertaker(
            UndertakerEvent::UndertakerShown { undertaker, .. }
            | UndertakerEvent::UndertakerShownNothing { undertaker },
        ) => vec![to(undertaker, "undertaker")],
        Event::Ravenkeeper(RavenkeeperEvent::RavenkeeperShown { ravenkeeper, .. }) => {
            vec![to(ravenkeeper, "ravenkeeper")]
        }
        Event::Ravenkeeper(RavenkeeperEvent::RavenkeeperChose { .. }) => Vec::new(),
        Event::ScarletWoman(ScarletWomanEvent::ScarletWomanShownDemon { player, demon }) => {
            vec![to(player, &demon.0)]
        }
        Event::ScarletWoman(ScarletWomanEvent::ScarletWomanBecameDemon { .. }) => Vec::new(),
        Event::FortuneTeller(FortuneTellerEvent::FortuneTellerShown { fortune_teller, .. }) => {
            vec![to(fortune_teller, "fortuneteller")]
        }
        Event::FortuneTeller(
            FortuneTellerEvent::RedHerringChosen { .. }
            | FortuneTellerEvent::RedHerringEnded { .. }
            | FortuneTellerEvent::NoRedHerringLeft { .. }
            | FortuneTellerEvent::FortuneTellerChose { .. },
        ) => Vec::new(),
        Event::Nomination(_)
        | Event::Vote(_)
        | Event::Execution(_)
        | Event::Death(_)
        | Event::Poisoner(_)
        | Event::Recluse(_)
        | Event::Monk(_)
        | Event::Ability(_)
        | Event::Butler(_)
        | Event::Saint(_)
        | Event::Virgin(_)
        | Event::Slayer(_)
        | Event::Mayor(_)
        | Event::GameEnd(_) => Vec::new(),
        Event::Override(OverrideEvent::ChangeShown {
            player, character, ..
        }) => vec![to(player, &character.0)],
        Event::Override(
            OverrideEvent::CharacterOverridden { .. }
            | OverrideEvent::AlignmentOverridden { .. }
            | OverrideEvent::Revived { .. }
            | OverrideEvent::PoisonOverridden { .. }
            | OverrideEvent::ProtectionOverridden { .. }
            | OverrideEvent::Ruled { .. },
        ) => Vec::new(),
    }
}

/// The change an override makes, citing no rule (D93).
fn changed(event: OverrideEvent) -> EventDraft<Event> {
    EventDraft {
        event: Event::Override(event),
        rules: Vec::new(),
        caused_by: None,
    }
}

/// Characters whose ability works only on the first night, each an ability
/// that gains information (zh-wiki-night-order, 信息类角色行动开始). A
/// player made one of them acts as [`gained_first_night_ability`] says.
const FIRST_NIGHT_ONLY: [&str; 4] = ["washerwoman", "librarian", "investigator", "chef"];

/// When a first-night ability gained by override acts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GainedFirstNightAbility {
    /// At the character's own place on night 1
    /// (GEN-ABILITY-NEW-CHARACTER-FIRST-NIGHT-ORDER, D74, D100).
    AtItsPlace,
    /// At 信息类角色行动开始 on this night
    /// (GEN-ABILITY-NEW-CHARACTER-INFORMATION-PLACE).
    AtInformationPlace(u32),
    /// Never (GEN-ABILITY-NEW-CHARACTER-FIRST-NIGHT-LATE).
    Lapses,
}

/// When the ability of a player made `character`, or the Drunk thinking they
/// are `thinks`, acts, if it works only on the first night
/// (GEN-ABILITY-NEW-CHARACTER-FIRST-NIGHT,
/// D-rule-first-night-ability-at-information-place): before night 1, or during
/// night 1 before the night has passed its place (D100), at its place on night
/// 1; by day, at 信息类角色行动开始 on the night that follows; during a later
/// night, there that night, unless the night has passed it; otherwise never.
/// Read from the state before the change, as the override was validated.
fn gained_first_night_ability(
    state: &State,
    character: &CharacterId,
    thinks: Option<&CharacterId>,
) -> Option<GainedFirstNightAbility> {
    let wakes_as = thinks.unwrap_or(character);
    if !FIRST_NIGHT_ONLY.contains(&wakes_as.0.as_str()) {
        return None;
    }
    Some(match state.phase {
        Phase::Start => GainedFirstNightAbility::AtItsPlace,
        Phase::Night(1) => {
            if place_passed(state, &FIRST_NIGHT, &wakes_as.0) {
                GainedFirstNightAbility::Lapses
            } else {
                GainedFirstNightAbility::AtItsPlace
            }
        }
        Phase::Day(day, _) => GainedFirstNightAbility::AtInformationPlace(day.saturating_add(1)),
        Phase::Night(night) => {
            if information_place_passed(state) {
                GainedFirstNightAbility::Lapses
            } else {
                GainedFirstNightAbility::AtInformationPlace(night)
            }
        }
    })
}

/// Whether a player made `new` would act at its place on night 1: before
/// night 1, or during night 1 before the night has passed that place (D100).
/// Read for the Fortune Teller only: once night 1 has begun, a new Fortune
/// Teller's Red Herring has no rule (GEN-OVERRIDE-SET-CHARACTER).
fn first_night_place_ahead(state: &State, new: &CharacterId) -> bool {
    match state.phase {
        Phase::Start => true,
        Phase::Night(1) => new.0 != "fortuneteller" && !place_passed(state, &FIRST_NIGHT, &new.0),
        Phase::Night(_) | Phase::Day(..) => false,
    }
}

/// GEN-ST-KEEP-RULING (D-arch-storyteller-rulings-recorded): the Storyteller's
/// ruling, recorded only while the engine is stopped on `rule`, as one event
/// citing no rule that changes nothing else; the engine stops again on the
/// same gap. The caller has already refused it after a win.
fn record_ruling(
    state: &State,
    status: Status,
    rule: &str,
    question: &str,
    ruling: &str,
) -> Result<Vec<EventDraft<Event>>, String> {
    let stopped_on = match (status, Tb::step(state)) {
        (Status::Blocked, Step::Unsupported { rule: Some(at), .. }) => Some(at),
        (
            Status::Blocked,
            Step::Unsupported { rule: None, .. }
            | Step::Commit(_)
            | Step::Suspend(_)
            | Step::Terminal(_),
        )
        | (Status::Suspended | Status::Terminal, _) => None,
    };
    if stopped_on.as_ref().is_none_or(|at| at.as_str() != rule) {
        return Err(alloc::format!(
            "A ruling is recorded only while the engine is stopped on the rule it names, and it is not stopped on {rule} (GEN-ST-KEEP-RULING). / 只有在引擎于所指规则处中止时才能记录裁定，而引擎并未中止于 {rule}（GEN-ST-KEEP-RULING）。"
        ));
    }
    if question.trim().is_empty() || ruling.trim().is_empty() {
        return Err(String::from(
            "A ruling needs both its question and the ruling (GEN-ST-KEEP-RULING). / 裁定需要同时给出问题与裁定内容（GEN-ST-KEEP-RULING）。",
        ));
    }
    Ok(vec![changed(OverrideEvent::Ruled {
        rule: String::from(rule),
        question: String::from(question),
        ruling: String::from(ruling),
    })])
}

/// The events of a manual override (GEN-OVERRIDE-*, D93): the change, then
/// what the rules require of the changed state; or why it is refused.
fn overridden(
    state: &State,
    status: Status,
    change: &Change,
) -> Result<Vec<EventDraft<Event>>, String> {
    let refuse = |message: &str| Err(String::from(message));
    if state.won.is_some() {
        return refuse(
            "A team has won and the game has ended; go back to before the win to change it (GEN-OVERRIDE-ACT). / 已有阵营获胜，游戏已结束；如需更改，请回到获胜之前（GEN-OVERRIDE-ACT）。",
        );
    }
    let id = match change {
        Change::SetCharacter { player, .. }
        | Change::SetAlignment { player, .. }
        | Change::SetLife { player, .. }
        | Change::SetPoisoned { player, .. }
        | Change::SetProtected { player, .. } => player,
        // A ruling names no player (GEN-ST-KEEP-RULING).
        Change::RecordRuling {
            rule,
            question,
            ruling,
        } => return record_ruling(state, status, rule, question, ruling),
    };
    let Some(player) = state.player(id) else {
        return Err(alloc::format!(
            "{id} is not a player of the game (GEN-OVERRIDE-ACT). / {id} 不是本局玩家（GEN-OVERRIDE-ACT）。"
        ));
    };
    let nothing = || {
        refuse(
            "The override changes nothing (GEN-OVERRIDE-ACT). / 此覆盖没有改变任何内容（GEN-OVERRIDE-ACT）。",
        )
    };
    match change {
        Change::SetCharacter {
            character, thinks, ..
        } => override_character(state, player, character, thinks.as_ref()),
        Change::SetAlignment { alignment, .. } => {
            if player.alignment == *alignment {
                return nothing();
            }
            let mut events = vec![changed(OverrideEvent::AlignmentOverridden {
                player: id.clone(),
                from: player.alignment,
                to: *alignment,
            })];
            // A Red Herring who turns evil is one no longer, at once
            // (TB-FORTUNETELLER-RED-HERRING-TURNS-EVIL).
            if *alignment == Alignment::Evil {
                for (fortune_teller, _) in state.red_herrings.iter().filter(|(_, h)| *h == id) {
                    events.push(EventDraft::new(
                        Event::FortuneTeller(FortuneTellerEvent::RedHerringEnded {
                            fortune_teller: fortune_teller.clone(),
                            player: id.clone(),
                            reason: RedHerringEndReason::TurnedEvil,
                        }),
                        "TB-FORTUNETELLER-RED-HERRING-TURNS-EVIL",
                    ));
                }
            }
            Ok(events)
        }
        Change::SetLife {
            life: Life::Dead, ..
        } => {
            if player.life == Life::Dead {
                return nothing();
            }
            // A real death: what follows any death follows, citing its rules.
            let (mut events, _) = died(state, player, "GEN-OVERRIDE-SET-LIFE", false)
                .map_err(|stop| match stop {
                    Step::Unsupported { message, .. } => message,
                    Step::Commit(_) | Step::Suspend(_) | Step::Terminal(_) => String::from(
                        "This death cannot be resolved here. Storyteller, decide. / 此次死亡无法在此结算。请说书人裁定。",
                    ),
                })?;
            let takes_over = events.iter().any(|e| {
                matches!(
                    e.event,
                    Event::ScarletWoman(ScarletWomanEvent::ScarletWomanBecameDemon { .. })
                )
            });
            if takes_over && matches!(state.phase, Phase::Night(_)) {
                return refuse(
                    "The Scarlet Woman would become the Demon during a night; when she is told and whether she acts that night are settled only for the Imp killing themself (TB-SCARLETWOMAN-IMP-KILLS-SELF), not for this death. Storyteller, decide. / 红唇女郎将在夜晚成为恶魔；她何时得知以及当晚是否行动，只对小恶魔自杀的情况有规定（TB-SCARLETWOMAN-IMP-KILLS-SELF），此次死亡没有。请说书人裁定。",
                );
            }
            // The death itself is the change: it cites the override alone.
            if let Some(death) = events.first_mut() {
                death.rules.clear();
            }
            Ok(events)
        }
        Change::SetLife {
            life: Life::Alive, ..
        } => {
            if player.life == Life::Alive {
                return nothing();
            }
            if matches!(state.phase, Phase::Night(_)) {
                return refuse(
                    "A player alive again during a night is announced at dawn (GEN-PHASE-DAWN-ANNOUNCE), which is not implemented; revive them by day. / 夜晚复活的玩家应在黎明时公布（GEN-PHASE-DAWN-ANNOUNCE），此功能尚未实现；请在白天复活。",
                );
            }
            Ok(vec![changed(OverrideEvent::Revived { player: id.clone() })])
        }
        Change::SetPoisoned { poisoned, .. } => {
            let unchanged = if *poisoned {
                player.poisoned_by_override
            } else {
                !player.is_poisoned()
            };
            if unchanged {
                return nothing();
            }
            Ok(vec![changed(OverrideEvent::PoisonOverridden {
                player: id.clone(),
                poisoned: *poisoned,
            })])
        }
        Change::SetProtected { protected, .. } => {
            let unchanged = if *protected {
                player.protected_by_override
            } else {
                !player.is_protected()
            };
            if unchanged {
                return nothing();
            }
            Ok(vec![changed(OverrideEvent::ProtectionOverridden {
                player: id.clone(),
                protected: *protected,
            })])
        }
        Change::RecordRuling {
            rule,
            question,
            ruling,
        } => record_ruling(state, status, rule, question, ruling),
    }
}

/// GEN-OVERRIDE-SET-CHARACTER: the change; then good's win if no Demon is left
/// alive, after which nothing follows (GEN-END-GOOD-WINS, D72); else the old
/// ability's effects ending as it leaves play (GEN-ABILITY-NEW-CHARACTER), in
/// the order a death ends them (D68).
fn override_character(
    state: &State,
    player: &PlayerState,
    character: &CharacterId,
    thinks: Option<&CharacterId>,
) -> Result<Vec<EventDraft<Event>>, String> {
    let refuse = |message: String| Err(message);
    let id = &player.id;
    let name = &character.0;
    // A game is contained within its script (D84).
    if !State::script_character_ids().contains(character) {
        return refuse(alloc::format!(
            "{name} is not a Trouble Brewing character this engine runs (D84). / {name} 不是本引擎可运行的暗流涌动角色（D84）。"
        ));
    }
    match (character.0 == "drunk", thinks) {
        (true, None) => {
            return refuse(String::from(
                "The Townsfolk the Drunk thinks they are must be given (TB-DRUNK-SETUP). / 需要给出酒鬼以为自己是的镇民（TB-DRUNK-SETUP）。",
            ));
        }
        (false, Some(_)) => {
            return refuse(String::from(
                "Only the Drunk thinks they are another character (TB-DRUNK-SETUP). / 只有酒鬼会以为自己是另一个角色（TB-DRUNK-SETUP）。",
            ));
        }
        (true, Some(townsfolk)) => {
            let taken = state
                .players
                .iter()
                .any(|p| &p.id != id && &p.character == townsfolk);
            if !is_townsfolk(townsfolk) || taken {
                return refuse(alloc::format!(
                    "{} is not a Townsfolk of the script that no other player is (TB-DRUNK-SETUP, TB-DRUNK-TOWNSFOLK-ALSO-IN-PLAY). / {} 不是本剧本中其他玩家都不是的镇民（TB-DRUNK-SETUP、TB-DRUNK-TOWNSFOLK-ALSO-IN-PLAY）。",
                    townsfolk.0,
                    townsfolk.0
                ));
            }
        }
        (false, None) => {}
    }
    // Only the actual Fortune Teller: the Drunk thinking they are one has no
    // Red Herring (TB-FORTUNETELLER-DRUNK-NO-RED-HERRING), so is accepted at
    // any time (D-rule-drunk-may-think-fortune-teller).
    if character.0 == "fortuneteller" && !first_night_place_ahead(state, character) {
        return refuse(String::from(
            "Becoming the Fortune Teller once night 1 has begun is not implemented: a new Fortune Teller's Red Herring has no rule (TB-FORTUNETELLER-RED-HERRING-SETUP is a setup step). Storyteller, decide. / 第一夜开始后成为占卜师尚未实现：新占卜师的干扰项没有规则（TB-FORTUNETELLER-RED-HERRING-SETUP 是开局步骤）。请说书人裁定。",
        ));
    }
    let thinks = thinks.cloned();
    if &player.character == character && player.thinks.as_ref().map(|p| &p.0) == thinks.as_ref() {
        return refuse(String::from(
            "The override changes nothing (GEN-OVERRIDE-ACT). / 此覆盖没有改变任何内容（GEN-OVERRIDE-ACT）。",
        ));
    }
    let mut events = vec![changed(OverrideEvent::CharacterOverridden {
        player: id.clone(),
        from: player.character.clone(),
        to: character.clone(),
        thinks,
    })];
    // Good wins once no alive player's actual character is a Demon
    // (GEN-END-GOOD-WINS, GEN-END-EVERY-DEMON).
    let demon_alive = state.players.iter().any(|p| {
        p.life == Life::Alive
            && if &p.id == id {
                is_demon(character)
            } else {
                State::is_demon(p)
            }
    });
    if !demon_alive {
        let mut win = EventDraft::new(
            Event::GameEnd(GameEndEvent::GameWon {
                team: Alignment::Good,
            }),
            "GEN-END-TEAM-WINS",
        );
        win.rules.push(RuleId::new("GEN-END-GOOD-WINS"));
        events.push(win);
        return Ok(events);
    }
    // With only two alive and a living Demon, evil wins (GEN-END-EVIL-WINS),
    // as when a Minion becomes the Imp at two alive (D97); nothing else
    // follows the win (D72). The override changes nobody's life, so this is
    // reached only while the game is still running with two alive: an Imp's
    // death whose new Imp is still to be chosen (TB-IMP-SELF-KILL).
    if alive(state) == 2 {
        let mut win = EventDraft::new(
            Event::GameEnd(GameEndEvent::GameWon {
                team: Alignment::Evil,
            }),
            "GEN-END-TEAM-WINS",
        );
        win.rules.push(RuleId::new("GEN-END-EVIL-WINS"));
        events.push(win);
        return Ok(events);
    }
    if &player.character == character {
        return Ok(events);
    }
    for protected in state
        .players
        .iter()
        .filter(|p| p.protected_by.as_ref() == Some(id))
    {
        events.push(EventDraft::new(
            Event::Monk(MonkEvent::ProtectionEnded {
                player: protected.id.clone(),
                reason: ProtectionEndReason::MonkLeftPlay,
            }),
            "TB-MONK-ENDS",
        ));
    }
    for poisoned in state
        .players
        .iter()
        .filter(|p| p.poisoned_by.as_ref() == Some(id))
    {
        events.push(EventDraft::new(
            Event::Poisoner(PoisonerEvent::PoisonEnded {
                player: poisoned.id.clone(),
                reason: PoisonEndReason::PoisonerLeftPlay,
            }),
            "TB-POISONER-ENDS",
        ));
    }
    if let Some((master, butler)) = &state.master
        && butler == id
    {
        events.push(master_ended(
            master,
            butler,
            MasterEndReason::ButlerLeftPlay,
        ));
    }
    if let Some(red_herring) = state.red_herrings.get(id) {
        events.push(EventDraft::new(
            Event::FortuneTeller(FortuneTellerEvent::RedHerringEnded {
                fortune_teller: id.clone(),
                player: red_herring.clone(),
                reason: RedHerringEndReason::FortuneTellerLeftPlay,
            }),
            "TB-FORTUNETELLER-RED-HERRING-ENDS",
        ));
    }
    Ok(events)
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
        let told = told(state, &entry.event);
        state.told.extend(told);
        match &entry.event {
            Event::Phase(PhaseEvent::Dusk { night }) => {
                state.phase = Phase::Night(*night);
                state.choices.clear();
                state.acted.clear();
                state.registrations.clear();
                state.minion_registrations.clear();
                state.character_registrations.clear();
                state.attack = None;
                state.new_imp = None;
                state.mayor_substitute = None;
                state.died_tonight.clear();
                state.death_triggers.clear();
                state.fortune_teller_choices.clear();
                state.information_order.clear();
            }
            Event::FortuneTeller(FortuneTellerEvent::RedHerringChosen {
                fortune_teller,
                player,
            }) => {
                state
                    .red_herrings
                    .insert(fortune_teller.clone(), player.clone());
                state
                    .red_herrings_to_rechoose
                    .retain(|(f, _)| f != fortune_teller);
            }
            Event::FortuneTeller(FortuneTellerEvent::RedHerringEnded {
                fortune_teller,
                player,
                reason,
            }) => {
                state.red_herrings.remove(fortune_teller);
                // Only a Red Herring who turned evil is replaced
                // (TB-FORTUNETELLER-RED-HERRING-TURNS-EVIL); one ended with
                // the Fortune Teller is not (TB-FORTUNETELLER-RED-HERRING-ENDS).
                state
                    .red_herrings_to_rechoose
                    .retain(|(f, _)| f != fortune_teller);
                if *reason == RedHerringEndReason::TurnedEvil {
                    state
                        .red_herrings_to_rechoose
                        .push((fortune_teller.clone(), player.clone()));
                }
            }
            // No new Red Herring is asked for once none is left
            // (TB-FORTUNETELLER-RED-HERRING-RECHOICE-OPTIONS).
            Event::FortuneTeller(FortuneTellerEvent::NoRedHerringLeft { fortune_teller }) => {
                state
                    .red_herrings_to_rechoose
                    .retain(|(f, _)| f != fortune_teller);
            }
            Event::FortuneTeller(FortuneTellerEvent::FortuneTellerChose {
                fortune_teller,
                players,
            }) => {
                state
                    .fortune_teller_choices
                    .insert(fortune_teller.clone(), players.clone());
            }
            Event::FortuneTeller(FortuneTellerEvent::FortuneTellerShown {
                fortune_teller, ..
            }) => {
                state.acted.insert(fortune_teller.clone());
            }
            Event::Phase(PhaseEvent::Dawn { night }) => {
                state.phase = Phase::Day(*night, Nominations::NotOpened);
                state.today = Today::default();
            }
            Event::Phase(PhaseEvent::MinionInfoShown { .. }) => state.minion_info_shown = true,
            Event::Phase(PhaseEvent::DemonInfoShown { .. }) => state.demon_info_shown = true,
            // An announcement changes nothing the engine tracks.
            Event::Phase(PhaseEvent::NobodyDiedAnnounced { .. }) => {}
            Event::Nomination(NominationEvent::NominationsOpened { day }) => {
                state.phase = Phase::Day(*day, Nominations::Open);
            }
            Event::Nomination(NominationEvent::Nominated { nominator, nominee }) => {
                if let Phase::Day(day, _) = state.phase {
                    state.phase = Phase::Day(day, Nominations::AwaitingVote);
                }
                state.today.nominators.push(nominator.clone());
                state.today.nominees.push(nominee.clone());
            }
            Event::Vote(VoteEvent::VoteTallied { votes, needed, .. }) => {
                state.today.tallies.push((*votes, *needed));
                if let Phase::Day(day, _) = state.phase {
                    state.phase = Phase::Day(day, Nominations::Open);
                }
                state.today.highest = Some(state.today.highest.map_or(*votes, |h| h.max(*votes)));
            }
            Event::Nomination(NominationEvent::NominationsClosed { day }) => {
                state.phase = Phase::Day(*day, Nominations::Closed);
            }
            Event::Execution(ExecutionEvent::DayEnded { .. }) => state.today.ended = true,
            Event::Execution(ExecutionEvent::AboutToDie { player, votes }) => {
                state.today.about_to_die = Some((player.clone(), *votes));
            }
            Event::Execution(ExecutionEvent::NoLongerAboutToDie { player }) => {
                if state
                    .today
                    .about_to_die
                    .as_ref()
                    .is_some_and(|(about, _)| about == player)
                {
                    state.today.about_to_die = None;
                }
            }
            Event::Execution(ExecutionEvent::Executed { player }) => {
                state.today.executed = Some(player.clone());
            }
            Event::Death(DeathEvent::Died { player }) => {
                if let Some(dead) = state.player_mut(player) {
                    dead.life = Life::Dead;
                    dead.vote_token = true;
                }
                match state.phase {
                    Phase::Night(_) => state.died_tonight.push(player.clone()),
                    Phase::Day(..) if state.today.executed.as_ref() == Some(player) => {
                        state.today.died_by_execution = Some(player.clone());
                    }
                    Phase::Day(..) | Phase::Start => {}
                }
            }
            Event::Imp(ImpEvent::ImpAttacked { imp, target }) => {
                state.attack = Some((imp.clone(), target.clone()));
            }
            Event::Imp(ImpEvent::BecameTheImp { player }) => {
                if let Some(new) = state.player_mut(player) {
                    new.character = CharacterId(String::from("imp"));
                }
                state.new_imp = Some((player.clone(), false));
            }
            Event::Imp(ImpEvent::NewImpShown { .. }) => {
                if let Some((_, shown)) = state.new_imp.as_mut() {
                    *shown = true;
                }
            }
            Event::ScarletWoman(ScarletWomanEvent::ScarletWomanBecameDemon {
                scarlet_woman,
                demon,
            }) => {
                if let Some(new) = state.player_mut(scarlet_woman) {
                    new.character = demon.clone();
                }
                // At night she became the Imp the Imp's rule chose, and is
                // shown it under that rule (TB-SCARLETWOMAN-IMP-KILLS-SELF);
                // by day she is told that night (TB-SCARLETWOMAN-TOLD-NEW-DEMON).
                if let Phase::Night(_) = state.phase {
                    state.new_imp = Some((scarlet_woman.clone(), false));
                } else {
                    state.scarlet_woman_to_tell = Some(scarlet_woman.clone());
                }
            }
            Event::ScarletWoman(ScarletWomanEvent::ScarletWomanShownDemon { .. }) => {
                state.scarlet_woman_to_tell = None;
            }
            Event::Monk(MonkEvent::MonkChose { monk, target }) => {
                // A drunk or poisoned Monk's ability is wasted, that whole
                // night (TB-MONK-MALFUNCTION): nothing is left to resolve.
                let wasted = state
                    .player(monk)
                    .is_some_and(|p| p.is("drunk") || p.is_poisoned());
                state.choices.push(Choice {
                    chooser: monk.clone(),
                    target: target.clone(),
                    resolved: wasted,
                });
            }
            Event::Ravenkeeper(RavenkeeperEvent::RavenkeeperChose {
                ravenkeeper,
                target,
            }) => {
                state.choices.push(Choice {
                    chooser: ravenkeeper.clone(),
                    target: target.clone(),
                    resolved: false,
                });
            }
            Event::Ability(AbilityEvent::DeathTriggerTimingChosen { player, timing, .. }) => {
                state.death_triggers.push((player.clone(), *timing));
            }
            Event::Ability(AbilityEvent::InformationAbilitiesOrdered { order, .. }) => {
                state.information_order = order.clone();
            }
            Event::Monk(MonkEvent::ProtectedByMonk { player, monk }) => {
                if let Some(target) = state.player_mut(player) {
                    target.protected_by = Some(monk.clone());
                }
                for choice in state.choices.iter_mut() {
                    if &choice.chooser == monk {
                        choice.resolved = true;
                    }
                }
            }
            Event::Monk(MonkEvent::ProtectionEnded { player, .. }) => {
                if let Some(target) = state.player_mut(player) {
                    target.protected_by = None;
                }
            }
            Event::Butler(ButlerEvent::ButlerChose { butler, .. }) => {
                state.acted.insert(butler.clone());
            }
            Event::Butler(ButlerEvent::MasterChosen { master, butler }) => {
                state.master = Some((master.clone(), butler.clone()));
            }
            Event::Butler(ButlerEvent::MasterEnded { .. }) => state.master = None,
            // The win that follows is its own event.
            Event::Saint(SaintEvent::SaintTeamLost { .. }) => {}
            // An execution like any other, so the Undertaker learns of it
            // (TB-UNDERTAKER-LEARNS).
            Event::Virgin(VirginEvent::NominatorExecutedByVirgin { nominator, .. }) => {
                if let Phase::Day(day, _) = state.phase {
                    state.phase = Phase::Day(day, Nominations::Closed);
                }
                state.today.executed = Some(nominator.clone());
            }
            Event::Virgin(VirginEvent::VirginLostAbility { virgin }) => {
                state.spent_virgins.insert(virgin.clone());
            }
            Event::Slayer(SlayerEvent::SlayerChose { slayer, target }) => {
                state.today.shot = Some((slayer.clone(), target.clone()));
            }
            Event::Slayer(SlayerEvent::SlayerAbilitySpent { slayer }) => {
                state.today.shot = None;
                state.spent_slayers.insert(slayer.clone());
            }
            // A claim and "Nothing happens" change nothing the engine tracks.
            Event::Slayer(
                SlayerEvent::SlayerClaimWithoutAbility { .. } | SlayerEvent::NothingHappened,
            ) => {}
            Event::Mayor(MayorEvent::MayorDeathRedirected { substitute, .. }) => {
                state.mayor_substitute = Some(substitute.clone());
            }
            // The win that follows is its own event.
            Event::Mayor(MayorEvent::MayorWon { .. }) => {}
            Event::Override(OverrideEvent::CharacterOverridden {
                player, to, thinks, ..
            }) if entry
                .rules
                .iter()
                .any(|rule| rule.0 == "TB-DRUNK-SELF-SHOWN-OTHER-TOWNSFOLK") =>
            {
                // Not an override: the Drunk was shown, for themself, another
                // Townsfolk. Only what they think they are changes; what they
                // did tonight stands, and the token shown was the telling, so
                // no ShowChange is queued (TB-DRUNK-SELF-SHOWN-OTHER-TOWNSFOLK).
                if let Some(changed) = state.player_mut(player) {
                    changed.character = to.clone();
                    changed.thinks = thinks.clone().map(PerceivedCharacter);
                }
            }
            Event::Override(OverrideEvent::CharacterOverridden {
                player, to, thinks, ..
            }) => {
                // Decided before the change, as the override was validated
                // (GEN-ABILITY-NEW-CHARACTER-FIRST-NIGHT-LATE,
                // GEN-ABILITY-NEW-CHARACTER-INFORMATION-PLACE).
                state.first_night_ability_lapsed.remove(player);
                state.information_place_due.remove(player);
                match gained_first_night_ability(state, to, thinks.as_ref()) {
                    Some(GainedFirstNightAbility::Lapses) => {
                        state.first_night_ability_lapsed.insert(player.clone());
                    }
                    Some(GainedFirstNightAbility::AtInformationPlace(night)) => {
                        state.information_place_due.insert(player.clone(), night);
                    }
                    Some(GainedFirstNightAbility::AtItsPlace) | None => {}
                }
                if let Some(changed) = state.player_mut(player) {
                    changed.character = to.clone();
                    changed.thinks = thinks.clone().map(PerceivedCharacter);
                }
                // The new character's once-per-game ability is not spent
                // (GEN-ABILITY-NEW-CHARACTER).
                state.spent_virgins.remove(player);
                state.spent_slayers.remove(player);
                // What they did tonight as their old character does not stand
                // for the new one, which acts at its own place (D74).
                state.acted.remove(player);
                state.queue_change_to_show(player);
            }
            Event::Override(OverrideEvent::AlignmentOverridden { player, to, .. }) => {
                if let Some(changed) = state.player_mut(player) {
                    changed.alignment = *to;
                }
                state.queue_change_to_show(player);
            }
            Event::Override(OverrideEvent::Revived { player }) => {
                if let Some(revived) = state.player_mut(player) {
                    revived.life = Life::Alive;
                }
            }
            Event::Override(OverrideEvent::PoisonOverridden { player, poisoned }) => {
                if let Some(changed) = state.player_mut(player) {
                    changed.poisoned_by_override = *poisoned;
                    if !*poisoned {
                        changed.poisoned_by = None;
                    }
                }
            }
            Event::Override(OverrideEvent::ProtectionOverridden { player, protected }) => {
                if let Some(changed) = state.player_mut(player) {
                    changed.protected_by_override = *protected;
                    if !*protected {
                        changed.protected_by = None;
                    }
                }
            }
            Event::Override(OverrideEvent::ChangeShown { player, .. }) => {
                state.changes_to_show.retain(|p| p != player);
            }
            Event::Override(OverrideEvent::Ruled {
                rule,
                question,
                ruling,
            }) => state.rulings.push(Ruling {
                rule: rule.clone(),
                question: question.clone(),
                ruling: ruling.clone(),
            }),
            Event::GameEnd(GameEndEvent::GameWon { team }) => state.won = Some(*team),
            Event::GameEnd(GameEndEvent::WinAnnounced { .. }) => state.win_announced = true,
            Event::Death(DeathEvent::VoteTokenRemoved { player }) => {
                if let Some(dead) = state.player_mut(player) {
                    dead.vote_token = false;
                }
            }
            // Announcements change nothing the engine tracks.
            Event::Execution(ExecutionEvent::ExecutionAnnounced { .. })
            | Event::Death(DeathEvent::DeathAnnounced { .. }) => {}
            Event::Poisoner(PoisonerEvent::PoisonerChose { poisoner, target }) => {
                // A poisoned Poisoner's choice is wasted for its whole
                // duration, even if they are healthy again before dusk
                // (TB-POISONER-MALFUNCTION): nothing is left to resolve.
                let wasted = state.player(poisoner).is_some_and(|p| p.is_poisoned());
                state.choices.push(Choice {
                    chooser: poisoner.clone(),
                    target: target.clone(),
                    resolved: wasted,
                });
            }
            Event::Poisoner(PoisonerEvent::PoisonedByPoisoner { player, poisoner }) => {
                if let Some(target) = state.player_mut(player) {
                    target.poisoned_by = Some(poisoner.clone());
                }
                for choice in state.choices.iter_mut() {
                    if &choice.chooser == poisoner {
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
            | Event::Spy(SpyEvent::SpyShownGrimoire { spy: player, .. })
            | Event::Chef(ChefEvent::ChefShown { chef: player, .. })
            | Event::Investigator(
                InvestigatorEvent::InvestigatorShown {
                    investigator: player,
                    ..
                }
                | InvestigatorEvent::InvestigatorShownNoMinions {
                    investigator: player,
                },
            )
            | Event::Washerwoman(WasherwomanEvent::WasherwomanShown {
                washerwoman: player,
                ..
            })
            | Event::Librarian(
                LibrarianEvent::LibrarianShown {
                    librarian: player, ..
                }
                | LibrarianEvent::LibrarianShownZero { librarian: player },
            )
            | Event::Undertaker(
                UndertakerEvent::UndertakerShown {
                    undertaker: player, ..
                }
                | UndertakerEvent::UndertakerShownNothing { undertaker: player },
            )
            | Event::Ravenkeeper(RavenkeeperEvent::RavenkeeperShown {
                ravenkeeper: player,
                ..
            }) => {
                state.acted.insert(player.clone());
            }
            Event::Spy(SpyEvent::SpyRegisteredAlignment {
                spy: player,
                context,
                alignment,
            })
            | Event::Recluse(RecluseEvent::RecluseRegisteredAlignment {
                recluse: player,
                context,
                alignment,
            }) => {
                state
                    .registrations
                    .push((player.clone(), context.clone(), *alignment));
            }
            Event::Investigator(InvestigatorEvent::SpyRegisteredMinion {
                spy,
                context,
                registered,
            }) => {
                state
                    .minion_registrations
                    .push((spy.clone(), context.clone(), *registered));
            }
            Event::Chef(ChefEvent::ChefToldBeforehand { chef, told }) => {
                state.told_beforehand.insert(chef.clone(), *told);
            }
            Event::Spy(SpyEvent::SpyRegisteredCharacter {
                spy: player,
                context,
                character,
            })
            | Event::Recluse(RecluseEvent::RecluseRegisteredCharacter {
                recluse: player,
                context,
                character,
            }) => {
                state.character_registrations.push((
                    player.clone(),
                    context.clone(),
                    character.clone(),
                ));
            }
        }
    }

    fn step(state: &State) -> TbStep {
        // Once a team has won, nothing follows but the announcement
        // (GEN-END-TEAM-WINS, GEN-END-PENDING-AT-WIN, D72).
        if let Some(team) = state.won {
            return if state.win_announced {
                Step::Terminal(Outcome::Won { team })
            } else {
                ask(
                    DecisionKind::DeliveryConfirmation,
                    Owner::Storyteller,
                    "GEN-END-TEAM-WINS",
                    Prompt::GameEnd(GameEndPrompt::AnnounceWin { team }),
                )
            };
        }
        // A player whose character or alignment an override changed learns it
        // at the earliest opportunity, before anything else is asked
        // (GEN-ALIGN-LEARNS-CHANGE, GEN-OVERRIDE-SET-CHARACTER,
        // GEN-OVERRIDE-SET-ALIGNMENT).
        if let Some(player) = state
            .changes_to_show
            .first()
            .and_then(|id| state.player(id))
        {
            return ask(
                DecisionKind::DeliveryConfirmation,
                Owner::Storyteller,
                "GEN-ALIGN-LEARNS-CHANGE",
                Prompt::Override(OverridePrompt::ShowChange {
                    player: player.id.clone(),
                    character: CharacterId(String::from(player.wakes_as())),
                    alignment: player.alignment,
                }),
            );
        }
        // Then a new Red Herring for one who turned evil
        // (TB-FORTUNETELLER-RED-HERRING-TURNS-EVIL).
        if let Some((fortune_teller, former)) = state.red_herrings_to_rechoose.first() {
            return red_herring_rechoice(state, fortune_teller, former);
        }
        match state.phase {
            // The game begins with night 1, at its dusk (GEN-PHASE-ALTERNATE),
            // once the first night is prepared (D80).
            Phase::Start => start_step(state),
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
        // A shot answers whichever day decision is pending while the day
        // lasts (D77, D81); once an execution has ended the day
        // (GEN-EXEC-ENDS-DAY), or at night, it is no use at all
        // (TB-SLAYER-CHOICE, forbidden).
        if let Answer::Slayer(SlayerAnswer::SlayerShot { player, target }) = answer {
            let day_decision = matches!(
                decision.prompt,
                Prompt::Nomination(
                    NominationPrompt::OpenNominations { .. }
                        | NominationPrompt::NominationsOpen { .. }
                ) | Prompt::Vote(VotePrompt::RecordVote { .. })
                    | Prompt::Phase(PhasePrompt::CloseEyes { .. })
            );
            return match (state.won, state.phase) {
                (Some(_), _) => Err(String::from("The game is over. / 游戏已经结束。")),
                (None, Phase::Day(..)) if state.today.ended || state.today.executed.is_some() => {
                    Err(String::from(
                        "The day has ended with the execution; a Slayer shot is no longer possible. / 处决后白天已经结束；猎手不能再开枪。",
                    ))
                }
                (None, Phase::Day(..)) if day_decision => slayer_shot(state, player, target),
                (None, Phase::Day(..)) => Err(String::from(
                    "A Slayer shot answers the day's nominations, vote or close; another decision is pending first. / 猎手开枪只能回答白天的提名、投票或结束；当前有其他待处理的决定。",
                )),
                (None, Phase::Night(_) | Phase::Start) => Err(String::from(
                    "The Slayer's ability is used only during the day. / 猎手的能力只能在白天使用。",
                )),
            };
        }
        match &decision.prompt {
            Prompt::Phase(prompt) => answer_phase(state, prompt, answer, rule),
            Prompt::FortuneTeller(prompt) => answer_fortune_teller(state, prompt, answer, rule),
            Prompt::Nomination(prompt) => answer_nomination(prompt, answer, rule),
            Prompt::Vote(VotePrompt::RecordVote { nominee, may_vote }) => {
                let Answer::Vote(VoteAnswer::Voted { voters }) = answer else {
                    return mismatched();
                };
                tally(state, nominee, may_vote, voters)
            }
            Prompt::Imp(ImpPrompt::ImpChooses { imp, options }) => {
                let Answer::Imp(ImpAnswer::ImpAttacked { target }) = answer else {
                    return mismatched();
                };
                offered(options, target)?;
                one(Event::Imp(ImpEvent::ImpAttacked {
                    imp: imp.clone(),
                    target: target.clone(),
                }))
            }
            Prompt::Imp(ImpPrompt::ChooseNewImp { options, .. }) => {
                let Answer::Imp(ImpAnswer::NewImpChosen { player }) = answer else {
                    return mismatched();
                };
                offered(options, player)?;
                let mut events = Vec::new();
                if scarlet_woman(state, alive_before_self_kill(state)).as_ref() == Some(player) {
                    let mut draft = EventDraft::new(
                        Event::ScarletWoman(ScarletWomanEvent::ScarletWomanBecameDemon {
                            scarlet_woman: player.clone(),
                            demon: CharacterId(String::from("imp")),
                        }),
                        rule,
                    );
                    draft
                        .rules
                        .push(RuleId::new("TB-SCARLETWOMAN-IMP-KILLS-SELF"));
                    events.push(draft);
                } else {
                    events.push(EventDraft::new(
                        Event::Imp(ImpEvent::BecameTheImp {
                            player: player.clone(),
                        }),
                        rule,
                    ));
                }
                // With two alive and a Demon again, evil wins (D97,
                // GEN-END-EVIL-WINS), and nothing follows the win (D72).
                if alive(state) == 2 {
                    let mut win = EventDraft::new(
                        Event::GameEnd(GameEndEvent::GameWon {
                            team: Alignment::Evil,
                        }),
                        "GEN-END-TEAM-WINS",
                    );
                    win.rules.push(RuleId::new("GEN-END-EVIL-WINS"));
                    events.push(win);
                    return Ok(events);
                }
                // A Poisoner who becomes the Imp leaves play (TB-POISONER-ENDS).
                for poisoned in state
                    .players
                    .iter()
                    .filter(|p| p.poisoned_by.as_ref() == Some(player))
                {
                    events.push(EventDraft::new(
                        Event::Poisoner(PoisonerEvent::PoisonEnded {
                            player: poisoned.id.clone(),
                            reason: PoisonEndReason::PoisonerLeftPlay,
                        }),
                        "TB-POISONER-ENDS",
                    ));
                }
                Ok(events)
            }
            Prompt::Imp(ImpPrompt::ShowNewImp { player }) => {
                let Answer::Imp(ImpAnswer::NewImpShown) = answer else {
                    return mismatched();
                };
                one(Event::Imp(ImpEvent::NewImpShown {
                    player: player.clone(),
                }))
            }
            Prompt::Monk(MonkPrompt::MonkChooses { monk, options }) => {
                let Answer::Monk(MonkAnswer::MonkChose { target }) = answer else {
                    return mismatched();
                };
                offered(options, target)?;
                one(Event::Monk(MonkEvent::MonkChose {
                    monk: monk.clone(),
                    target: target.clone(),
                }))
            }
            Prompt::Butler(ButlerPrompt::ButlerChooses { butler, options }) => {
                let Answer::Butler(ButlerAnswer::ButlerChose { target }) = answer else {
                    return mismatched();
                };
                offered(options, target)?;
                let mut events = vec![EventDraft::new(
                    Event::Butler(ButlerEvent::ButlerChose {
                        butler: butler.clone(),
                        target: target.clone(),
                    }),
                    rule,
                )];
                // A drunk or poisoned Butler's choice makes no Master
                // (TB-BUTLER-MALFUNCTION).
                if !poisoned(state, butler) {
                    events.push(EventDraft::new(
                        Event::Butler(ButlerEvent::MasterChosen {
                            master: target.clone(),
                            butler: butler.clone(),
                        }),
                        "TB-BUTLER-MASTER",
                    ));
                }
                Ok(events)
            }
            Prompt::Ability(AbilityPrompt::ChooseDeathTriggerTiming {
                player,
                character,
                night_order_place_open,
            }) => {
                let Answer::Ability(AbilityAnswer::DeathTriggerTimingChosen { timing }) = answer
                else {
                    return mismatched();
                };
                if *timing == DeathTriggerTiming::AtNightOrderPlace && !night_order_place_open {
                    return Err(String::from(
                        "The place in the night order has passed tonight. / 今晚该夜晚顺序位置已过。",
                    ));
                }
                one(Event::Ability(AbilityEvent::DeathTriggerTimingChosen {
                    player: player.clone(),
                    character: character.clone(),
                    timing: *timing,
                }))
            }
            Prompt::Ability(AbilityPrompt::OrderInformationAbilities { night, players }) => {
                let Answer::Ability(AbilityAnswer::InformationAbilitiesOrdered { order }) = answer
                else {
                    return mismatched();
                };
                // Every player of the prompt, each once
                // (GEN-ABILITY-NEW-CHARACTER-INFORMATION-PLACE-ORDER).
                let each_once = order.len() == players.len()
                    && players
                        .iter()
                        .all(|p| order.iter().filter(|o| *o == p).count() == 1);
                if !each_once {
                    return Err(String::from(
                        "The order must name every player of the prompt exactly once. / 顺序必须恰好包含提示中的每名玩家各一次。",
                    ));
                }
                one(Event::Ability(AbilityEvent::InformationAbilitiesOrdered {
                    night: *night,
                    order: order.clone(),
                }))
            }
            Prompt::Ravenkeeper(RavenkeeperPrompt::RavenkeeperChooses {
                ravenkeeper,
                options,
            }) => {
                let Answer::Ravenkeeper(RavenkeeperAnswer::RavenkeeperChose { target }) = answer
                else {
                    return mismatched();
                };
                offered(options, target)?;
                let mut draft = EventDraft::new(
                    Event::Ravenkeeper(RavenkeeperEvent::RavenkeeperChose {
                        ravenkeeper: ravenkeeper.clone(),
                        target: target.clone(),
                    }),
                    rule,
                );
                if state.player(target).is_some_and(|p| p.life == Life::Dead) {
                    draft.rules.push(RuleId::new("GEN-ABILITY-ANY-PLAYER"));
                }
                Ok(vec![draft])
            }
            Prompt::Ravenkeeper(RavenkeeperPrompt::RavenkeeperLearns {
                ravenkeeper,
                target,
                options,
            }) => {
                let Answer::Ravenkeeper(RavenkeeperAnswer::RavenkeeperShown { character }) = answer
                else {
                    return mismatched();
                };
                offered(options, character)?;
                let mut draft = EventDraft::new(
                    Event::Ravenkeeper(RavenkeeperEvent::RavenkeeperShown {
                        ravenkeeper: ravenkeeper.clone(),
                        target: target.clone(),
                        character: character.clone(),
                    }),
                    rule,
                );
                if rule == "TB-RAVENKEEPER-LEARNS" && poisoned(state, ravenkeeper) {
                    draft.rules.push(RuleId::new("GEN-DRUNK-POISON-FALSE-INFO"));
                }
                let mut events = vec![draft];
                // The Drunk shown, for themself, a Townsfolk other than the one
                // they think they are now thinks they are it; still the Drunk,
                // and the token shown was the telling, so no ShowChange
                // (TB-DRUNK-SELF-SHOWN-OTHER-TOWNSFOLK, D101 as refined by
                // D-rule-drunk-shown-any-townsfolk).
                if rule == "TB-DRUNK-SELF-SHOWN-OTHER-TOWNSFOLK" {
                    let Some(drunk) = state.player(ravenkeeper) else {
                        return Err(String::from(
                            "The Ravenkeeper is not in the game. / 守鸦人不在游戏中。",
                        ));
                    };
                    if drunk.thinks.as_ref().map(|t| &t.0) != Some(character) {
                        events.push(EventDraft::new(
                            Event::Override(OverrideEvent::CharacterOverridden {
                                player: ravenkeeper.clone(),
                                from: drunk.character.clone(),
                                to: drunk.character.clone(),
                                thinks: Some(character.clone()),
                            }),
                            "TB-DRUNK-SELF-SHOWN-OTHER-TOWNSFOLK",
                        ));
                    }
                }
                Ok(events)
            }
            Prompt::Undertaker(UndertakerPrompt::UndertakerLearns {
                undertaker,
                executed,
                options,
            }) => {
                // A drunk or poisoned Undertaker, the Drunk included (D95), is
                // offered every character of the script and never shown
                // nothing (TB-UNDERTAKER-DRUNK-AFTER-EXECUTION, a YBD).
                let impaired = poisoned(state, undertaker)
                    || state.player(undertaker).is_some_and(|p| p.is("drunk"));
                let Answer::Undertaker(UndertakerAnswer::UndertakerShown { character }) = answer
                else {
                    return Err(String::from(if impaired {
                        "A player died by execution today; a drunk or poisoned Undertaker is always shown a character token, never nothing (TB-UNDERTAKER-DRUNK-AFTER-EXECUTION). / 今天有玩家死于处决；醉酒或中毒的送葬者总会被展示一个角色标记，不能不展示。"
                    } else {
                        "A player died by execution today; confirm the token shown. / 今天有玩家死于处决；请确认展示的角色标记。"
                    }));
                };
                offered(options, character)?;
                let mut draft = EventDraft::new(
                    Event::Undertaker(UndertakerEvent::UndertakerShown {
                        undertaker: undertaker.clone(),
                        executed: executed.clone(),
                        character: character.clone(),
                    }),
                    rule,
                );
                if rule == "TB-UNDERTAKER-LEARNS" {
                    if poisoned(state, undertaker) {
                        draft.rules.push(RuleId::new("GEN-DRUNK-POISON-FALSE-INFO"));
                    } else if state.player(executed).is_some_and(|p| p.is("drunk")) {
                        draft
                            .rules
                            .push(RuleId::new("TB-UNDERTAKER-ACTUAL-CHARACTER"));
                    }
                }
                if impaired {
                    draft
                        .rules
                        .push(RuleId::new("TB-UNDERTAKER-DRUNK-AFTER-EXECUTION"));
                }
                Ok(vec![draft])
            }
            Prompt::Undertaker(UndertakerPrompt::UndertakerShowNothing { undertaker }) => {
                let Answer::Undertaker(UndertakerAnswer::UndertakerShownNothing) = answer else {
                    return Err(String::from(
                        "Nobody died by execution today; no token is shown. / 今天无人死于处决；不展示角色标记。",
                    ));
                };
                one(Event::Undertaker(UndertakerEvent::UndertakerShownNothing {
                    undertaker: undertaker.clone(),
                }))
            }
            Prompt::Mayor(MayorPrompt::MayorWouldDie { mayor, options }) => {
                answer_mayor(state, mayor, options, answer)
            }
            Prompt::ScarletWoman(ScarletWomanPrompt::ShowScarletWomanDemon { player, demon }) => {
                let Answer::ScarletWoman(ScarletWomanAnswer::ScarletWomanShownDemon) = answer
                else {
                    return mismatched();
                };
                one(Event::ScarletWoman(
                    ScarletWomanEvent::ScarletWomanShownDemon {
                        player: player.clone(),
                        demon: demon.clone(),
                    },
                ))
            }
            Prompt::GameEnd(GameEndPrompt::AnnounceWin { team }) => {
                let Answer::GameEnd(GameEndAnswer::WinAnnounced) = answer else {
                    return mismatched();
                };
                one(Event::GameEnd(GameEndEvent::WinAnnounced { team: *team }))
            }
            // Never asked: D72 settles it (GEN-END-PENDING-AT-WIN).
            Prompt::GameEnd(GameEndPrompt::PendingAtWin { .. }) => mismatched(),
            Prompt::Override(OverridePrompt::ShowChange {
                player,
                character,
                alignment,
            }) => {
                let Answer::Override(OverrideAnswer::ChangeShown) = answer else {
                    return mismatched();
                };
                one(Event::Override(OverrideEvent::ChangeShown {
                    player: player.clone(),
                    character: character.clone(),
                    alignment: *alignment,
                }))
            }
            Prompt::Poisoner(PoisonerPrompt::PoisonerChooses { poisoner, options }) => {
                let Answer::Poisoner(PoisonerAnswer::PoisonerChose { target }) = answer else {
                    return mismatched();
                };
                offered(options, target)?;
                let mut draft = EventDraft::new(
                    Event::Poisoner(PoisonerEvent::PoisonerChose {
                        poisoner: poisoner.clone(),
                        target: target.clone(),
                    }),
                    rule,
                );
                // Recorded as usual, poisoning nobody (TB-POISONER-MALFUNCTION).
                if poisoned(state, poisoner) {
                    draft.rules.push(RuleId::new("TB-POISONER-MALFUNCTION"));
                }
                Ok(vec![draft])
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
            Prompt::Recluse(ReclusePrompt::RecluseAlignmentRegistration {
                recluse,
                context,
                options,
            }) => {
                let Answer::Recluse(RecluseAnswer::RecluseRegisteredAlignment { alignment }) =
                    answer
                else {
                    return mismatched();
                };
                offered(options, alignment)?;
                one(Event::Recluse(RecluseEvent::RecluseRegisteredAlignment {
                    recluse: recluse.clone(),
                    context: context.clone(),
                    alignment: *alignment,
                }))
            }
            Prompt::Recluse(ReclusePrompt::RecluseCharacterRegistration {
                recluse,
                context,
                options,
            }) => {
                let Answer::Recluse(RecluseAnswer::RecluseRegisteredCharacter { character }) =
                    answer
                else {
                    return mismatched();
                };
                offered(options, character)?;
                one(Event::Recluse(RecluseEvent::RecluseRegisteredCharacter {
                    recluse: recluse.clone(),
                    context: context.clone(),
                    character: character.clone(),
                }))
            }
            Prompt::Chef(ChefPrompt::ChefToldBeforehand { chef }) => {
                let Answer::Chef(ChefAnswer::ChefToldBeforehand { told }) = answer else {
                    return mismatched();
                };
                one(Event::Chef(ChefEvent::ChefToldBeforehand {
                    chef: chef.clone(),
                    told: *told,
                }))
            }
            Prompt::Chef(ChefPrompt::ChefLearns { chef, options }) => {
                let Answer::Chef(ChefAnswer::ChefShown { number }) = answer else {
                    return mismatched();
                };
                offered(options, number)?;
                let mut draft = EventDraft::new(
                    Event::Chef(ChefEvent::ChefShown {
                        chef: chef.clone(),
                        number: *number,
                    }),
                    rule,
                );
                if state
                    .registrations
                    .iter()
                    .any(|(_, context, _)| &context.ability_of == chef)
                {
                    draft
                        .rules
                        .push(RuleId::new("TB-CHEF-ONE-ALIGNMENT-PER-READING"));
                }
                Ok(vec![draft])
            }
            Prompt::Washerwoman(WasherwomanPrompt::WasherwomanLearns {
                washerwoman,
                options,
            }) => {
                let Answer::Washerwoman(WasherwomanAnswer::WasherwomanShown { shown }) = answer
                else {
                    return mismatched();
                };
                check_one_of_two(state, washerwoman, options, shown)?;
                let mut draft = EventDraft::new(
                    Event::Washerwoman(WasherwomanEvent::WasherwomanShown {
                        washerwoman: washerwoman.clone(),
                        shown: shown.clone(),
                    }),
                    rule,
                );
                if rule == "TB-WASHERWOMAN-LEARNS" && poisoned(state, washerwoman) {
                    draft.rules.push(RuleId::new("TB-WASHERWOMAN-MALFUNCTION"));
                } else if let [only] = options.as_slice()
                    && &only.marked == washerwoman
                {
                    draft.rules.push(RuleId::new("TB-WASHERWOMAN-NEVER-NONE"));
                }
                Ok(vec![draft])
            }
            Prompt::Librarian(LibrarianPrompt::LibrarianLearns {
                librarian,
                options,
                zero,
            }) => {
                let malfunction = rule == "TB-LIBRARIAN-LEARNS" && poisoned(state, librarian);
                match answer {
                    Answer::Librarian(LibrarianAnswer::LibrarianShown { shown }) => {
                        check_one_of_two(state, librarian, options, shown)?;
                        let mut draft = EventDraft::new(
                            Event::Librarian(LibrarianEvent::LibrarianShown {
                                librarian: librarian.clone(),
                                shown: shown.clone(),
                            }),
                            rule,
                        );
                        if malfunction {
                            draft.rules.push(RuleId::new("TB-LIBRARIAN-MALFUNCTION"));
                        }
                        Ok(vec![draft])
                    }
                    Answer::Librarian(LibrarianAnswer::LibrarianShownZero) => {
                        if !zero {
                            return Err(String::from(
                                "A player is or registers as an Outsider. / 有玩家是或被当作外来者。",
                            ));
                        }
                        let event = Event::Librarian(LibrarianEvent::LibrarianShownZero {
                            librarian: librarian.clone(),
                        });
                        let mut draft = if options.is_empty() {
                            EventDraft::new(event, "TB-LIBRARIAN-ZERO")
                        } else {
                            EventDraft::new(event, rule)
                        };
                        if malfunction {
                            draft
                                .rules
                                .push(RuleId::new("TB-LIBRARIAN-MALFUNCTION-ZERO"));
                        }
                        Ok(vec![draft])
                    }
                    Answer::Phase(_)
                    | Answer::Nomination(_)
                    | Answer::Poisoner(_)
                    | Answer::Empath(_)
                    | Answer::Spy(_)
                    | Answer::Chef(_)
                    | Answer::Investigator(_)
                    | Answer::Recluse(_)
                    | Answer::Vote(_)
                    | Answer::Washerwoman(_)
                    | Answer::Imp(_)
                    | Answer::Monk(_)
                    | Answer::Butler(_)
                    | Answer::Undertaker(_)
                    | Answer::Ravenkeeper(_)
                    | Answer::Ability(_)
                    | Answer::ScarletWoman(_)
                    | Answer::Mayor(_)
                    | Answer::Slayer(_)
                    | Answer::FortuneTeller(_)
                    | Answer::GameEnd(_)
                    | Answer::Override(_) => mismatched(),
                }
            }
            Prompt::Investigator(InvestigatorPrompt::SpyMinionRegistration {
                spy,
                context,
                options,
            }) => {
                let Answer::Investigator(InvestigatorAnswer::SpyRegisteredMinion { registered }) =
                    answer
                else {
                    return mismatched();
                };
                offered(options, registered)?;
                one(Event::Investigator(
                    InvestigatorEvent::SpyRegisteredMinion {
                        spy: spy.clone(),
                        context: context.clone(),
                        registered: *registered,
                    },
                ))
            }
            Prompt::Investigator(InvestigatorPrompt::InvestigatorLearns {
                investigator,
                options,
                no_minions,
            }) => {
                // Options with "no Minions" also allowed are a drunk or
                // poisoned Investigator's false information.
                let malfunction =
                    rule == "TB-INVESTIGATOR-LEARNS" && *no_minions && !options.is_empty();
                match answer {
                    Answer::Investigator(InvestigatorAnswer::InvestigatorShown { shown }) => {
                        check_one_of_two(state, investigator, options, shown)?;
                        let mut draft = EventDraft::new(
                            Event::Investigator(InvestigatorEvent::InvestigatorShown {
                                investigator: investigator.clone(),
                                shown: shown.clone(),
                            }),
                            rule,
                        );
                        if malfunction {
                            draft.rules.push(RuleId::new("TB-INVESTIGATOR-MALFUNCTION"));
                        }
                        Ok(vec![draft])
                    }
                    Answer::Investigator(InvestigatorAnswer::InvestigatorShownNoMinions) => {
                        if !no_minions {
                            return Err(String::from("A Minion is in play. / 有爪牙在场。"));
                        }
                        let event =
                            Event::Investigator(InvestigatorEvent::InvestigatorShownNoMinions {
                                investigator: investigator.clone(),
                            });
                        let mut draft = if options.is_empty() {
                            EventDraft::new(event, "TB-INVESTIGATOR-ZERO")
                        } else {
                            EventDraft::new(event, rule)
                        };
                        if malfunction {
                            draft
                                .rules
                                .push(RuleId::new("TB-INVESTIGATOR-MALFUNCTION-ZERO"));
                        }
                        Ok(vec![draft])
                    }
                    Answer::Investigator(InvestigatorAnswer::SpyRegisteredMinion { .. })
                    | Answer::Phase(_)
                    | Answer::Nomination(_)
                    | Answer::Vote(_)
                    | Answer::Poisoner(_)
                    | Answer::Empath(_)
                    | Answer::Spy(_)
                    | Answer::Chef(_)
                    | Answer::Recluse(_)
                    | Answer::Washerwoman(_)
                    | Answer::Librarian(_)
                    | Answer::Imp(_)
                    | Answer::Monk(_)
                    | Answer::Butler(_)
                    | Answer::Undertaker(_)
                    | Answer::Ravenkeeper(_)
                    | Answer::Ability(_)
                    | Answer::ScarletWoman(_)
                    | Answer::Mayor(_)
                    | Answer::Slayer(_)
                    | Answer::FortuneTeller(_)
                    | Answer::GameEnd(_)
                    | Answer::Override(_) => mismatched(),
                }
            }
        }
    }

    fn manual_override(
        state: &State,
        status: Status,
        change: &Change,
    ) -> Result<Vec<EventDraft<Event>>, String> {
        overridden(state, status, change)
    }

    fn view(state: &State) -> View {
        state.view()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clocktower_domain::Player;

    #[test]
    fn the_ravenkeeper_place_passes_once_a_later_entry_has_begun() {
        let ids = ["poisoner", "imp", "ravenkeeper", "empath", "monk"];
        let id = |i: usize| PlayerId(alloc::format!("p{i}"));
        let config = GameConfig {
            ruleset: String::from("tb"),
            ruleset_version: String::from("2026-12-11"),
            players: (0..ids.len())
                .map(|i| Player {
                    id: id(i),
                    seat: u32::try_from(i).unwrap_or(0),
                    name: alloc::format!("p{i}"),
                })
                .collect(),
        };
        let setup = Setup {
            characters: ids
                .iter()
                .enumerate()
                .map(|(i, c)| (id(i), CharacterId(String::from(*c))))
                .collect(),
            drunk: Vec::new(),
        };
        let state = State::new(&config, &setup);
        assert!(state.is_ok(), "setup refused: {state:?}");
        let Ok(mut state) = state else { return };
        assert!(!place_passed(&state, &OTHER_NIGHTS, "ravenkeeper"));
        // The Monk acts before the Ravenkeeper, the Empath after.
        state.acted.insert(id(4));
        assert!(!place_passed(&state, &OTHER_NIGHTS, "ravenkeeper"));
        state.acted.insert(id(3));
        assert!(place_passed(&state, &OTHER_NIGHTS, "ravenkeeper"));
    }

    #[test]
    fn a_new_chef_on_night_one_only_before_the_chef_place() {
        let ids = ["soldier", "mayor", "empath", "poisoner", "imp"];
        let id = |i: usize| PlayerId(alloc::format!("p{i}"));
        let config = GameConfig {
            ruleset: String::from("tb"),
            ruleset_version: String::from("2026-12-11"),
            players: (0..ids.len())
                .map(|i| Player {
                    id: id(i),
                    seat: u32::try_from(i).unwrap_or(0),
                    name: alloc::format!("p{i}"),
                })
                .collect(),
        };
        let setup = Setup {
            characters: ids
                .iter()
                .enumerate()
                .map(|(i, c)| (id(i), CharacterId(String::from(*c))))
                .collect(),
            drunk: Vec::new(),
        };
        let state = State::new(&config, &setup);
        assert!(state.is_ok(), "setup refused: {state:?}");
        let Ok(mut state) = state else { return };
        let chef = CharacterId(String::from("chef"));
        let teller = CharacterId(String::from("fortuneteller"));
        assert!(first_night_place_ahead(&state, &teller));
        state.phase = Phase::Night(1);
        assert!(first_night_place_ahead(&state, &chef));
        assert!(!first_night_place_ahead(&state, &teller));
        // The Empath, after the Chef, has been shown their number.
        state.acted.insert(id(2));
        assert!(!first_night_place_ahead(&state, &chef));
        state.acted.clear();
        state.phase = Phase::Night(2);
        assert!(!first_night_place_ahead(&state, &chef));
    }

    /// p0 to p4 with `characters`; p0 is the Drunk thinking `thinks`, if given.
    fn game(characters: [&str; 5], thinks: Option<&str>) -> Option<State> {
        let id = |i: usize| PlayerId(alloc::format!("p{i}"));
        let config = GameConfig {
            ruleset: String::from("tb"),
            ruleset_version: String::from("2026-12-11"),
            players: (0..5)
                .map(|i| Player {
                    id: id(i),
                    seat: u32::try_from(i).unwrap_or(0),
                    name: alloc::format!("p{i}"),
                })
                .collect(),
        };
        let setup = Setup {
            characters: characters
                .iter()
                .enumerate()
                .map(|(i, c)| (id(i), CharacterId(String::from(*c))))
                .collect(),
            drunk: thinks
                .map(|t| IsTheDrunk {
                    player: id(0),
                    townsfolk: CharacterId(String::from(t)),
                })
                .into_iter()
                .collect(),
        };
        let state = State::new(&config, &setup);
        assert!(state.is_ok(), "setup refused: {state:?}");
        state.ok()
    }

    #[test]
    fn the_drunk_is_never_offered_their_own_seat() {
        let p = |i: usize| PlayerId(alloc::format!("p{i}"));
        let shown = |wrong: usize, character: &str| OneOfTwo {
            marked: p(1),
            wrong: p(wrong),
            character: CharacterId(String::from(character)),
        };
        let Some(state) = game(
            ["drunk", "saint", "empath", "baron", "imp"],
            Some("librarian"),
        ) else {
            return;
        };
        let Some(drunk) = state.player(&p(0)) else {
            return;
        };
        let options = any_one_of_two(&state, drunk, State::outsider_characters());
        assert!(options.iter().all(|o| o.marked != p(0)));
        assert_eq!(options.len(), 4);
        assert!(check_one_of_two(&state, &p(0), &options, &shown(0, "saint")).is_err());
        assert!(check_one_of_two(&state, &p(0), &options, &shown(2, "saint")).is_ok());
        // Nor beside a Townsfolk: D108 supersedes D99's Washerwoman exception.
        let Some(state) = game(
            ["drunk", "saint", "empath", "baron", "imp"],
            Some("washerwoman"),
        ) else {
            return;
        };
        let Some(drunk) = state.player(&p(0)) else {
            return;
        };
        let options = any_one_of_two(&state, drunk, State::townsfolk_characters());
        assert!(options.iter().all(|o| o.marked != p(0)));
        assert!(check_one_of_two(&state, &p(0), &options, &shown(0, "monk")).is_err());
        assert!(check_one_of_two(&state, &p(0), &options, &shown(2, "monk")).is_ok());
    }

    #[test]
    fn a_first_night_ability_gained_later_acts_at_the_information_place() {
        let Some(mut state) = game(["soldier", "mayor", "empath", "poisoner", "imp"], None) else {
            return;
        };
        let chef = CharacterId(String::from("chef"));
        let drunk = CharacterId(String::from("drunk"));
        let teller = CharacterId(String::from("fortuneteller"));
        let gained = |state: &State, c: &CharacterId, t: Option<&CharacterId>| {
            gained_first_night_ability(state, c, t)
        };
        assert_eq!(
            gained(&state, &chef, None),
            Some(GainedFirstNightAbility::AtItsPlace)
        );
        assert_eq!(gained(&state, &teller, None), None);
        state.phase = Phase::Day(1, Nominations::NotOpened);
        assert_eq!(
            gained(&state, &chef, None),
            Some(GainedFirstNightAbility::AtInformationPlace(2))
        );
        assert_eq!(
            gained(&state, &drunk, Some(&chef)),
            Some(GainedFirstNightAbility::AtInformationPlace(2))
        );
        state.phase = Phase::Night(2);
        assert_eq!(
            gained(&state, &chef, None),
            Some(GainedFirstNightAbility::AtInformationPlace(2))
        );
        // The Poisoner, before the place, has acted: not passed.
        state.acted.insert(PlayerId(String::from("p3")));
        assert!(!information_place_passed(&state));
        // The Empath, just after it, has been shown their number.
        state.acted.insert(PlayerId(String::from("p2")));
        assert!(information_place_passed(&state));
        assert_eq!(
            gained(&state, &chef, None),
            Some(GainedFirstNightAbility::Lapses)
        );
    }

    #[test]
    fn several_at_the_information_place_wait_for_the_storyteller_order() {
        let Some(mut state) = game(["chef", "washerwoman", "empath", "poisoner", "imp"], None)
        else {
            return;
        };
        let p = |i: usize| PlayerId(alloc::format!("p{i}"));
        state.phase = Phase::Night(2);
        assert!(information_abilities_step(&state, 2).is_none());
        state.information_place_due.insert(p(0), 2);
        state.information_place_due.insert(p(1), 2);
        let asked = |state: &State| match information_abilities_step(state, 2) {
            Some(Step::Suspend(drafts)) => drafts.into_iter().map(|d| d.prompt).collect(),
            Some(Step::Commit(_) | Step::Unsupported { .. } | Step::Terminal(_)) | None => {
                Vec::new()
            }
        };
        assert_eq!(
            asked(&state),
            vec![Prompt::Ability(AbilityPrompt::OrderInformationAbilities {
                night: 2,
                players: vec![p(0), p(1)],
            })]
        );
        state.information_order = vec![p(1), p(0)];
        assert!(matches!(
            asked(&state).first(),
            Some(Prompt::Washerwoman(_))
        ));
        state.acted.insert(p(1));
        assert!(matches!(asked(&state).first(), Some(Prompt::Chef(_))));
        // Not on another night.
        assert!(information_abilities_step(&state, 3).is_none());
    }

    #[test]
    fn an_answered_chef_question_passes_the_washerwoman_place() {
        let Some(mut state) = game(["chef", "mayor", "empath", "poisoner", "imp"], None) else {
            return;
        };
        state.phase = Phase::Night(1);
        assert!(!place_passed(&state, &FIRST_NIGHT, "washerwoman"));
        state
            .told_beforehand
            .insert(PlayerId(String::from("p0")), true);
        assert!(place_passed(&state, &FIRST_NIGHT, "washerwoman"));
    }
}
