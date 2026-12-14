//! The canonical rendering of a proposition
//! (`specs/phase2/proposition-language.md` §7): one text in English and one
//! in Chinese, fixed by the tree, for the Storyteller to confirm what a
//! proposition means. The templates are those of the specification, word for
//! word; a change here is a change there.

use crate::ast::{Alignment, ArithFn, Basis, CharacterType, Cmp, Expr, LifeBasis, TimeRef};
use crate::vocabulary::{Bilingual, Language};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// Both renderings of `expr`.
#[must_use]
pub fn render_both(expr: &Expr) -> Bilingual {
    Bilingual {
        en: render(expr, Language::En),
        zh: render(expr, Language::Zh),
    }
}

/// The rendering of `expr` in `language`.
#[must_use]
pub fn render(expr: &Expr, language: Language) -> String {
    match language {
        Language::En => en(expr),
        Language::Zh => zh(expr),
    }
}

/// The names of the character types, as the pinned rules name them.
#[must_use]
pub fn character_type(value: CharacterType, language: Language) -> &'static str {
    match (value, language) {
        (CharacterType::Townsfolk, Language::En) => "Townsfolk",
        (CharacterType::Outsider, Language::En) => "Outsider",
        (CharacterType::Minion, Language::En) => "Minion",
        (CharacterType::Demon, Language::En) => "Demon",
        (CharacterType::Townsfolk, Language::Zh) => "镇民",
        (CharacterType::Outsider, Language::Zh) => "外来者",
        (CharacterType::Minion, Language::Zh) => "爪牙",
        (CharacterType::Demon, Language::Zh) => "恶魔",
    }
}

#[must_use]
pub fn alignment(value: Alignment, language: Language) -> &'static str {
    match (value, language) {
        (Alignment::Good, Language::En) => "good",
        (Alignment::Evil, Language::En) => "evil",
        (Alignment::Good, Language::Zh) => "善良",
        (Alignment::Evil, Language::Zh) => "邪恶",
    }
}

/// Whether `expr` is rendered without parentheses when it is an operand.
fn atomic(expr: &Expr) -> bool {
    match expr {
        Expr::Bool { .. }
        | Expr::Int { .. }
        | Expr::Player { .. }
        | Expr::Character { .. }
        | Expr::CharacterType { .. }
        | Expr::Alignment { .. }
        | Expr::Var { .. }
        | Expr::AllPlayers {}
        | Expr::Players { .. }
        | Expr::Group { .. }
        | Expr::Fact { .. } => true,
        Expr::Filter { .. }
        | Expr::CharacterOf { .. }
        | Expr::TypeOf { .. }
        | Expr::AlignmentOf { .. }
        | Expr::Alive { .. }
        | Expr::SeatOf { .. }
        | Expr::SeatDistance { .. }
        | Expr::In { .. }
        | Expr::Exists { .. }
        | Expr::ForAll { .. }
        | Expr::Count { .. }
        | Expr::Min { .. }
        | Expr::Max { .. }
        | Expr::Sum { .. }
        | Expr::Arith { .. }
        | Expr::Compare { .. }
        | Expr::Not { .. }
        | Expr::And { .. }
        | Expr::Or { .. } => false,
    }
}

/// `expr` as an operand: in parentheses unless atomic.
fn operand(expr: &Expr, language: Language) -> String {
    let text = render(expr, language);
    if atomic(expr) {
        text
    } else {
        format!("({text})")
    }
}

fn arith(function: ArithFn) -> &'static str {
    match function {
        ArithFn::Add => "+",
        ArithFn::Sub => "-",
        ArithFn::Mul => "*",
        ArithFn::Mod => "mod",
    }
}

fn cmp(cmp: Cmp) -> &'static str {
    match cmp {
        Cmp::Eq => "=",
        Cmp::Ne => "!=",
        Cmp::Lt => "<",
        Cmp::Le => "<=",
        Cmp::Gt => ">",
        Cmp::Ge => ">=",
    }
}

fn ids<T: core::fmt::Display>(ids: &[T], separator: &str) -> String {
    ids.iter()
        .map(|id| format!("{id}"))
        .collect::<Vec<_>>()
        .join(separator)
}

/// A lookup of a character, type or alignment. One on basis registered has
/// its own wording and no time: a registration belongs to its determination.
fn lookup_en(what: &str, player: &str, basis: &Basis, at: Option<TimeRef>) -> String {
    match basis {
        Basis::Actual => format!("the actual {what} of {player} {}", at_en(at)),
        Basis::Perceived => format!("the perceived {what} of {player} {}", at_en(at)),
        Basis::Registered { determination } => {
            format!("the {what} {player} registers as for \"{determination}\"")
        }
    }
}

fn lookup_zh(what: &str, player: &str, basis: &Basis, at: Option<TimeRef>) -> String {
    match basis {
        Basis::Actual => format!("{player} {}的实际{what}", at_zh(at)),
        Basis::Perceived => format!("{player} {}的自己以为的{what}", at_zh(at)),
        Basis::Registered { determination } => {
            format!("{player} 针对 \"{determination}\" 被当作的{what}")
        }
    }
}

/// A tree without a time where one is required is not a valid proposition;
/// its rendering says so instead of naming a moment.
fn at_en(at: Option<TimeRef>) -> String {
    match at {
        None => String::from("at no stated time"),
        Some(TimeRef::Now) => String::from("now"),
        Some(TimeRef::Dawn(day)) => format!("at the dawn of day {day}"),
        Some(TimeRef::Dusk(night)) => format!("at the dusk of night {night}"),
        Some(TimeRef::Entry(seq)) => format!("as of log entry {seq}"),
    }
}

fn at_zh(at: Option<TimeRef>) -> String {
    match at {
        None => String::from("未指明时间"),
        Some(TimeRef::Now) => String::from("当前"),
        Some(TimeRef::Dawn(day)) => format!("第 {day} 天黎明时"),
        Some(TimeRef::Dusk(night)) => format!("第 {night} 夜黄昏时"),
        Some(TimeRef::Entry(seq)) => format!("截至日志条目 {seq} 时"),
    }
}

fn en(expr: &Expr) -> String {
    let l = Language::En;
    let p = |e: &Expr| operand(e, l);
    match expr {
        Expr::Bool { value } => String::from(if *value { "true" } else { "false" }),
        Expr::Int { value } => format!("{value}"),
        Expr::Player { id } => format!("player {id}"),
        Expr::Character { id } => format!("the character {id}"),
        Expr::CharacterType { value } => String::from(character_type(*value, l)),
        Expr::Alignment { value } => String::from(alignment(*value, l)),
        Expr::Var { name } => name.clone(),
        Expr::AllPlayers {} => String::from("all players"),
        Expr::Players { ids: listed } => format!("the players {{{}}}", ids(listed, ", ")),
        Expr::Group { name } => format!("the group \"{name}\""),
        Expr::Fact { name } => format!("the fact \"{name}\" holds"),
        Expr::Filter { var, set, cond } => {
            format!("the players {var} among {} such that {}", p(set), p(cond))
        }
        Expr::CharacterOf { player, basis, at } => lookup_en("character", &p(player), basis, *at),
        Expr::TypeOf { player, basis, at } => lookup_en("character type", &p(player), basis, *at),
        Expr::AlignmentOf { player, basis, at } => lookup_en("alignment", &p(player), basis, *at),
        Expr::Alive { player, basis, at } => format!(
            "{} is {} alive {}",
            p(player),
            match basis {
                LifeBasis::Actual => "actually",
                LifeBasis::Apparent => "apparently",
            },
            at_en(*at)
        ),
        Expr::SeatOf { player } => format!("the seat number of {}", p(player)),
        Expr::SeatDistance { a, b } => {
            format!(
                "the circular seat distance (every seat counted) between {} and {}",
                p(a),
                p(b)
            )
        }
        Expr::In { player, set } => format!("{} is among {}", p(player), p(set)),
        Expr::Exists { var, set, cond } => format!(
            "at least one player {var} among {} satisfies {}",
            p(set),
            p(cond)
        ),
        Expr::ForAll { var, set, cond } => {
            format!("every player {var} among {} satisfies {}", p(set), p(cond))
        }
        Expr::Count { of } => format!("the number of {}", p(of)),
        Expr::Min { var, set, of } => format!(
            "the minimum over players {var} among {} of {}",
            p(set),
            p(of)
        ),
        Expr::Max { var, set, of } => format!(
            "the maximum over players {var} among {} of {}",
            p(set),
            p(of)
        ),
        Expr::Sum { var, set, of } => {
            format!("the sum over players {var} among {} of {}", p(set), p(of))
        }
        Expr::Arith {
            function,
            left,
            right,
        } => format!("{} {} {}", p(left), arith(*function), p(right)),
        Expr::Compare {
            cmp: relation,
            left,
            right,
        } => format!("{} {} {}", p(left), cmp(*relation), p(right)),
        Expr::Not { of } => format!("not {}", p(of)),
        Expr::And { of } => of.iter().map(p).collect::<Vec<_>>().join(" and "),
        Expr::Or { of } => format!(
            "at least one of: {}",
            of.iter().map(p).collect::<Vec<_>>().join("; ")
        ),
    }
}

fn zh(expr: &Expr) -> String {
    let l = Language::Zh;
    let p = |e: &Expr| operand(e, l);
    match expr {
        Expr::Bool { value } => String::from(if *value { "真" } else { "假" }),
        Expr::Int { value } => format!("{value}"),
        Expr::Player { id } => format!("玩家 {id}"),
        Expr::Character { id } => format!("角色 {id}"),
        Expr::CharacterType { value } => String::from(character_type(*value, l)),
        Expr::Alignment { value } => String::from(alignment(*value, l)),
        Expr::Var { name } => name.clone(),
        Expr::AllPlayers {} => String::from("所有玩家"),
        Expr::Players { ids: listed } => format!("玩家 {{{}}}", ids(listed, "、")),
        Expr::Group { name } => format!("玩家组 \"{name}\""),
        Expr::Fact { name } => format!("事实 \"{name}\" 成立"),
        Expr::Filter { var, set, cond } => {
            format!("{} 中满足 {} 的玩家 {var}", p(set), p(cond))
        }
        Expr::CharacterOf { player, basis, at } => lookup_zh("角色", &p(player), basis, *at),
        Expr::TypeOf { player, basis, at } => lookup_zh("角色类型", &p(player), basis, *at),
        Expr::AlignmentOf { player, basis, at } => lookup_zh("阵营", &p(player), basis, *at),
        Expr::Alive { player, basis, at } => format!(
            "{} {}{}",
            p(player),
            at_zh(*at),
            match basis {
                LifeBasis::Actual => "实际存活",
                LifeBasis::Apparent => "看似存活",
            }
        ),
        Expr::SeatOf { player } => format!("{} 的座位号", p(player)),
        Expr::SeatDistance { a, b } => {
            format!("{} 与 {} 的环形座位距离（计入所有座位）", p(a), p(b))
        }
        Expr::In { player, set } => format!("{} 属于 {}", p(player), p(set)),
        Expr::Exists { var, set, cond } => {
            format!("{} 中至少有一名玩家 {var} 满足 {}", p(set), p(cond))
        }
        Expr::ForAll { var, set, cond } => {
            format!("{} 中每一名玩家 {var} 都满足 {}", p(set), p(cond))
        }
        Expr::Count { of } => format!("{} 的人数", p(of)),
        Expr::Min { var, set, of } => {
            format!("对 {} 中的玩家 {var}，{} 的最小值", p(set), p(of))
        }
        Expr::Max { var, set, of } => {
            format!("对 {} 中的玩家 {var}，{} 的最大值", p(set), p(of))
        }
        Expr::Sum { var, set, of } => {
            format!("对 {} 中的玩家 {var}，{} 之和", p(set), p(of))
        }
        Expr::Arith {
            function,
            left,
            right,
        } => format!("{} {} {}", p(left), arith(*function), p(right)),
        Expr::Compare {
            cmp: relation,
            left,
            right,
        } => format!("{} {} {}", p(left), cmp(*relation), p(right)),
        Expr::Not { of } => format!("并非 {}", p(of)),
        Expr::And { of } => of.iter().map(p).collect::<Vec<_>>().join(" 并且 "),
        Expr::Or { of } => format!(
            "以下至少一项成立：{}",
            of.iter().map(p).collect::<Vec<_>>().join("；")
        ),
    }
}
