//! The mock context (`specs/phase2/proposition-language.md` §8.1): a scenario
//! states a small world outright. It is derived from no rule and says nothing
//! about the real game. What it does not state it does not hold: nothing is
//! filled in from anything else.

use crate::ast::{Alignment, CharacterId, CharacterType, DeterminationId, TimeRef};
use crate::context::{
    ExternalFact, ExternalGroup, Lookup, MomentLookup, SemanticContext, SnapshotRef,
};
use crate::validate::is_name;
use crate::vocabulary::{Bilingual, Determination, Script, Vocabulary};
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use clocktower_domain::{Player, PlayerId, Seq};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Scenario {
    /// The history id.
    pub game: String,
    /// The length of the log; every moment's `seq` is below it.
    pub state_version: Seq,
    /// When false, a moment this scenario does not list is not known, instead
    /// of not having happened.
    pub history_complete: bool,
    /// Log entries that exist but are not on this snapshot's branch.
    #[serde(default)]
    pub left_entries: Vec<Seq>,
    pub script: Script,
    pub players: Vec<Player>,
    /// In ascending `seq`; the last one is "now".
    pub moments: Vec<Moment>,
    #[serde(default)]
    pub determinations: Vec<ScenarioDetermination>,
    #[serde(default)]
    pub facts: BTreeMap<String, ExternalFact>,
    #[serde(default)]
    pub groups: BTreeMap<String, ExternalGroup>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Moment {
    pub seq: Seq,
    /// The `dawn` and `dusk` references that mean this moment.
    #[serde(default)]
    pub marks: Vec<TimeRef>,
    pub players: BTreeMap<PlayerId, PlayerFacts>,
}

/// What the scenario states about one player at one moment. Each field is on
/// its own: an absent one is a fact the context does not hold.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlayerFacts {
    #[serde(default)]
    pub character: Option<CharacterId>,
    #[serde(default)]
    pub alignment: Option<Alignment>,
    #[serde(default)]
    pub alive: Option<bool>,
    #[serde(default)]
    pub perceived_character: Option<CharacterId>,
    #[serde(default)]
    pub apparently_alive: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScenarioDetermination {
    pub id: DeterminationId,
    pub label: Bilingual,
    #[serde(default)]
    pub registers: BTreeMap<PlayerId, Registers>,
}

/// What one determination settles about one player. An aspect it does not
/// list is one it settles nothing about.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Registers {
    #[serde(default)]
    pub character: Option<Registration<CharacterId>>,
    #[serde(default, rename = "type")]
    pub character_type: Option<Registration<CharacterType>>,
    #[serde(default)]
    pub alignment: Option<Registration<Alignment>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Registration<T> {
    /// Settled.
    Decided(T),
    /// A decision is pending, with these options.
    Open(Vec<T>),
    /// Nothing is settled yet, and it may still be.
    Unasked,
}

impl<T: Clone> Registration<T> {
    fn lookup(&self) -> Lookup<T> {
        match self {
            Registration::Decided(value) => Lookup::Known(value.clone()),
            Registration::Open(options) => Lookup::Pending(options.clone()),
            Registration::Unasked => Lookup::Unavailable,
        }
    }
}

fn answer<T: Clone>(registration: Option<&Option<Registration<T>>>) -> Lookup<T> {
    match registration {
        Some(Some(registration)) => registration.lookup(),
        Some(None) | None => Lookup::NotApplicable,
    }
}

impl Scenario {
    /// Why this scenario contradicts itself, if it does. A scenario is a test
    /// input written by a developer, so the reasons are in English only.
    pub fn check(&self) -> Result<(), Vec<String>> {
        let mut found = Vec::new();
        let has_player = |id: &PlayerId| self.players.iter().any(|player| &player.id == id);
        let has_character = |id: &CharacterId| self.script.characters.contains_key(id);

        if !is_name(&self.script.id) {
            found.push(format!(
                "the script id \"{}\" is not a name",
                self.script.id
            ));
        }
        for character in self.script.characters.keys() {
            if !is_name(&character.0) {
                found.push(format!("the character id \"{character}\" is not a name"));
            }
        }
        for (index, player) in self.players.iter().enumerate() {
            if !is_name(&player.id.0) {
                found.push(format!("the player id \"{}\" is not a name", player.id));
            }
            let earlier = || self.players.iter().take(index);
            if earlier().any(|other| other.id == player.id) {
                found.push(format!("player {} is listed twice", player.id));
            }
            if earlier().any(|other| other.seat == player.seat) {
                found.push(format!("seat {} is taken twice", player.seat));
            }
        }

        if self.moments.is_empty() {
            found.push(String::from("there is no moment"));
        }
        let mut previous: Option<Seq> = None;
        for moment in &self.moments {
            if previous.is_some_and(|earlier| earlier >= moment.seq) {
                found.push(format!("moment {} is out of order", moment.seq));
            }
            previous = Some(moment.seq);
            if moment.seq >= self.state_version {
                found.push(format!(
                    "moment {} is not below the state version {}",
                    moment.seq, self.state_version
                ));
            }
            for mark in &moment.marks {
                match mark {
                    TimeRef::Dawn(0) | TimeRef::Dusk(0) => found.push(format!(
                        "moment {} is marked with night or day 0",
                        moment.seq
                    )),
                    TimeRef::Dawn(_) | TimeRef::Dusk(_) => {}
                    TimeRef::Now | TimeRef::Entry(_) => found.push(format!(
                        "moment {} has a mark that is not a dawn or a dusk",
                        moment.seq
                    )),
                }
            }
            for (player, facts) in &moment.players {
                if !has_player(player) {
                    found.push(format!(
                        "moment {} names player {player}, who is not in the game",
                        moment.seq
                    ));
                }
                for character in [&facts.character, &facts.perceived_character]
                    .into_iter()
                    .flatten()
                {
                    if !has_character(character) {
                        found.push(format!(
                            "moment {} names the character {character}, which the script does not have",
                            moment.seq
                        ));
                    }
                }
            }
        }
        for entry in &self.left_entries {
            if *entry >= self.state_version {
                found.push(format!(
                    "the left entry {entry} is not below the state version {}",
                    self.state_version
                ));
            }
            if self.moments.iter().any(|moment| moment.seq == *entry) {
                found.push(format!("entry {entry} is both a moment and a left entry"));
            }
        }

        for (index, determination) in self.determinations.iter().enumerate() {
            let id = &determination.id;
            if !is_name(&id.0) {
                found.push(format!("the determination id \"{id}\" is not a name"));
            }
            if self
                .determinations
                .iter()
                .take(index)
                .any(|other| &other.id == id)
            {
                found.push(format!("determination {id} is listed twice"));
            }
            for (player, registers) in &determination.registers {
                if !has_player(player) {
                    found.push(format!(
                        "determination {id} names player {player}, who is not in the game"
                    ));
                }
                let empty = matches!(&registers.character, Some(Registration::Open(o)) if o.is_empty())
                    || matches!(&registers.character_type, Some(Registration::Open(o)) if o.is_empty())
                    || matches!(&registers.alignment, Some(Registration::Open(o)) if o.is_empty());
                if empty {
                    found.push(format!(
                        "determination {id} has an open registration of player {player} with no option"
                    ));
                }
                let named: Vec<&CharacterId> = match &registers.character {
                    Some(Registration::Decided(character)) => Vec::from([character]),
                    Some(Registration::Open(options)) => options.iter().collect(),
                    Some(Registration::Unasked) | None => Vec::new(),
                };
                for character in named {
                    if !has_character(character) {
                        found.push(format!(
                            "determination {id} names the character {character}, which the script does not have"
                        ));
                    }
                }
            }
        }

        for name in self.facts.keys() {
            if !is_name(name) {
                found.push(format!("the fact name \"{name}\" is not a name"));
            }
        }
        for (name, group) in &self.groups {
            if !is_name(name) {
                found.push(format!("the group name \"{name}\" is not a name"));
            }
            for player in group.members.iter().chain(&group.non_members) {
                if !has_player(player) {
                    found.push(format!(
                        "group {name} names player {player}, who is not in the game"
                    ));
                }
            }
            for player in &group.members {
                if group.non_members.contains(player) {
                    found.push(format!(
                        "group {name} lists player {player} as a member and as not a member"
                    ));
                }
            }
        }

        if found.is_empty() { Ok(()) } else { Err(found) }
    }

    fn facts(&self, player: &PlayerId, moment: Seq) -> Option<&PlayerFacts> {
        self.moments
            .iter()
            .find(|held| held.seq == moment)
            .and_then(|held| held.players.get(player))
    }

    fn fact_of<T: Clone>(
        &self,
        player: &PlayerId,
        moment: Seq,
        field: impl Fn(&PlayerFacts) -> &Option<T>,
    ) -> Lookup<T> {
        match self.facts(player, moment).map(field) {
            Some(Some(value)) => Lookup::Known(value.clone()),
            Some(None) | None => Lookup::Unavailable,
        }
    }

    fn registers(&self, player: &PlayerId, determination: &DeterminationId) -> Option<&Registers> {
        self.determinations
            .iter()
            .find(|held| &held.id == determination)
            .and_then(|held| held.registers.get(player))
    }
}

impl SemanticContext for Scenario {
    fn snapshot(&self) -> SnapshotRef {
        SnapshotRef {
            game: self.game.clone(),
            state_version: self.state_version,
        }
    }

    fn vocabulary(&self) -> Vocabulary {
        Vocabulary {
            players: self.players.clone(),
            script: self.script.clone(),
            determinations: self
                .determinations
                .iter()
                .map(|held| Determination {
                    id: held.id.clone(),
                    label: held.label.clone(),
                })
                .collect(),
        }
    }

    fn moment(&self, at: TimeRef) -> MomentLookup {
        match at {
            TimeRef::Now => match self.moments.last() {
                Some(last) => MomentLookup::At(last.seq),
                None => MomentLookup::Unavailable,
            },
            TimeRef::Dawn(_) | TimeRef::Dusk(_) => {
                let mut marked = self
                    .moments
                    .iter()
                    .filter(|moment| moment.marks.contains(&at));
                match (marked.next(), marked.next()) {
                    (Some(only), None) => MomentLookup::At(only.seq),
                    (Some(_), Some(_)) => MomentLookup::Ambiguous,
                    (None, _) if self.history_complete => MomentLookup::NotReached,
                    (None, _) => MomentLookup::Unavailable,
                }
            }
            TimeRef::Entry(seq) => {
                if self.moments.iter().any(|moment| moment.seq == seq) {
                    MomentLookup::At(seq)
                } else if self.left_entries.contains(&seq) {
                    MomentLookup::NotOnBranch
                } else if seq >= self.state_version {
                    MomentLookup::NotReached
                } else {
                    MomentLookup::Unavailable
                }
            }
        }
    }

    fn character(&self, player: &PlayerId, moment: Seq) -> Lookup<CharacterId> {
        self.fact_of(player, moment, |facts| &facts.character)
    }

    fn perceived_character(&self, player: &PlayerId, moment: Seq) -> Lookup<CharacterId> {
        self.fact_of(player, moment, |facts| &facts.perceived_character)
    }

    fn alignment(&self, player: &PlayerId, moment: Seq) -> Lookup<Alignment> {
        self.fact_of(player, moment, |facts| &facts.alignment)
    }

    fn alive(&self, player: &PlayerId, moment: Seq) -> Lookup<bool> {
        self.fact_of(player, moment, |facts| &facts.alive)
    }

    fn apparently_alive(&self, player: &PlayerId, moment: Seq) -> Lookup<bool> {
        self.fact_of(player, moment, |facts| &facts.apparently_alive)
    }

    fn registered_character(
        &self,
        player: &PlayerId,
        determination: &DeterminationId,
    ) -> Lookup<CharacterId> {
        answer(
            self.registers(player, determination)
                .map(|held| &held.character),
        )
    }

    fn registered_type(
        &self,
        player: &PlayerId,
        determination: &DeterminationId,
    ) -> Lookup<CharacterType> {
        answer(
            self.registers(player, determination)
                .map(|held| &held.character_type),
        )
    }

    fn registered_alignment(
        &self,
        player: &PlayerId,
        determination: &DeterminationId,
    ) -> Lookup<Alignment> {
        answer(
            self.registers(player, determination)
                .map(|held| &held.alignment),
        )
    }

    fn fact(&self, name: &str) -> Option<ExternalFact> {
        self.facts.get(name).cloned()
    }

    fn group(&self, name: &str) -> Option<ExternalGroup> {
        self.groups.get(name).cloned()
    }
}
