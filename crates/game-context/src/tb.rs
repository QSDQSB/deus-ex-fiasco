//! A context over a Trouble Brewing game, the present only
//! (`specs/phase2/integration-contract.md` §6).
//!
//! It holds a copy of what the ruleset's view said at one state version and
//! answers from that copy: the vocabulary, `now`, and each player's actual
//! character, alignment and life. It holds no history, no perception, no
//! apparent life, no registration and no external fact, and says so.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use clocktower_domain::{GameConfig, PlayerId, Seq};
use clocktower_propositions::{
    Alignment, Bilingual, CharacterId, CharacterType, DeterminationId, ExternalFact, ExternalGroup,
    Lookup, MomentLookup, Script, SemanticContext, SnapshotRef, TimeRef, Vocabulary, is_name,
};
use clocktower_rulesets::tb::{self, Tb, vocabulary as words};
use clocktower_runtime::{Playable, Session};
use serde_json::Value;

/// What the view said of one player at the snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Present {
    character: CharacterId,
    alignment: Alignment,
    alive: bool,
}

/// One snapshot of one Trouble Brewing game, read-only. Building it copies
/// what it needs; it keeps no handle on the game, so it cannot change it and
/// does not follow it: once the game moves on, this is an earlier snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TbContext {
    snapshot: SnapshotRef,
    vocabulary: Vocabulary,
    present: BTreeMap<PlayerId, Present>,
}

fn ruleset() -> alloc::boxed::Box<dyn Playable> {
    clocktower_runtime::playable::<Tb>()
}

/// The language's four character types. A Traveller or a Fabled has none of
/// them (`proposition-language.md` §2).
fn kind(of: words::CharacterType) -> Option<CharacterType> {
    match of {
        words::CharacterType::Townsfolk => Some(CharacterType::Townsfolk),
        words::CharacterType::Outsider => Some(CharacterType::Outsider),
        words::CharacterType::Minion => Some(CharacterType::Minion),
        words::CharacterType::Demon => Some(CharacterType::Demon),
        words::CharacterType::Traveller | words::CharacterType::Fabled => None,
    }
}

/// Trouble Brewing as the language can name it: the characters of the
/// script's own four types, from the ruleset's table. Its Travellers are left
/// out, because the language has no type for them yet; the ruleset refuses a
/// game with one.
#[must_use]
pub fn script() -> Script {
    Script {
        id: String::from(ruleset().id()),
        characters: tb::characters()
            .into_iter()
            .filter_map(|(character, of)| kind(of).map(|of| (CharacterId(character.0), of)))
            .collect(),
    }
}

/// An id for the history, derived here because the engine gives a game none
/// (gap G1): a 64-bit FNV-1a digest of the config and the setup. Two games
/// with the same players and the same setup get the same id, so it tells
/// games apart only as far as those differ, and the prefix says it is derived.
fn derived_id(config: &GameConfig, setup: &Value) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |text: &str| {
        for byte in text.bytes().chain(core::iter::once(0)) {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    feed(&config.ruleset);
    feed(&config.ruleset_version);
    for player in &config.players {
        feed(&player.id.0);
        feed(&format!("{}", player.seat));
        feed(&player.name);
    }
    feed(&setup.to_string());
    format!("derived.{hash:016x}")
}

impl TbContext {
    /// From a game's config, its setup and the ruleset's view at
    /// `state_version`. Refused, with every reason, when the three do not
    /// describe one Trouble Brewing game the language can name.
    pub fn from_view(
        config: &GameConfig,
        setup: &Value,
        view: &words::View,
        state_version: Seq,
    ) -> Result<Self, Vec<Bilingual>> {
        let mut refused = Vec::new();
        let script = script();
        if config.ruleset != script.id {
            refused.push(Bilingual::new(
                format!(
                    "This context reads Trouble Brewing games; the game's ruleset is \"{}\".",
                    config.ruleset
                ),
                format!(
                    "此上下文只读取暗流涌动的对局；该对局的规则集是“{}”。",
                    config.ruleset
                ),
            ));
        }
        if state_version == 0 {
            refused.push(Bilingual::new(
                "The game's history is empty, so there is no moment a proposition could be about yet. Advance the game first.",
                "对局的历史为空，还没有命题可以谈论的时刻。请先推进对局。",
            ));
        }
        for (index, player) in config.players.iter().enumerate() {
            if !is_name(&player.id.0) {
                refused.push(Bilingual::new(
                    format!(
                        "The player id \"{}\" cannot be named in a proposition: an id is 1 to 64 letters, digits, \"-\", \"_\" and \".\".",
                        player.id
                    ),
                    format!(
                        "玩家标识“{}”无法在命题中使用：标识须为 1 至 64 个字母、数字、“-”、“_”或“.”。",
                        player.id
                    ),
                ));
            }
            let earlier = || config.players.iter().take(index);
            if earlier().any(|other| other.id == player.id) {
                refused.push(Bilingual::new(
                    format!("The config lists player {} twice.", player.id),
                    format!("配置中玩家 {} 出现了两次。", player.id),
                ));
            }
            if earlier().any(|other| other.seat == player.seat) {
                refused.push(Bilingual::new(
                    format!("The config gives seat {} to two players.", player.seat),
                    format!("配置把座位 {} 给了两名玩家。", player.seat),
                ));
            }
        }

        let mut present = BTreeMap::new();
        for seen in &view.players {
            if !config.players.iter().any(|player| player.id == seen.player) {
                refused.push(Bilingual::new(
                    format!(
                        "The view has player {}, who is not in the config.",
                        seen.player
                    ),
                    format!("视图中有玩家 {}，而配置中没有。", seen.player),
                ));
                continue;
            }
            let character = CharacterId(seen.character.0.clone());
            if !script.characters.contains_key(&character) {
                refused.push(Bilingual::new(
                    format!(
                        "{} is the {}, which is not a Townsfolk, Outsider, Minion or Demon of the script; a proposition cannot name it yet.",
                        seen.player, character
                    ),
                    format!(
                        "{} 的角色是 {}，它不是剧本中的镇民、外来者、爪牙或恶魔；命题暂时无法指称它。",
                        seen.player, character
                    ),
                ));
                continue;
            }
            let held = Present {
                character,
                alignment: match seen.alignment {
                    words::Alignment::Good => Alignment::Good,
                    words::Alignment::Evil => Alignment::Evil,
                },
                alive: match seen.life {
                    words::Life::Alive => true,
                    words::Life::Dead => false,
                },
            };
            if present.insert(seen.player.clone(), held).is_some() {
                refused.push(Bilingual::new(
                    format!("The view lists player {} twice.", seen.player),
                    format!("视图中玩家 {} 出现了两次。", seen.player),
                ));
            }
        }
        for player in &config.players {
            if !view.players.iter().any(|seen| seen.player == player.id) {
                refused.push(Bilingual::new(
                    format!(
                        "The config has player {}, whom the view does not show.",
                        player.id
                    ),
                    format!("配置中有玩家 {}，而视图中没有。", player.id),
                ));
            }
        }

        if !refused.is_empty() {
            return Err(refused);
        }
        Ok(Self {
            snapshot: SnapshotRef {
                game: derived_id(config, setup),
                state_version,
            },
            vocabulary: Vocabulary {
                players: config.players.clone(),
                script,
                determinations: Vec::new(),
            },
            present,
        })
    }

    /// From a game in progress. The session is only read, through a shared
    /// reference: its view and its state version. Nothing is appended and no
    /// decision is answered.
    pub fn from_session(
        config: &GameConfig,
        setup: &Value,
        session: &dyn Session,
    ) -> Result<Self, Vec<Bilingual>> {
        let view: words::View = serde_json::from_value(session.view()).map_err(|error| {
            alloc::vec![Bilingual::new(
                format!("The game's view is not a Trouble Brewing view: {error}"),
                format!("该对局的视图不是暗流涌动的视图：{error}"),
            )]
        })?;
        Self::from_view(config, setup, &view, session.state_version())
    }

    /// From a recorded game: its config, its setup and its log, as
    /// `Session::log` wrote it. The log is replayed into a private copy of
    /// the game, which is read and dropped; the recording is not touched. A
    /// log the ruleset does not rebuild is refused with the ruleset's reasons.
    pub fn from_log(
        config: &GameConfig,
        setup: &Value,
        log: &Value,
    ) -> Result<Self, Vec<Bilingual>> {
        let session = ruleset()
            .restore(config.clone(), setup.clone(), log.clone())
            .map_err(|diagnostics| {
                diagnostics
                    .into_iter()
                    .map(|diagnostic| {
                        Bilingual::new(
                            format!("The recorded game does not rebuild: {}", diagnostic.message),
                            format!("无法重建所记录的对局：{}", diagnostic.message),
                        )
                    })
                    .collect::<Vec<_>>()
            })?;
        Self::from_session(config, setup, session.as_ref())
    }

    /// The last entry of the log: the present is the moment just after it.
    fn last(&self) -> Seq {
        self.snapshot.state_version.saturating_sub(1)
    }

    /// A fact of the present. Of any other moment this context holds nothing.
    fn now<T>(&self, player: &PlayerId, moment: Seq, read: impl Fn(&Present) -> T) -> Lookup<T> {
        if moment != self.last() {
            return Lookup::Unavailable;
        }
        match self.present.get(player) {
            Some(held) => Lookup::Known(read(held)),
            None => Lookup::NotApplicable,
        }
    }
}

impl SemanticContext for TbContext {
    fn snapshot(&self) -> SnapshotRef {
        self.snapshot.clone()
    }

    fn vocabulary(&self) -> Vocabulary {
        self.vocabulary.clone()
    }

    fn moment(&self, at: TimeRef) -> MomentLookup {
        match at {
            TimeRef::Now => MomentLookup::At(self.last()),
            TimeRef::Entry(seq) if seq == self.last() => MomentLookup::At(seq),
            TimeRef::Entry(seq) if seq >= self.snapshot.state_version => MomentLookup::NotReached,
            // An earlier entry, or the start of a day or a night: history,
            // which this context does not hold (gaps G3 to G5). It does not
            // say "not reached" of a day it cannot place, either.
            TimeRef::Entry(_) | TimeRef::Dawn(_) | TimeRef::Dusk(_) => MomentLookup::Unavailable,
        }
    }

    fn character(&self, player: &PlayerId, moment: Seq) -> Lookup<CharacterId> {
        self.now(player, moment, |held| held.character.clone())
    }

    /// Not held (gap G6). The view's `thinks` is not read: what a player
    /// thinks follows what they were told, which this context has no record
    /// of.
    fn perceived_character(&self, _player: &PlayerId, _moment: Seq) -> Lookup<CharacterId> {
        Lookup::Unavailable
    }

    fn alignment(&self, player: &PlayerId, moment: Seq) -> Lookup<Alignment> {
        self.now(player, moment, |held| held.alignment)
    }

    fn alive(&self, player: &PlayerId, moment: Seq) -> Lookup<bool> {
        self.now(player, moment, |held| held.alive)
    }

    /// Not held (gap G7), and never copied from actual life.
    fn apparently_alive(&self, _player: &PlayerId, _moment: Seq) -> Lookup<bool> {
        Lookup::Unavailable
    }

    // This context names no determination (gap G8), so a proposition about a
    // registration does not pass validation and these are not asked. Asked
    // all the same, the answer is that nothing is held, never the actual
    // value (D65, D76).
    fn registered_character(
        &self,
        _player: &PlayerId,
        _determination: &DeterminationId,
    ) -> Lookup<CharacterId> {
        Lookup::Unavailable
    }

    fn registered_type(
        &self,
        _player: &PlayerId,
        _determination: &DeterminationId,
    ) -> Lookup<CharacterType> {
        Lookup::Unavailable
    }

    fn registered_alignment(
        &self,
        _player: &PlayerId,
        _determination: &DeterminationId,
    ) -> Lookup<Alignment> {
        Lookup::Unavailable
    }

    /// No external fact is held (gap G9).
    fn fact(&self, _name: &str) -> Option<ExternalFact> {
        None
    }

    fn group(&self, _name: &str) -> Option<ExternalGroup> {
        None
    }
}
