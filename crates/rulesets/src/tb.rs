//! Trouble Brewing: nights and days in turn, as far as the Poisoner, the
//! Washerwoman, the Librarian, the Chef, the Investigator, the Empath, the
//! Drunk, the Spy, the Recluse's registrations, the Imp and the Butler reach at
//! night, and nominations, the vote, the execution and the death it causes
//! reach by day (M1b, M1c), with the Virgin and the Saint, the Scarlet Woman
//! becoming the Demon and the end of the game after any death; the Baron's
//! setup is checked when the game is created. Everything else stops with [`Step::Unsupported`] at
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
use state::{Choice, Nominations, Phase, PlayerState, State, Today, is_outsider, is_townsfolk};
use vocabulary::*;

pub struct Tb;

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
    ScarletWoman(ScarletWomanEvent),
    Butler(ButlerEvent),
    Saint(SaintEvent),
    Virgin(VirginEvent),
    GameEnd(GameEndEvent),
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
    GameEnd(GameEndPrompt),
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
    GameEnd(GameEndAnswer),
}

/// How a game ended: `team` won (GEN-END-TEAM-WINS).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Won { team: Alignment },
}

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
    if empath.poisoned_by.is_some() {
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
    (player.is("spy") || player.is("recluse")) && player.poisoned_by.is_none()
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
    // Every number of pairs a table of this size could hold, for false
    // information; the sources bound it no further ("0, 1, 2, etc.").
    let every = || (0..=u8::try_from(count).unwrap_or(u8::MAX)).collect();
    if chef.is("drunk") {
        return storyteller("TB-DRUNK-FALSE-INFO", prompt(every()));
    }
    if chef.poisoned_by.is_some() {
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
    let context = registration_context(chef, "chef");
    let mut evil = Vec::new();
    let mut asks = Vec::new();
    let mut between_evil = false;
    for (i, player) in state.players.iter().enumerate() {
        let (left, right) = (maybe_evil(i + count - 1), maybe_evil(i + 1));
        // Asked only next to a player who may be evil, where the count
        // depends on it (D65, TB-RECLUSE-ASKED-ONLY-WHEN-IT-MATTERS).
        if !may_register_otherwise(player) || !(left || right) {
            evil.push(player.alignment == Alignment::Evil);
            continue;
        }
        between_evil |= left && right;
        // One alignment for every pair of the reading
        // (TB-CHEF-ONE-ALIGNMENT-PER-READING).
        match registered(state, &context, player) {
            Ok(alignment) => evil.push(alignment == Alignment::Evil),
            Err(ask) => asks.push(*ask),
        }
    }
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
            Some(true) => {
                return unsupported(
                    Some("TB-CHEF-PER-PAIR-IF-TOLD-BEFOREHAND"),
                    "The players were told beforehand, so a player may register differently in each pair; how that is asked is not settled. Storyteller, decide. / 已提前告知玩家，因此该玩家在每一对中可被当作不同阵营；如何询问尚未确定。请说书人裁定。",
                );
            }
            Some(false) => {}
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
    if investigator.is("drunk") || investigator.poisoned_by.is_some() {
        // Any two players and any Minion (TB-INVESTIGATOR-MALFUNCTION), or no
        // Minions (TB-INVESTIGATOR-MALFUNCTION-ZERO, D63); no registration
        // changes that (D65).
        let options = any_one_of_two(state, State::minion_characters());
        let rule = if investigator.is("drunk") {
            "TB-DRUNK-FALSE-INFO"
        } else {
            "TB-INVESTIGATOR-LEARNS"
        };
        return storyteller(rule, prompt(options, true));
    }
    if state
        .players
        .iter()
        .any(|p| p.is("recluse") && may_register_otherwise(p))
    {
        return unsupported(
            Some("TB-RECLUSE-REGISTERS-MINION-OR-DEMON"),
            "The Recluse registering as a Minion to the Investigator is not implemented. Storyteller, decide. / 陌客对调查员被当作爪牙尚未实现。请说书人裁定。",
        );
    }
    let minions: Vec<&PlayerState> = state
        .minions()
        .iter()
        .filter_map(|id| state.player(id))
        .collect();
    let context = registration_context(investigator, "investigator");
    let mut options = Vec::new();
    for minion in minions.iter() {
        if minion.is("spy") && may_register_otherwise(minion) {
            if minions.len() != 1 {
                return unsupported(
                    Some("TB-INVESTIGATOR-SPY-AS-NON-MINION"),
                    "Whether the Spy may register as a non-Minion to the Investigator while another Minion is in play is not settled. Storyteller, decide. / 另有爪牙在场时，间谍能否对调查员被当作非爪牙尚未确定。请说书人裁定。",
                );
            }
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

/// Any player may be marked, as any of `characters`: a drunk or poisoned
/// player's information.
fn any_one_of_two(state: &State, characters: Vec<CharacterId>) -> Vec<OneOfTwoOption> {
    state
        .players
        .iter()
        .map(|p| OneOfTwoOption {
            marked: p.id.clone(),
            characters: characters.clone(),
        })
        .collect()
}

/// `shown` marks a player `options` allows, as a character allowed for them,
/// and another player of the game as WRONG.
fn check_one_of_two(
    state: &State,
    options: &[OneOfTwoOption],
    shown: &OneOfTwo,
) -> Result<(), String> {
    let allowed = options.iter().any(|option| {
        option.marked == shown.marked && option.characters.contains(&shown.character)
    });
    if !allowed || shown.marked == shown.wrong || state.player(&shown.wrong).is_none() {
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
    if washerwoman.is("drunk") || washerwoman.poisoned_by.is_some() {
        // Any two players and any Townsfolk, never a character of another type
        // (TB-WASHERWOMAN-MALFUNCTION); no registration changes that (D76).
        let rule = if washerwoman.is("drunk") {
            "TB-DRUNK-FALSE-INFO"
        } else {
            "TB-WASHERWOMAN-LEARNS"
        };
        return storyteller(
            rule,
            prompt(any_one_of_two(state, State::townsfolk_characters())),
        );
    }
    // Only the Spy can register as a Townsfolk; the Recluse never does (D64),
    // so it is not asked (D65).
    match one_of_two_options(state, washerwoman, "washerwoman", is_townsfolk, |p| {
        p.is("spy")
    }) {
        // Never empty while she is a sober Townsfolk herself
        // (TB-WASHERWOMAN-NEVER-NONE).
        Ok(options) => storyteller("TB-WASHERWOMAN-LEARNS", prompt(options)),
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
    if librarian.is("drunk") || librarian.poisoned_by.is_some() {
        // Any two players and any Outsider (TB-LIBRARIAN-MALFUNCTION), or "0"
        // (TB-LIBRARIAN-MALFUNCTION-ZERO); no registration changes that (D76).
        let rule = if librarian.is("drunk") {
            "TB-DRUNK-FALSE-INFO"
        } else {
            "TB-LIBRARIAN-LEARNS"
        };
        return storyteller(
            rule,
            prompt(any_one_of_two(state, State::outsider_characters()), true),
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
    if choice.resolved {
        return None;
    }
    if monk.is("drunk") || monk.poisoned_by.is_some() {
        return Some(unsupported(
            Some("TB-MONK-MALFUNCTION"),
            "A drunk or poisoned Monk's choice is not implemented. Storyteller, decide. / 醉酒或中毒的僧侣的选择尚未实现。请说书人裁定。",
        ));
    }
    Some(Step::Commit(vec![EventDraft::new(
        Event::Monk(MonkEvent::ProtectedByMonk {
            player: choice.target.clone(),
            monk: monk.id.clone(),
        }),
        "TB-MONK-PROTECTS",
    )]))
}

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
        return Some(unsupported(
            Some("TB-IMP-CHOICE"),
            "A second alive Imp at night is not implemented. Storyteller, decide. / 夜晚有第二名存活的小恶魔尚未实现。请说书人裁定。",
        ));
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
    if target.life == Life::Dead || imp.poisoned_by.is_some() || target.protected_by.is_some() {
        return None;
    }
    if target.is("soldier") {
        if target.poisoned_by.is_some() {
            return Some(unsupported(
                Some("TB-SOLDIER-MALFUNCTION"),
                "The Imp attacks a poisoned Soldier: not implemented. Storyteller, decide. / 小恶魔攻击中毒的士兵：尚未实现。请说书人裁定。",
            ));
        }
        // TB-SOLDIER-SAFE: the attack is recorded, and nothing happens.
        return None;
    }
    if target.is("mayor") && target.poisoned_by.is_none() {
        return Some(unsupported(
            Some("TB-MAYOR-REDIRECT"),
            "The Imp attacks the Mayor: whether another player dies instead is not implemented. Storyteller, decide. / 小恶魔攻击市长：是否由另一名玩家代替死亡尚未实现。请说书人裁定。",
        ));
    }
    Some(
        match died(state, target, "TB-IMP-KILLS", target.id == imp.id) {
            Ok((events, _)) => Step::Commit(events),
            Err(stop) => stop,
        },
    )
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
        .find(|p| p.is("scarletwoman") && p.life == Life::Alive && p.poisoned_by.is_none())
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
    let (imp, target) = state.attack.as_ref()?;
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
/// (TB-POISONER-ENDS). With `self_kill` the Imp died of their own attack, and
/// while a Minion is alive the Imp's own rule picks the new Imp
/// (TB-IMP-SELF-KILL). Returns the events and whether the game was won.
fn died(
    state: &State,
    player: &PlayerState,
    cause: &str,
    self_kill: bool,
) -> Result<(Vec<EventDraft<Event>>, bool), TbStep> {
    if state
        .players
        .iter()
        .any(|p| p.protected_by.as_ref() == Some(&player.id))
    {
        return Err(unsupported(
            Some("TB-MONK-ENDS"),
            "The Monk dies while their protection is in effect: its end is not implemented. Storyteller, decide. / 僧侣在其保护生效期间死亡：保护的终止尚未实现。请说书人裁定。",
        ));
    }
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
    if replaced && after == 2 {
        return Err(unsupported(
            Some("TB-IMP-SELF-KILL"),
            "The Imp kills themself leaving two players alive while a Minion is alive: whether evil has won before a Minion becomes the Imp is not settled. Storyteller, decide. / 小恶魔自杀后仅剩两名存活玩家且有存活的爪牙：在爪牙成为小恶魔之前邪恶阵营是否已获胜尚未确定。请说书人裁定。",
        ));
    }
    // Good wins once no alive player's actual character is a Demon
    // (GEN-END-GOOD-WINS, GEN-END-EVERY-DEMON); evil at two alive
    // (GEN-END-EVIL-WINS); good if both (GEN-END-BOTH-MET).
    let good = demon
        && !replaced
        && !state
            .players
            .iter()
            .any(|p| p.id != player.id && p.life == Life::Alive && State::is_demon(p));
    let evil = after == 2;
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
    for character in order {
        if *character == "imp"
            && let Some(step) = new_imp_step(state)
        {
            return step;
        }
        if *character == "scarletwoman" && state.scarlet_woman_to_tell.is_some() {
            return unsupported(
                Some("TB-SCARLETWOMAN-TOLD-NEW-DEMON"),
                "Telling the Scarlet Woman she became the Demon is not implemented. Storyteller, decide. / 告知红唇女郎她已成为恶魔尚未实现。请说书人裁定。",
            );
        }
        for player in state.players.iter() {
            if player.wakes_as() != *character {
                continue;
            }
            if player.life == Life::Dead {
                if *character == "ravenkeeper" && state.died_tonight.contains(&player.id) {
                    return unsupported(
                        Some("TB-RAVENKEEPER-WAKES"),
                        "The Ravenkeeper died tonight; their ability is not implemented. Storyteller, decide. / 守鸦人今晚死亡；其能力尚未实现。请说书人裁定。",
                    );
                }
                // A dead player is not woken (GEN-DEATH-NOT-WOKEN).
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
                "empath" | "spy" | "chef" | "investigator" | "washerwoman" | "librarian"
                | "butler" => None,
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
    if state.players.iter().any(|p| p.protected_by.is_some()) {
        return unsupported(
            Some("TB-MONK-ENDS"),
            "The Monk's protection ending at dawn is not implemented. Storyteller, decide. / 僧侣的保护在黎明终止尚未实现。请说书人裁定。",
        );
    }
    let mut events = vec![EventDraft::new(
        Event::Phase(PhaseEvent::Dawn { night }),
        "GEN-PHASE-DAWN",
    )];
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
    if nominee.wakes_as() == "virgin" && !nominee.is("virgin") {
        return Some(unsupported(
            Some("TB-VIRGIN-LOSES-ABILITY"),
            "The Drunk who thinks they are the Virgin was nominated; this is not implemented. Storyteller, decide. / 以为自己是贞洁者的酒鬼被提名；尚未实现。请说书人裁定。",
        ));
    }
    // A dead Virgin has no ability (GEN-DEATH-LOSES-ABILITY).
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
    if nominee.poisoned_by.is_some() {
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
    if today.ended || today.executed {
        return close_eyes(day + 1);
    }
    let Some((player, _)) = &today.about_to_die else {
        // Nobody is executed; the day ends at the next dusk signal
        // (GEN-EXEC-ENDS-DAY), which is where the Mayor's win is checked.
        if alive(state) == 3
            && state
                .players
                .iter()
                .any(|p| p.is("mayor") && p.life == Life::Alive)
        {
            return unsupported(
                Some("TB-MAYOR-WIN"),
                "Three players are alive with the Mayor and nobody was executed; the Mayor's win is not implemented. Storyteller, decide. / 市长存活、三名玩家存活且今天无人被处决；市长的获胜尚未实现。请说书人裁定。",
            );
        }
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
        if target.is("saint") && target.poisoned_by.is_none() {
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
    let mut events = vec![EventDraft::new(
        Event::Vote(VoteEvent::VoteTallied {
            nominee: nominee.clone(),
            voters: voters.to_vec(),
            votes,
            needed,
        }),
        "GEN-VOTE-COUNT",
    )];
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
    let today = &state.today;
    let no_longer = |player: &PlayerId, rule: &str| {
        EventDraft::new(
            Event::Execution(ExecutionEvent::NoLongerAboutToDie {
                player: player.clone(),
            }),
            rule,
        )
    };
    if votes >= needed && today.highest.is_none_or(|highest| votes > highest) {
        events.push(EventDraft::new(
            Event::Execution(ExecutionEvent::AboutToDie {
                player: nominee.clone(),
                votes,
            }),
            "GEN-EXEC-ABOUT-TO-DIE",
        ));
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
    state
        .player(player)
        .is_some_and(|p| p.poisoned_by.is_some())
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
            Answer::Nomination(NominationAnswer::OpenNominations)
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
            | Answer::GameEnd(_) => mismatched(),
        },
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
                state.minion_registrations.clear();
                state.character_registrations.clear();
                state.attack = None;
                state.new_imp = None;
                state.died_tonight.clear();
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
            Event::Vote(VoteEvent::VoteTallied { votes, .. }) => {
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
            Event::Execution(ExecutionEvent::Executed { .. }) => state.today.executed = true,
            Event::Death(DeathEvent::Died { player }) => {
                if let Some(dead) = state.player_mut(player) {
                    dead.life = Life::Dead;
                    dead.vote_token = true;
                }
                if let Phase::Night(_) = state.phase {
                    state.died_tonight.push(player.clone());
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
                state.choices.push(Choice {
                    chooser: monk.clone(),
                    target: target.clone(),
                    resolved: false,
                });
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
            Event::Virgin(VirginEvent::NominatorExecutedByVirgin { .. }) => {
                if let Phase::Day(day, _) = state.phase {
                    state.phase = Phase::Day(day, Nominations::Closed);
                }
                state.today.executed = true;
            }
            Event::Virgin(VirginEvent::VirginLostAbility { virgin }) => {
                state.spent_virgins.insert(virgin.clone());
            }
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
                state.choices.push(Choice {
                    chooser: poisoner.clone(),
                    target: target.clone(),
                    resolved: false,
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
            ) => {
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
            Prompt::GameEnd(GameEndPrompt::AnnounceWin { team }) => {
                let Answer::GameEnd(GameEndAnswer::WinAnnounced) = answer else {
                    return mismatched();
                };
                one(Event::GameEnd(GameEndEvent::WinAnnounced { team: *team }))
            }
            // Never asked: D72 settles it (GEN-END-PENDING-AT-WIN).
            Prompt::GameEnd(GameEndPrompt::PendingAtWin { .. }) => mismatched(),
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
                check_one_of_two(state, options, shown)?;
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
                        check_one_of_two(state, options, shown)?;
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
                    | Answer::GameEnd(_) => mismatched(),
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
                        check_one_of_two(state, options, shown)?;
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
                    | Answer::GameEnd(_) => mismatched(),
                }
            }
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
