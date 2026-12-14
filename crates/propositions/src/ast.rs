//! The proposition tree (`specs/phase2/proposition-language.md` §2): types
//! only, no logic. A tree is data read from outside and is untrusted until
//! [`validate`](crate::validate) has accepted it.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use clocktower_domain::{PlayerId, Seq};
use core::fmt;
use serde::{Deserialize, Serialize};

macro_rules! text_id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub String);

        impl $name {
            pub fn new(id: &str) -> Self {
                Self(String::from(id))
            }
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

text_id!(
    /// A character of the game's script, by the id the script gives it.
    ///
    /// The same JSON form as a ruleset's own character id. It is defined here
    /// and not taken from a ruleset, so that the language names no script.
    CharacterId
);
text_id!(
    /// One occasion on which the rules have the Storyteller decide how a
    /// player registers: one use of one ability, as the context names it.
    DeterminationId
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CharacterType {
    Townsfolk,
    Outsider,
    Minion,
    Demon,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Alignment {
    Good,
    Evil,
}

/// Which of a player's characters, types or alignments is meant (§2.2).
/// Never defaulted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum Basis {
    /// What the player actually is.
    Actual,
    /// What the player thinks they are.
    Perceived,
    /// What the player registers as for one determination. Not a property of
    /// the player.
    Registered {
        #[serde(rename = "for")]
        determination: DeterminationId,
    },
}

/// Being alive and appearing alive are different facts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LifeBasis {
    Actual,
    Apparent,
}

/// The moment a lookup is about (§2.3). Never defaulted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TimeRef {
    /// The snapshot the proposition is evaluated against.
    Now,
    /// The moment this night ended and the day of the same number began.
    Dawn(u32),
    /// The moment this night began.
    Dusk(u32),
    /// Just after this entry of the game's log.
    Entry(Seq),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ArithFn {
    Add,
    Sub,
    Mul,
    Mod,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Cmp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

/// One node of a proposition. The fields of each operator, their order and
/// their JSON names are those of §2.1; an unknown field is refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
pub enum Expr {
    Bool {
        value: bool,
    },
    Int {
        value: i64,
    },
    Player {
        id: PlayerId,
    },
    Character {
        id: CharacterId,
    },
    CharacterType {
        value: CharacterType,
    },
    Alignment {
        value: Alignment,
    },
    Var {
        name: String,
    },
    AllPlayers {},
    Players {
        ids: Vec<PlayerId>,
    },
    Group {
        name: String,
    },
    Filter {
        var: String,
        #[serde(rename = "in")]
        set: Box<Expr>,
        #[serde(rename = "where")]
        cond: Box<Expr>,
    },
    CharacterOf {
        player: Box<Expr>,
        basis: Basis,
        /// Required unless the basis is registered, where it is refused
        /// (§2.3). Validation says which; reading accepts both.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<TimeRef>,
    },
    TypeOf {
        player: Box<Expr>,
        basis: Basis,
        /// Required unless the basis is registered, where it is refused
        /// (§2.3). Validation says which; reading accepts both.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<TimeRef>,
    },
    AlignmentOf {
        player: Box<Expr>,
        basis: Basis,
        /// Required unless the basis is registered, where it is refused
        /// (§2.3). Validation says which; reading accepts both.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<TimeRef>,
    },
    Alive {
        player: Box<Expr>,
        basis: LifeBasis,
        /// Required (§2.3); validation refuses a tree without it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<TimeRef>,
    },
    SeatOf {
        player: Box<Expr>,
    },
    SeatDistance {
        a: Box<Expr>,
        b: Box<Expr>,
    },
    In {
        player: Box<Expr>,
        set: Box<Expr>,
    },
    Exists {
        var: String,
        #[serde(rename = "in")]
        set: Box<Expr>,
        #[serde(rename = "where")]
        cond: Box<Expr>,
    },
    ForAll {
        var: String,
        #[serde(rename = "in")]
        set: Box<Expr>,
        #[serde(rename = "where")]
        cond: Box<Expr>,
    },
    Count {
        of: Box<Expr>,
    },
    Min {
        var: String,
        #[serde(rename = "in")]
        set: Box<Expr>,
        of: Box<Expr>,
    },
    Max {
        var: String,
        #[serde(rename = "in")]
        set: Box<Expr>,
        of: Box<Expr>,
    },
    Sum {
        var: String,
        #[serde(rename = "in")]
        set: Box<Expr>,
        of: Box<Expr>,
    },
    Arith {
        #[serde(rename = "fn")]
        function: ArithFn,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Compare {
        cmp: Cmp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Not {
        of: Box<Expr>,
    },
    And {
        of: Vec<Expr>,
    },
    Or {
        of: Vec<Expr>,
    },
    Fact {
        name: String,
    },
}

/// The `op` names of the language as it stands.
pub const OPS: [&str; 30] = [
    "bool",
    "int",
    "player",
    "character",
    "characterType",
    "alignment",
    "var",
    "allPlayers",
    "players",
    "group",
    "filter",
    "characterOf",
    "typeOf",
    "alignmentOf",
    "alive",
    "seatOf",
    "seatDistance",
    "in",
    "exists",
    "forAll",
    "count",
    "min",
    "max",
    "sum",
    "arith",
    "compare",
    "not",
    "and",
    "or",
    "fact",
];

/// `op` names kept for a later version (§10). A tree that uses one is refused
/// as unsupported, which is a different answer from malformed.
pub const RESERVED_OPS: [&str; 17] = [
    "union",
    "intersection",
    "difference",
    "div",
    "implies",
    "clockwiseDistance",
    "ringDistance",
    "poisoned",
    "drunk",
    "abilityWorks",
    "hasAbility",
    "claimed",
    "nominated",
    "voted",
    "executed",
    "died",
    "externalInt",
];
