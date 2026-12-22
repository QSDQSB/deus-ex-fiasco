//! The ruleset's internal state (D55): each player's actual character, what
//! they think they are, actual alignment and life, kept as separate fields,
//! and what the current night has recorded so far. Fixtures see it only
//! through [`View`].

use super::vocabulary::*;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use clocktower_domain::GameConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Team {
    Townsfolk,
    Outsider,
    Minion,
    Demon,
    Traveller,
}

/// Trouble Brewing's characters and their character types, as
/// script-tool-roles lists them under edition `tb` (GEN-TYPE-TB-CHARACTERS).
/// No Traveller is implemented, so a setup with one is refused.
const SCRIPT: [(&str, Team); 27] = [
    ("chef", Team::Townsfolk),
    ("investigator", Team::Townsfolk),
    ("washerwoman", Team::Townsfolk),
    ("librarian", Team::Townsfolk),
    ("empath", Team::Townsfolk),
    ("fortuneteller", Team::Townsfolk),
    ("undertaker", Team::Townsfolk),
    ("monk", Team::Townsfolk),
    ("slayer", Team::Townsfolk),
    ("soldier", Team::Townsfolk),
    ("ravenkeeper", Team::Townsfolk),
    ("mayor", Team::Townsfolk),
    ("virgin", Team::Townsfolk),
    ("butler", Team::Outsider),
    ("drunk", Team::Outsider),
    ("recluse", Team::Outsider),
    ("saint", Team::Outsider),
    ("poisoner", Team::Minion),
    ("spy", Team::Minion),
    ("scarletwoman", Team::Minion),
    ("baron", Team::Minion),
    ("imp", Team::Demon),
    ("thief", Team::Traveller),
    ("bureaucrat", Team::Traveller),
    ("gunslinger", Team::Traveller),
    ("beggar", Team::Traveller),
    ("scapegoat", Team::Traveller),
];

fn team(character: &CharacterId) -> Option<Team> {
    SCRIPT
        .iter()
        .find(|(id, _)| *id == character.0)
        .map(|(_, team)| *team)
}

/// Whether `character` is one of the script's Townsfolk.
pub fn is_townsfolk(character: &CharacterId) -> bool {
    team(character) == Some(Team::Townsfolk)
}

/// Whether `character` is one of the script's Minions.
pub fn is_minion(character: &CharacterId) -> bool {
    team(character) == Some(Team::Minion)
}

/// Whether `character` is one of the script's Demons.
pub fn is_demon(character: &CharacterId) -> bool {
    team(character) == Some(Team::Demon)
}

/// Whether `character` is one of the script's Outsiders.
pub fn is_outsider(character: &CharacterId) -> bool {
    team(character) == Some(Team::Outsider)
}

/// Every character of the script with its type, by id, sorted
/// (GEN-TYPE-TB-CHARACTERS). Read-only, and about the script alone: it says
/// nothing of any game, of who has a character, or of how a player registers.
pub fn characters() -> Vec<(CharacterId, CharacterType)> {
    let mut characters: Vec<(CharacterId, CharacterType)> = SCRIPT
        .iter()
        .map(|(id, team)| {
            let kind = match team {
                Team::Townsfolk => CharacterType::Townsfolk,
                Team::Outsider => CharacterType::Outsider,
                Team::Minion => CharacterType::Minion,
                Team::Demon => CharacterType::Demon,
                Team::Traveller => CharacterType::Traveller,
            };
            (CharacterId(String::from(*id)), kind)
        })
        .collect();
    characters.sort();
    characters
}

/// The script's characters of the `wanted` types, and `plus`, by id, sorted.
fn script_characters(wanted: &[Team], plus: Option<&str>) -> Vec<CharacterId> {
    let mut characters: Vec<CharacterId> = SCRIPT
        .iter()
        .filter(|(_, team)| wanted.contains(team))
        .map(|(id, _)| *id)
        .chain(plus)
        .map(|id| CharacterId(String::from(id)))
        .collect();
    characters.sort();
    characters
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerState {
    pub id: PlayerId,
    pub character: CharacterId,
    pub thinks: Option<PerceivedCharacter>,
    pub alignment: Alignment,
    pub life: Life,
    pub poisoned_by: Option<PlayerId>,
    /// The Monk whose protection this player has tonight (TB-MONK-PROTECTS).
    pub protected_by: Option<PlayerId>,
    /// Poisoned, or protected, by the Storyteller's override, until another
    /// override removes it (D93); apart from any ability's, which ends as its
    /// rule says.
    pub poisoned_by_override: bool,
    pub protected_by_override: bool,
    /// Whether a dead player still has their vote token (GEN-DEATH-DIES,
    /// GEN-DEATH-ONE-VOTE). Meaningless while alive.
    pub vote_token: bool,
}

impl PlayerState {
    /// Whether they are poisoned, whatever the cause (D93).
    pub fn is_poisoned(&self) -> bool {
        self.poisoned_by.is_some() || self.poisoned_by_override
    }

    /// Whether they are protected as the Monk protects, whatever the cause (D93).
    pub fn is_protected(&self) -> bool {
        self.protected_by.is_some() || self.protected_by_override
    }

    /// Whether their actual character is `character`.
    pub fn is(&self, character: &str) -> bool {
        self.character.0 == character
    }

    /// The character whose place in the night order wakes them: what they
    /// think they are for the Drunk (TB-DRUNK-ACTS-AS-TOWNSFOLK), otherwise
    /// their character.
    pub fn wakes_as(&self) -> &str {
        match &self.thinks {
            Some(PerceivedCharacter(townsfolk)) => &townsfolk.0,
            None => &self.character.0,
        }
    }
}

/// A Poisoner's or Monk's choice this night, and whether its effect was
/// committed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub chooser: PlayerId,
    pub target: PlayerId,
    pub resolved: bool,
}

/// Where the game stands between nights and days (GEN-PHASE-ALTERNATE).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Before the dusk of night 1.
    Start,
    /// From the dusk of this night to its dawn.
    Night(u32),
    /// From the dawn of the night of the same number.
    Day(u32, Nominations),
}

/// Where a day's nominations stand (GEN-NOM-OPEN, GEN-NOM-CLOSE).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nominations {
    NotOpened,
    Open,
    /// A nomination was made and the vote on it has not ended
    /// (GEN-NOM-ONE-AT-A-TIME).
    AwaitingVote,
    Closed,
}

/// What has happened today, from dawn on (GEN-NOM-ONCE-EACH,
/// GEN-EXEC-ABOUT-TO-DIE, GEN-EXEC-ONE-PER-DAY, GEN-EXEC-ENDS-DAY).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Today {
    pub nominators: Vec<PlayerId>,
    /// In the order nominated; while a vote is awaited, its nominee is last.
    pub nominees: Vec<PlayerId>,
    /// The highest vote count of any nominee today.
    pub highest: Option<u32>,
    /// Each vote today, as (votes, the threshold it was counted against).
    pub tallies: Vec<(u32, u32)>,
    /// The player about to die, with their vote count.
    pub about_to_die: Option<(PlayerId, u32)>,
    pub executed: Option<PlayerId>,
    /// The executed player, once that execution killed them
    /// (TB-UNDERTAKER-EXECUTION-ONLY). Kept through the night that follows.
    pub died_by_execution: Option<PlayerId>,
    pub ended: bool,
    /// The Slayer's shot today, as (Slayer, target), from the choice until
    /// the ability is spent (TB-SLAYER-CHOICE, TB-SLAYER-SPENT).
    pub shot: Option<(PlayerId, PlayerId)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    /// In seat order; each next player sits clockwise of the one before (D61).
    pub players: Vec<PlayerState>,
    pub phase: Phase,
    /// Whether Minion info and Demon info were shown on night 1.
    pub minion_info_shown: bool,
    pub demon_info_shown: bool,
    pub choices: Vec<Choice>,
    /// Players whose night action is done this night.
    pub acted: BTreeSet<PlayerId>,
    /// Players made by override a character with a first-night ability only
    /// (or the Drunk thinking they are one) once its place on night 1 had
    /// passed, or on a later night once 信息类角色行动开始 had passed: that
    /// ability does not act, and they are not woken for it
    /// (GEN-ABILITY-NEW-CHARACTER-FIRST-NIGHT-LATE). Kept until their
    /// character changes again.
    pub first_night_ability_lapsed: BTreeSet<PlayerId>,
    /// Players made by override a character with a first-night information
    /// ability only (or the Drunk thinking they are one) by day, or on a
    /// night other than the first before 信息类角色行动开始 had passed, with
    /// the night on which that ability acts at that place
    /// (GEN-ABILITY-NEW-CHARACTER-INFORMATION-PLACE). Read only on that
    /// night; kept until their character changes again.
    pub information_place_due: BTreeMap<PlayerId, u32>,
    /// The order the Storyteller decided tonight for the abilities acting at
    /// 信息类角色行动开始, first to act first
    /// (GEN-ABILITY-NEW-CHARACTER-INFORMATION-PLACE-ORDER). Cleared at dusk.
    pub information_order: Vec<PlayerId>,
    /// Each Spy or Recluse alignment registration this night, with the
    /// determination it was for.
    pub registrations: Vec<(PlayerId, RegistrationContext, RegisteredAlignment)>,
    /// Each Spy registration as a Minion or not this night
    /// (TB-INVESTIGATOR-SPY-AS-NON-MINION).
    pub minion_registrations: Vec<(PlayerId, RegistrationContext, MinionRegistration)>,
    /// Each Spy or Recluse character registration this night, with the
    /// determination it was for.
    pub character_registrations: Vec<(PlayerId, RegistrationContext, RegisteredCharacter)>,
    /// For each Chef, whether the Storyteller stated the players were told
    /// beforehand (TB-CHEF-PER-PAIR-IF-TOLD-BEFOREHAND).
    pub told_beforehand: BTreeMap<PlayerId, bool>,
    pub today: Today,
    /// The Imp's attack this night, as (Imp, target) (TB-IMP-CHOICE).
    pub attack: Option<(PlayerId, PlayerId)>,
    /// The Minion who became the Imp this night, and whether they were shown
    /// it (TB-IMP-SELF-KILL, TB-IMP-NEW-IMP-LEARNS).
    pub new_imp: Option<(PlayerId, bool)>,
    /// The player the Storyteller chose this night to die in the Mayor's
    /// place (TB-MAYOR-REDIRECT), who counts as the attack's target
    /// (TB-MAYOR-SUBSTITUTE).
    pub mayor_substitute: Option<PlayerId>,
    /// The players who died this night, in order (GEN-PHASE-DAWN-ANNOUNCE).
    pub died_tonight: Vec<PlayerId>,
    /// When each ability triggered by a death tonight is resolved, as the
    /// Storyteller chose (GEN-ABILITY-DEATH-TRIGGER-TIMING).
    pub death_triggers: Vec<(PlayerId, DeathTriggerTiming)>,
    /// A Scarlet Woman who became the Demon by day and is still to be told
    /// (TB-SCARLETWOMAN-TOLD-NEW-DEMON).
    pub scarlet_woman_to_tell: Option<PlayerId>,
    /// The team that won, once the game has ended (GEN-END-TEAM-WINS), and
    /// whether the win was announced.
    pub won: Option<Alignment>,
    pub win_announced: bool,
    /// The Butler's Master, as (Master, Butler), from the Butler's choice to
    /// the Master's end (TB-BUTLER-MASTER, TB-BUTLER-MASTER-ENDS).
    pub master: Option<(PlayerId, PlayerId)>,
    /// The Virgins who were nominated for the first time and lost their
    /// ability (TB-VIRGIN-LOSES-ABILITY).
    pub spent_virgins: BTreeSet<PlayerId>,
    /// The Slayers whose ability is spent (TB-SLAYER-SPENT).
    pub spent_slayers: BTreeSet<PlayerId>,
    /// Each Fortune Teller's Red Herring, from its choice to its end
    /// (TB-FORTUNETELLER-RED-HERRING-SETUP, TB-FORTUNETELLER-RED-HERRING-ENDS).
    pub red_herrings: BTreeMap<PlayerId, PlayerId>,
    /// Fortune Tellers whose Red Herring turned evil and who still need a new
    /// one (TB-FORTUNETELLER-RED-HERRING-TURNS-EVIL), in order, each with the
    /// player who was their Red Herring, who may not be chosen again
    /// (TB-FORTUNETELLER-RED-HERRING-RECHOICE-OPTIONS).
    pub red_herrings_to_rechoose: Vec<(PlayerId, PlayerId)>,
    /// The two players each Fortune Teller chose this night
    /// (TB-FORTUNETELLER-CHOICE).
    pub fortune_teller_choices: BTreeMap<PlayerId, [PlayerId; 2]>,
    /// Every piece of information delivered, in order. Read only by the view.
    pub told: Vec<Told>,
    /// Every ruling the Storyteller recorded, in order (GEN-ST-KEEP-RULING).
    /// Read only by the view; no rule applies it.
    pub rulings: Vec<Ruling>,
    /// Players whose character or alignment an override changed and who are
    /// still to be shown it, in order (GEN-ALIGN-LEARNS-CHANGE).
    pub changes_to_show: Vec<PlayerId>,
}

impl State {
    pub fn new(config: &GameConfig, setup: &Setup) -> Result<Self, Vec<String>> {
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
            let Some(team) = team(character) else {
                problems.push(format!(
                    "{} is not a Trouble Brewing character this engine runs. / {} 不是本引擎可运行的暗流涌动角色。",
                    character.0, character.0
                ));
                continue;
            };
            let alignment = match team {
                Team::Townsfolk | Team::Outsider => Alignment::Good,
                Team::Minion | Team::Demon => Alignment::Evil,
                // Chosen by the Storyteller, not by the type (GEN-TYPE-TRAVELLER-CHOSEN).
                Team::Traveller => {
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
                thinks: None,
                alignment,
                life: Life::Alive,
                poisoned_by: None,
                protected_by: None,
                poisoned_by_override: false,
                protected_by_override: false,
                vote_token: false,
            });
        }
        // One token of each character in the box (GEN-SETUP-NO-DUPLICATE-CHARACTERS, D85).
        for (index, player) in players.iter().enumerate() {
            if players
                .iter()
                .take(index)
                .any(|earlier| earlier.character == player.character)
            {
                problems.push(format!(
                    "{} is given to more than one player (GEN-SETUP-NO-DUPLICATE-CHARACTERS). / {} 被分配给了不止一名玩家（GEN-SETUP-NO-DUPLICATE-CHARACTERS）。",
                    player.character.0, player.character.0
                ));
            }
        }
        for id in setup.characters.keys() {
            if !config.players.iter().any(|player| &player.id == id) {
                problems.push(format!(
                    "{id} is not a player of the game. / {id} 不是本局玩家。"
                ));
            }
        }
        for record in &setup.drunk {
            check_drunk(record, setup, &mut problems);
            if let Some(player) = players.iter_mut().find(|p| p.id == record.player) {
                if player.thinks.is_some() {
                    problems.push(format!(
                        "{} has two Drunk records. / {} 有两条酒鬼记录。",
                        record.player, record.player
                    ));
                }
                player.thinks = Some(PerceivedCharacter(record.townsfolk.clone()));
            }
        }
        for player in &players {
            if player.is("drunk") && player.thinks.is_none() {
                problems.push(format!(
                    "The Townsfolk the Drunk {} thinks they are must be recorded (TB-DRUNK-SETUP). / 酒鬼 {} 需要记录其以为自己是的镇民（TB-DRUNK-SETUP）。",
                    player.id, player.id
                ));
            }
        }
        check_type_counts(config.players.len(), &players, &mut problems);
        if problems.is_empty() {
            Ok(State {
                players,
                phase: Phase::Start,
                minion_info_shown: false,
                demon_info_shown: false,
                choices: Vec::new(),
                acted: BTreeSet::new(),
                first_night_ability_lapsed: BTreeSet::new(),
                information_place_due: BTreeMap::new(),
                information_order: Vec::new(),
                registrations: Vec::new(),
                minion_registrations: Vec::new(),
                character_registrations: Vec::new(),
                told_beforehand: BTreeMap::new(),
                today: Today::default(),
                attack: None,
                new_imp: None,
                mayor_substitute: None,
                died_tonight: Vec::new(),
                death_triggers: Vec::new(),
                scarlet_woman_to_tell: None,
                won: None,
                win_announced: false,
                master: None,
                spent_virgins: BTreeSet::new(),
                spent_slayers: BTreeSet::new(),
                red_herrings: BTreeMap::new(),
                red_herrings_to_rechoose: Vec::new(),
                fortune_teller_choices: BTreeMap::new(),
                told: Vec::new(),
                rulings: Vec::new(),
                changes_to_show: Vec::new(),
            })
        } else {
            Err(problems)
        }
    }

    /// The players whose character is of `team`, in seat order.
    fn of_team(&self, wanted: Team) -> Vec<PlayerId> {
        self.players
            .iter()
            .filter(|player| team(&player.character) == Some(wanted))
            .map(|player| player.id.clone())
            .collect()
    }

    pub fn minions(&self) -> Vec<PlayerId> {
        self.of_team(Team::Minion)
    }

    pub fn demons(&self) -> Vec<PlayerId> {
        self.of_team(Team::Demon)
    }

    /// The most pairs of neighbours who register as evil that a working Chef
    /// could count at a table of `count` players: the Minions and Demons of
    /// GEN-SETUP-TYPE-COUNTS (D75), plus a Recluse, whom the Baron can put in
    /// any game, in one run of seats, which is one pair fewer than their
    /// number since the Chef is good (TB-CHEF-YBD-POSSIBLE-NUMBER, D106).
    pub fn most_chef_pairs(count: usize) -> Option<u8> {
        let row = TYPE_COUNTS.get(count.checked_sub(MIN_PLAYERS)?)?;
        u8::try_from(row[2] + row[3]).ok()
    }

    /// The script's Minion characters, by id.
    pub fn minion_characters() -> Vec<CharacterId> {
        script_characters(&[Team::Minion], None)
    }

    /// The script's Townsfolk characters, by id.
    pub fn townsfolk_characters() -> Vec<CharacterId> {
        script_characters(&[Team::Townsfolk], None)
    }

    /// Every character of the script, by id.
    pub fn script_character_ids() -> Vec<CharacterId> {
        script_characters(
            &[Team::Townsfolk, Team::Outsider, Team::Minion, Team::Demon],
            None,
        )
    }

    /// The script's Outsider characters, by id.
    pub fn outsider_characters() -> Vec<CharacterId> {
        script_characters(&[Team::Outsider], None)
    }

    /// What the Spy may register as to an ability (D76,
    /// TB-SPY-REGISTERS-TOWNSFOLK-OR-OUTSIDER): a Townsfolk, an Outsider, or
    /// the Spy, of the script: a game is contained within its script (D84).
    pub fn spy_character_options() -> Vec<CharacterId> {
        script_characters(&[Team::Townsfolk, Team::Outsider], Some("spy"))
    }

    /// What the Recluse may register as to an ability (D64, D76,
    /// TB-RECLUSE-REGISTERS-MINION-OR-DEMON): the Recluse, a Minion or a Demon,
    /// of the script: a game is contained within its script (D84).
    pub fn recluse_character_options() -> Vec<CharacterId> {
        script_characters(&[Team::Minion, Team::Demon], Some("recluse"))
    }

    /// The script's good characters that are not in play, by id
    /// (GEN-PHASE-DEMON-INFO).
    pub fn good_characters_not_in_play(&self) -> Vec<CharacterId> {
        let mut options: Vec<CharacterId> = SCRIPT
            .iter()
            .filter(|(_, team)| matches!(team, Team::Townsfolk | Team::Outsider))
            .map(|(id, _)| CharacterId(String::from(*id)))
            .filter(|id| self.players.iter().all(|player| &player.character != id))
            .collect();
        options.sort();
        options
    }

    /// Queue `player` to be shown a change an override made, once.
    pub fn queue_change_to_show(&mut self, player: &PlayerId) {
        if !self.changes_to_show.contains(player) {
            self.changes_to_show.push(player.clone());
        }
    }

    pub fn player(&self, id: &PlayerId) -> Option<&PlayerState> {
        self.players.iter().find(|player| &player.id == id)
    }

    pub fn player_mut(&mut self, id: &PlayerId) -> Option<&mut PlayerState> {
        self.players.iter_mut().find(|player| &player.id == id)
    }

    pub fn choice_of(&self, chooser: &PlayerId) -> Option<&Choice> {
        self.choices
            .iter()
            .find(|choice| &choice.chooser == chooser)
    }

    /// Whether `player`'s actual character is a Demon.
    pub fn is_demon(player: &PlayerState) -> bool {
        team(&player.character) == Some(Team::Demon)
    }

    /// Whether `player`'s actual character is a Minion.
    pub fn is_minion(player: &PlayerState) -> bool {
        team(&player.character) == Some(Team::Minion)
    }

    pub fn registered_alignment(
        &self,
        player: &PlayerId,
        context: &RegistrationContext,
    ) -> Option<RegisteredAlignment> {
        self.registrations
            .iter()
            .find(|(who, about, _)| who == player && about == context)
            .map(|(_, _, alignment)| *alignment)
    }

    pub fn registered_character(
        &self,
        player: &PlayerId,
        context: &RegistrationContext,
    ) -> Option<&RegisteredCharacter> {
        self.character_registrations
            .iter()
            .find(|(who, about, _)| who == player && about == context)
            .map(|(_, _, character)| character)
    }

    pub fn registered_minion(
        &self,
        spy: &PlayerId,
        context: &RegistrationContext,
    ) -> Option<MinionRegistration> {
        self.minion_registrations
            .iter()
            .find(|(who, about, _)| who == spy && about == context)
            .map(|(_, _, registered)| *registered)
    }

    /// The closest alive player clockwise and counterclockwise of `of`, not
    /// counting the dead between (TB-EMPATH-ALIVE-NEIGHBORS), or `None` when
    /// these are not two different players.
    pub fn alive_neighbors(&self, of: &PlayerId) -> Option<(&PlayerState, &PlayerState)> {
        let count = self.players.len();
        let at = self.players.iter().position(|player| &player.id == of)?;
        let alive = |player: &&PlayerState| player.life == Life::Alive;
        let clockwise = self
            .players
            .iter()
            .cycle()
            .skip(at + 1)
            .take(count - 1)
            .find(alive)?;
        let counterclockwise = self
            .players
            .iter()
            .rev()
            .cycle()
            .skip(count - at)
            .take(count - 1)
            .find(alive)?;
        (clockwise.id != counterclockwise.id).then_some((clockwise, counterclockwise))
    }

    pub fn phase_view(&self) -> PhaseView {
        match self.phase {
            Phase::Start => PhaseView::Setup,
            Phase::Night(number) => PhaseView::Night { number },
            Phase::Day(number, _) => PhaseView::Day { number },
        }
    }

    /// The reminder tokens on `player`, in the order of [`StatusKind`].
    fn statuses(&self, player: &PlayerState) -> Vec<PlayerStatus> {
        let token = |kind, by: Option<&PlayerId>, character: &str| PlayerStatus {
            kind,
            by: by.cloned(),
            character: Some(CharacterId(String::from(character))),
        };
        let by_override = |kind| PlayerStatus {
            kind,
            by: None,
            character: None,
        };
        let own = player.character.0.as_str();
        let mut statuses = Vec::new();
        if let Some(poisoner) = &player.poisoned_by {
            statuses.push(token(StatusKind::Poisoned, Some(poisoner), "poisoner"));
        }
        if player.poisoned_by_override {
            statuses.push(by_override(StatusKind::Poisoned));
        }
        if let Some(monk) = &player.protected_by {
            statuses.push(token(StatusKind::Protected, Some(monk), "monk"));
        }
        if player.protected_by_override {
            statuses.push(by_override(StatusKind::Protected));
        }
        for (fortune_teller, _) in self.red_herrings.iter().filter(|(_, h)| **h == player.id) {
            statuses.push(token(
                StatusKind::RedHerring,
                Some(fortune_teller),
                "fortuneteller",
            ));
        }
        if let Some((_, butler)) = self.master.as_ref().filter(|(m, _)| *m == player.id) {
            statuses.push(token(StatusKind::Master, Some(butler), "butler"));
        }
        if self.spent_virgins.contains(&player.id) || self.spent_slayers.contains(&player.id) {
            statuses.push(token(StatusKind::AbilitySpent, None, own));
        }
        if player.life == Life::Dead && !player.vote_token {
            statuses.push(token(StatusKind::DeadVoteUsed, None, own));
        }
        statuses
    }

    pub fn view(&self) -> View {
        let alive = u32::try_from(
            self.players
                .iter()
                .filter(|p| p.life == Life::Alive)
                .count(),
        )
        .unwrap_or(u32::MAX);
        View {
            players: self
                .players
                .iter()
                .map(|player| PlayerView {
                    player: player.id.clone(),
                    character: player.character.clone(),
                    thinks: player.thinks.clone(),
                    alignment: player.alignment,
                    life: player.life,
                    poisoned_by: player.poisoned_by.clone(),
                    statuses: self.statuses(player),
                    first_night: place(&super::FIRST_NIGHT, player.wakes_as()),
                    other_nights: place(&super::OTHER_NIGHTS, player.wakes_as()),
                })
                .collect(),
            phase: self.phase_view(),
            alive,
            votes_needed: alive.div_ceil(2),
            block: match self.phase {
                Phase::Day(..) => self
                    .today
                    .about_to_die
                    .as_ref()
                    .map(|(player, votes)| Block {
                        player: player.clone(),
                        votes: *votes,
                    }),
                Phase::Start | Phase::Night(_) => None,
            },
            told: self.told.clone(),
            rulings: self.rulings.clone(),
        }
    }
}

/// `character`'s place in `order`, counted from 1.
fn place(order: &[&str], character: &str) -> Option<u32> {
    order
        .iter()
        .position(|c| *c == character)
        .and_then(|i| u32::try_from(i + 1).ok())
}

/// GEN-SETUP-TYPE-COUNTS (D75): Townsfolk, Outsiders, Minions and Demons for
/// 5, 6, ... 14 players, and 15 or more.
const TYPE_COUNTS: [[usize; 4]; 11] = [
    [3, 0, 1, 1],
    [3, 1, 1, 1],
    [5, 0, 1, 1],
    [5, 1, 1, 1],
    [5, 2, 1, 1],
    [7, 0, 2, 1],
    [7, 1, 2, 1],
    [7, 2, 2, 1],
    [9, 0, 3, 1],
    [9, 1, 3, 1],
    [9, 2, 3, 1],
];

/// Trouble Brewing's fewest players (GEN-SETUP-TB-MIN-PLAYERS).
const MIN_PLAYERS: usize = 5;

/// The most players with a character from the bag (GEN-SETUP-OVER-FIFTEEN).
const MAX_FROM_BAG: usize = 15;

/// The game's `count` players, then the counts of the actual characters of
/// `players` (the Drunk an Outsider) by type: the table's for that number
/// (GEN-SETUP-TYPE-COUNTS, D75), two Townsfolk turned into Outsiders while the
/// Baron is in play (TB-BARON-PLUS-TWO-OUTSIDERS).
fn check_type_counts(count: usize, players: &[PlayerState], problems: &mut Vec<String>) {
    if count < MIN_PLAYERS {
        problems.push(format!(
            "Trouble Brewing needs five or more players; this game has {count} (GEN-SETUP-TB-MIN-PLAYERS). / 《暗流涌动》需要五名或更多玩家；本局有 {count} 名（GEN-SETUP-TB-MIN-PLAYERS）。"
        ));
        return;
    }
    if count > MAX_FROM_BAG {
        // Travellers have no vocabulary yet, so every player has a character
        // from the bag.
        problems.push(format!(
            "{count} players have characters from the bag; beyond fifteen every player is a Traveller, and Travellers are not implemented (GEN-SETUP-OVER-FIFTEEN). / {count} 名玩家持有袋中角色；超过十五名时，超出的玩家都是旅行者，而旅行者尚未实现（GEN-SETUP-OVER-FIFTEEN）。"
        ));
        return;
    }
    // A player refused above is already a problem; the counts would only
    // repeat it.
    let Some(row) = TYPE_COUNTS
        .get(count - MIN_PLAYERS)
        .filter(|_| players.len() == count)
    else {
        return;
    };
    let baron = players.iter().any(|p| p.is("baron"));
    let (expected, rule, with, with_zh) = if baron {
        (
            [row[0] - 2, row[1] + 2, row[2], row[3]],
            "TB-BARON-PLUS-TWO-OUTSIDERS",
            "With the Baron, ",
            "男爵在场时，",
        )
    } else {
        (*row, "GEN-SETUP-TYPE-COUNTS", "", "")
    };
    let actual = [Team::Townsfolk, Team::Outsider, Team::Minion, Team::Demon].map(|wanted| {
        players
            .iter()
            .filter(|p| team(&p.character) == Some(wanted))
            .count()
    });
    if actual != expected {
        let [t, o, m, d] = expected;
        let [at, ao, am, ad] = actual;
        problems.push(format!(
            "{with}{count} players need {t} Townsfolk, {o} Outsiders, {m} Minions and {d} Demon; this setup has {at}, {ao}, {am}, {ad} ({rule}). / {with_zh}{count} 名玩家需要 {t} 名镇民、{o} 名外来者、{m} 名爪牙和 {d} 名恶魔；此配置为 {at}、{ao}、{am}、{ad}（{rule}）。"
        ));
    }
}

/// TB-DRUNK-SETUP and TB-DRUNK-TOWNSFOLK-ALSO-IN-PLAY (D56).
fn check_drunk(record: &IsTheDrunk, setup: &Setup, problems: &mut Vec<String>) {
    let (player, townsfolk) = (&record.player, &record.townsfolk.0);
    if setup.characters.get(player).is_none_or(|c| c.0 != "drunk") {
        problems.push(format!(
            "{player} is not the Drunk, so no Townsfolk they think they are can be recorded (TB-DRUNK-SETUP). / {player} 不是酒鬼，不能记录其以为自己是的镇民（TB-DRUNK-SETUP）。"
        ));
    }
    if team(&record.townsfolk) != Some(Team::Townsfolk) {
        problems.push(format!(
            "{townsfolk} is not a Trouble Brewing Townsfolk (TB-DRUNK-SETUP). / {townsfolk} 不是暗流涌动的镇民（TB-DRUNK-SETUP）。"
        ));
    }
    if setup
        .characters
        .iter()
        .any(|(other, character)| other != player && character == &record.townsfolk)
    {
        problems.push(format!(
            "{townsfolk} is another player's character (TB-DRUNK-TOWNSFOLK-ALSO-IN-PLAY). / {townsfolk} 是另一名玩家的角色（TB-DRUNK-TOWNSFOLK-ALSO-IN-PLAY）。"
        ));
    }
}
