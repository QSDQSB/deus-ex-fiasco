//! Bad Moon Rising: its foundation (D-arch-bmr-ruleset).
//!
//! The ruleset checks a setup's characters against the script and gives each
//! player the alignment their character's type starts with
//! (GEN-TYPE-BMR-CHARACTERS, GEN-TYPE-STARTING-ALIGNMENT). It plays no rule
//! past setup yet: from the first step it stops with `Step::Unsupported`, so
//! no event is ever committed and no decision asked. Each character's rules are
//! added through the roles, against the words in `vocabulary/`.

pub mod vocabulary;

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use clocktower_domain::{Decision, EventDraft, EventEntry, GameConfig, Status};
use clocktower_engine::{Ruleset, Step};
use serde::{Deserialize, Serialize};
use vocabulary::*;

/// How a game ended (GEN-END-TEAM-WINS): the general rule's word.
pub use crate::tb::Outcome;

pub struct Bmr;

/// The characters of Bad Moon Rising with the type of each, by id, as
/// `script-tool-roles` gives them for edition `bmr` (GEN-TYPE-BMR-CHARACTERS).
const SCRIPT: [(&str, CharacterType); 30] = [
    ("grandmother", CharacterType::Townsfolk),
    ("sailor", CharacterType::Townsfolk),
    ("chambermaid", CharacterType::Townsfolk),
    ("innkeeper", CharacterType::Townsfolk),
    ("gambler", CharacterType::Townsfolk),
    ("exorcist", CharacterType::Townsfolk),
    ("gossip", CharacterType::Townsfolk),
    ("courtier", CharacterType::Townsfolk),
    ("professor", CharacterType::Townsfolk),
    ("minstrel", CharacterType::Townsfolk),
    ("tealady", CharacterType::Townsfolk),
    ("fool", CharacterType::Townsfolk),
    ("pacifist", CharacterType::Townsfolk),
    ("goon", CharacterType::Outsider),
    ("lunatic", CharacterType::Outsider),
    ("tinker", CharacterType::Outsider),
    ("moonchild", CharacterType::Outsider),
    ("godfather", CharacterType::Minion),
    ("devilsadvocate", CharacterType::Minion),
    ("assassin", CharacterType::Minion),
    ("mastermind", CharacterType::Minion),
    ("pukka", CharacterType::Demon),
    ("shabaloth", CharacterType::Demon),
    ("po", CharacterType::Demon),
    ("zombuul", CharacterType::Demon),
    ("matron", CharacterType::Traveller),
    ("judge", CharacterType::Traveller),
    ("apprentice", CharacterType::Traveller),
    ("bishop", CharacterType::Traveller),
    ("voudon", CharacterType::Traveller),
];

/// Bad Moon Rising's characters with the type of each, by id, sorted
/// (GEN-TYPE-BMR-CHARACTERS).
pub fn characters() -> Vec<(CharacterId, CharacterType)> {
    let mut characters: Vec<_> = SCRIPT
        .iter()
        .map(|(id, kind)| (CharacterId((*id).to_string()), *kind))
        .collect();
    characters.sort();
    characters
}

fn character_type(character: &CharacterId) -> Option<CharacterType> {
    SCRIPT
        .iter()
        .find(|(id, _)| *id == character.0)
        .map(|(_, kind)| *kind)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Event {
    Phase(PhaseEvent),
    Nomination(NominationEvent),
    Vote(VoteEvent),
    Execution(ExecutionEvent),
    Death(DeathEvent),
    Ability(AbilityEvent),
    Innkeeper(InnkeeperEvent),
    Pukka(PukkaEvent),
    Fool(FoolEvent),
    Zombuul(ZombuulEvent),
    GameEnd(GameEndEvent),
    Override(OverrideEvent),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Prompt {
    Phase(PhasePrompt),
    Nomination(NominationPrompt),
    Vote(VotePrompt),
    Ability(AbilityPrompt),
    Innkeeper(InnkeeperPrompt),
    Pukka(PukkaPrompt),
    Zombuul(ZombuulPrompt),
    GameEnd(GameEndPrompt),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Answer {
    Phase(PhaseAnswer),
    Nomination(NominationAnswer),
    Vote(VoteAnswer),
    Ability(AbilityAnswer),
    Innkeeper(InnkeeperAnswer),
    Pukka(PukkaAnswer),
    Zombuul(ZombuulAnswer),
    GameEnd(GameEndAnswer),
}

/// A player as set up: nothing past setup is played yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerState {
    id: PlayerId,
    character: CharacterId,
    alignment: Alignment,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    /// In seat order.
    players: Vec<PlayerState>,
}

const NOTHING_PLAYED: &str = "No rule of Bad Moon Rising past setup is implemented yet; the game cannot be played on. / 黯月初升尚未实现开局设置之后的任何规则；游戏无法继续进行。";

impl Ruleset for Bmr {
    const ID: &'static str = "bmr";
    const VERSION: &'static str = "2026-12-18";

    type Setup = Setup;
    type State = State;
    type Event = Event;
    type Prompt = Prompt;
    type Answer = Answer;
    type Outcome = Outcome;
    type Change = Change;
    type View = View;

    /// Only the characters are checked (GEN-TYPE-BMR-CHARACTERS) and the
    /// starting alignments set (GEN-TYPE-STARTING-ALIGNMENT). The other rules
    /// of setup (counts, duplicates, the number of players) are not
    /// implemented for this script, and nothing is played past setup.
    fn init(config: &GameConfig, setup: &Setup) -> Result<State, Vec<String>> {
        let mut problems = Vec::new();
        let mut seated: Vec<_> = config.players.iter().collect();
        seated.sort_by_key(|player| player.seat);
        let mut players = Vec::new();
        for player in seated {
            let Some(character) = setup.characters.get(&player.id) else {
                problems.push(format!(
                    "{} has no character. / {} 没有角色。",
                    player.id, player.id
                ));
                continue;
            };
            let alignment = match character_type(character) {
                None => {
                    problems.push(format!(
                        "{} is not a Bad Moon Rising character (GEN-TYPE-BMR-CHARACTERS). / {} 不是黯月初升的角色（GEN-TYPE-BMR-CHARACTERS）。",
                        character.0, character.0
                    ));
                    continue;
                }
                Some(CharacterType::Townsfolk | CharacterType::Outsider) => Alignment::Good,
                Some(CharacterType::Minion | CharacterType::Demon) => Alignment::Evil,
                // A Fabled is never a player's character (GEN-TYPE-FABLED); no
                // character of the script has that type.
                Some(CharacterType::Fabled) => {
                    problems.push(format!(
                        "{} is a Fabled, which is not a player's character (GEN-TYPE-FABLED). / {} 是传奇角色，不是玩家的角色（GEN-TYPE-FABLED）。",
                        character.0, character.0
                    ));
                    continue;
                }
                // Chosen by the Storyteller, not by the type (GEN-TYPE-TRAVELLER-CHOSEN).
                Some(CharacterType::Traveller) => {
                    problems.push(format!(
                        "{} is a Traveller; Travellers are not implemented (GEN-TYPE-TRAVELLER-CHOSEN). / {} 是旅行者；旅行者尚未实现（GEN-TYPE-TRAVELLER-CHOSEN）。",
                        character.0, character.0
                    ));
                    continue;
                }
            };
            players.push(PlayerState {
                id: player.id.clone(),
                character: character.clone(),
                alignment,
            });
        }
        for id in setup.characters.keys() {
            if !config.players.iter().any(|player| &player.id == id) {
                problems.push(format!(
                    "{id} is not a player of the game. / {id} 不是本局玩家。"
                ));
            }
        }
        if problems.is_empty() {
            Ok(State { players })
        } else {
            Err(problems)
        }
    }

    /// No event can be committed yet: `step` commits nothing and no decision
    /// is ever asked. An arm does nothing only while no code emits its event;
    /// each arm lands together with the code that first emits it.
    fn apply(_state: &mut State, entry: &EventEntry<Event>) {
        match &entry.event {
            Event::Phase(_)
            | Event::Nomination(_)
            | Event::Vote(_)
            | Event::Execution(_)
            | Event::Death(_)
            | Event::Ability(_)
            | Event::Innkeeper(_)
            | Event::Pukka(_)
            | Event::Fool(_)
            | Event::Zombuul(_)
            | Event::GameEnd(_)
            | Event::Override(_) => {}
        }
    }

    fn step(_state: &State) -> Step<Event, Prompt, Outcome> {
        Step::Unsupported {
            rule: None,
            message: NOTHING_PLAYED.into(),
        }
    }

    fn answer(
        _state: &State,
        _decision: &Decision<Prompt>,
        _answer: &Answer,
    ) -> Result<Vec<EventDraft<Event>>, String> {
        Err(NOTHING_PLAYED.into())
    }

    fn manual_override(
        _state: &State,
        _status: Status,
        _change: &Change,
    ) -> Result<Vec<EventDraft<Event>>, String> {
        Err("Overrides are not implemented for Bad Moon Rising (GEN-OVERRIDE-ACT). / 黯月初升尚未实现手动覆盖（GEN-OVERRIDE-ACT）。".into())
    }

    fn view(state: &State) -> View {
        let alive = u32::try_from(state.players.len()).unwrap_or(u32::MAX);
        View {
            players: state
                .players
                .iter()
                .map(|player| PlayerView {
                    player: player.id.clone(),
                    character: player.character.clone(),
                    alignment: player.alignment,
                    life: Life::Alive,
                    shown: TownSquareLife::Alive,
                    drunk: false,
                    poisoned: false,
                    protected: false,
                    statuses: Vec::new(),
                })
                .collect(),
            phase: PhaseView::Setup,
            alive,
            votes_needed: alive.div_ceil(2),
            block: None,
            told: Vec::new(),
            rulings: Vec::new(),
        }
    }
}
