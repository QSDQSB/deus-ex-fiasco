//! `cargo prop`: the test and command-line interface of Phase II. It runs the
//! evaluation fixtures, scores a mapper on the mapping benchmark, and
//! evaluates one proposition against one scenario or one recorded game from
//! the terminal. It holds
//! no semantics of its own: those are `clocktower-propositions`.

pub mod bench;
pub mod fixtures;
pub mod ledger;
pub mod model;
pub mod world;

use clocktower_propositions::{Evaluation, Issue, Language, Trace, Verdict};

/// Read a YAML file of this crate's: fixtures, benchmark items, scenarios and
/// review records. Booleans are only `true` and `false`, so that a plain `y`,
/// `n`, `on` or `off` (a variable named `y`, say) stays a string when it is
/// read into a JSON value, as YAML 1.2 has it.
pub fn read_yaml<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, serde_saphyr::Error> {
    serde_saphyr::from_str_with_options(text, serde_saphyr::options! { strict_booleans: true })
}
use std::fmt::Write as _;

/// A label in the language asked for (D31: every text shown exists in both).
#[must_use]
pub fn label(language: Language, en: &'static str, zh: &'static str) -> &'static str {
    match language {
        Language::En => en,
        Language::Zh => zh,
    }
}

#[must_use]
pub fn verdict_text(verdict: Verdict, language: Language) -> &'static str {
    match verdict {
        Verdict::True => label(language, "TRUE: it holds", "TRUE：成立"),
        Verdict::False => label(language, "FALSE: it does not hold", "FALSE：不成立"),
        Verdict::Unknown => label(
            language,
            "UNKNOWN: a fact it needs is not available",
            "UNKNOWN：缺少它所需要的事实",
        ),
        Verdict::DecisionRequired => label(
            language,
            "DECISION_REQUIRED: it depends on a determination that has not been made",
            "DECISION_REQUIRED：它取决于一项尚未作出的判定",
        ),
        Verdict::Undefined => label(
            language,
            "UNDEFINED: part of it has no defined value in this state",
            "UNDEFINED：其中一部分在此状态下没有定义",
        ),
    }
}

fn issue_lines(out: &mut String, issues: &[Issue], language: Language) {
    for issue in issues {
        let code = serde_json::to_value(issue.code)
            .ok()
            .and_then(|value| value.as_str().map(String::from))
            .unwrap_or_default();
        let _ = writeln!(
            out,
            "  - {code} @ {}: {}",
            issue.path,
            issue.message.get(language)
        );
    }
}

fn trace_lines(out: &mut String, trace: &Trace, language: Language, depth: usize) {
    let value = serde_json::to_string(&trace.value).unwrap_or_default();
    let _ = write!(
        out,
        "{}{} => {value}",
        "  ".repeat(depth + 1),
        trace.text.get(language)
    );
    if !trace.witnesses.is_empty() {
        let names: Vec<String> = trace
            .witnesses
            .iter()
            .map(|player| player.0.clone())
            .collect();
        let _ = write!(out, " [{}]", names.join(", "));
    }
    let _ = writeln!(out);
    for child in &trace.children {
        trace_lines(out, child, language, depth + 1);
    }
}

/// An evaluation as text for a person: what was asked, the verdict, what it
/// rests on, what arose and did not matter, and how it was reached.
#[must_use]
pub fn explain(evaluation: &Evaluation, language: Language) -> String {
    let mut out = String::new();
    let l = |en, zh| label(language, en, zh);
    let _ = writeln!(
        out,
        "{}: {}",
        l("Proposition", "命题"),
        evaluation.trace.text.get(language)
    );
    let _ = writeln!(
        out,
        "{}: {} @ {}",
        l("Snapshot", "快照"),
        evaluation.snapshot.game,
        evaluation.snapshot.state_version
    );
    let _ = writeln!(
        out,
        "{}: {}",
        l("Verdict", "结论"),
        verdict_text(evaluation.verdict, language)
    );
    if !evaluation.issues.is_empty() {
        let _ = writeln!(out, "{}:", l("It rests on", "依据"));
        issue_lines(&mut out, &evaluation.issues, language);
    }
    if !evaluation.absorbed.is_empty() {
        let _ = writeln!(
            out,
            "{}:",
            l(
                "Arose, and did not affect the verdict",
                "出现过但不影响结论"
            )
        );
        issue_lines(&mut out, &evaluation.absorbed, language);
    }
    for moment in &evaluation.moments {
        let at = serde_json::to_string(&moment.at).unwrap_or_default();
        let _ = writeln!(
            out,
            "{}: {at} = {} {}",
            l("Moment", "时刻"),
            l("log entry", "日志条目"),
            moment.entry
        );
    }
    for source in &evaluation.sources {
        let _ = writeln!(
            out,
            "{}: {} ({})",
            l("Supplied from outside", "外部提供"),
            source.name,
            source.source
        );
    }
    let _ = writeln!(out, "{}:", l("How", "求值过程"));
    trace_lines(&mut out, &evaluation.trace, language, 0);
    out
}
