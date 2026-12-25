//! `cargo next`: the ready work, by role, read from the repository (the design
//! of 2026-12-11, D42-D44). It lists; the session chooses.

use crate::dashboard::STRINGS;
use crate::progress::{Kind, Row, Stage, Step, Text, current};
use serde::Serialize;
use serde_json::Value;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Owner,
    Implementer,
    FixtureAuthor,
    Reviewer,
    Kernel,
}

/// What an item is, so a session tells a question from information (D42).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    /// An open question of `specs/tracker.yaml`, asked as multiple choice.
    Question,
    /// A language finding to rule on, with its `choices` (D48, D50).
    Finding,
    /// A rule of the row is `UNRESOLVED_RULING`.
    Unresolved,
    /// Something only the owner can do, shown and not asked.
    Info,
    /// Work for a helper or for the session.
    Work,
}

#[derive(Clone, Debug, Serialize)]
pub struct WorkItem {
    pub role: Role,
    pub kind: ItemKind,
    pub subject: String,
    pub what: Text,
    pub why: Text,
    /// The stage the item belongs to; `None` for a question when every stage is done.
    pub stage: Option<String>,
    /// The rule ids of the row, for a helper; empty for owner and kernel items.
    pub rules: Vec<String>,
    /// For a finding, the choices the window offers (D48); empty otherwise.
    pub choices: Vec<String>,
}

/// How many characters after the current stage have their findings queued (D44).
const AHEAD: usize = 3;
const TRACKER: &str = "specs/tracker.yaml";

struct Phrases(Value);

impl Phrases {
    /// A phrase of the `next:` catalogue with its `{x}` placeholders filled in.
    /// A missing key shows as itself; a test holds the catalogue complete.
    fn text(&self, key: &str, fill: &[(&str, &str)]) -> Text {
        let get = |lang: &str| {
            let mut out = self.0["next"][key][lang]
                .as_str()
                .unwrap_or(key)
                .to_string();
            for (name, value) in fill {
                out = out.replace(&format!("{{{name}}}"), value);
            }
            out
        };
        Text {
            en: get("en"),
            zh: get("zh"),
        }
    }
}

impl Role {
    fn key(self) -> &'static str {
        match self {
            Self::Owner => "role_owner",
            Self::Implementer => "role_implementer",
            Self::FixtureAuthor => "role_fixture_author",
            Self::Reviewer => "role_reviewer",
            Self::Kernel => "role_kernel",
        }
    }
}

/// The ready work: owner items first, then roadmap order. Ready means the
/// current stage and the one after it; findings are queued a little further.
/// The tracker's open questions are listed even when every stage is done.
pub fn next(
    root: &Path,
    rows: &[Row],
    stages: &[Stage],
    merged: &dyn Fn(&str, &str) -> Option<bool>,
) -> Result<Vec<WorkItem>, Vec<String>> {
    let phrases = Phrases(serde_saphyr::from_str(STRINGS).unwrap_or(Value::Null));
    let at = current(stages).and_then(|c| stages.iter().position(|s| s.id == c.id));
    let row = |id: &String| rows.iter().find(|r| &r.id == id);
    let mut owner = Vec::new();
    let mut work = Vec::new();
    let item = |role, kind, subject: &str, what, why, stage: Option<&Stage>| WorkItem {
        role,
        kind,
        subject: subject.to_string(),
        what,
        why,
        stage: stage.map(|s| s.id.clone()),
        rules: Vec::new(),
        choices: Vec::new(),
    };

    // Open questions of the tracker; anything unreadable or malformed is a problem.
    let mut problems = Vec::new();
    let tracker: Value = match std::fs::read_to_string(root.join(TRACKER)) {
        Ok(text) => serde_saphyr::from_str(&text).unwrap_or_else(|e| {
            problems.push(format!("{TRACKER}: {e}"));
            Value::Null
        }),
        Err(e) => {
            problems.push(format!("{TRACKER}: {e}"));
            Value::Null
        }
    };
    if problems.is_empty() && !tracker["questions"].is_array() {
        problems.push(format!("{TRACKER}: no questions list"));
    }
    for q in tracker["questions"].as_array().into_iter().flatten() {
        let Some(id) = q["id"].as_str().filter(|id| !id.is_empty()) else {
            problems.push(format!("{TRACKER}: a question has no id"));
            continue;
        };
        match q["status"].as_str() {
            Some("recorded") => {}
            Some("open") => {
                let (Some(en), Some(zh)) = (q["en"].as_str(), q["zh"].as_str()) else {
                    problems.push(format!("{TRACKER}: question {id} needs en and zh"));
                    continue;
                };
                let mut what = phrases.text("question_what", &[("text", en)]);
                what.zh = phrases.text("question_what", &[("text", zh)]).zh;
                owner.push(item(
                    Role::Owner,
                    ItemKind::Question,
                    id,
                    what,
                    phrases.text("question_why", &[]),
                    at.map(|at| &stages[at]),
                ));
            }
            _ => problems.push(format!(
                "{TRACKER}: question {id} must have status open or recorded"
            )),
        }
    }
    let Some(at) = at else {
        return if problems.is_empty() {
            Ok(owner)
        } else {
            Err(problems)
        };
    };

    // Findings: every row of the current stage, then the next AHEAD characters after
    // it that still have pending findings (D51).
    let mut finding = |into: &mut Vec<WorkItem>, row: &Row, stage: &Stage, key: &str| {
        for f in &row.pending_findings {
            let id = f["id"].as_str().filter(|id| !id.is_empty());
            let url = f["url"].as_str().filter(|url| !url.is_empty());
            let choices: Option<Vec<String>> = f["choices"].as_array().and_then(|cs| {
                cs.iter()
                    .map(|c| c.as_str().map(ToString::to_string))
                    .collect()
            });
            let (Some(id), Some(url), Some(choices)) = (id, url, choices) else {
                problems.push(format!(
                    "a finding of {} has no id, link or choices: {f}",
                    row.id
                ));
                continue;
            };
            let what = phrases.text("finding_what", &[("finding", id), ("url", url)]);
            let why = phrases.text(key, &[("row", &row.id), ("stage", &stage.id)]);
            let mut it = item(
                Role::Owner,
                ItemKind::Finding,
                &row.id,
                what,
                why,
                Some(stage),
            );
            it.choices = choices;
            into.push(it);
        }
    };
    for r in stages[at].rows.iter().filter_map(row) {
        finding(&mut owner, r, &stages[at], "finding_why_now");
    }
    let ahead = stages[at + 1..]
        .iter()
        .flat_map(|s| s.rows.iter().filter_map(row).map(move |r| (s, r)))
        .filter(|(_, r)| r.kind == Kind::Character && !r.pending_findings.is_empty())
        .take(AHEAD);
    for (stage, r) in ahead {
        finding(&mut owner, r, stage, "finding_why_ahead");
    }
    if !problems.is_empty() {
        return Err(problems);
    }

    // Row work waits while an item marked `first` of its stage or an earlier one
    // is not done (D-arch-bmr-ruleset).
    let mut held = stages[..at]
        .iter()
        .flat_map(|s| &s.items)
        .any(|i| i.first && !i.done);
    // Implementing waits while an item marked `hold` of its stage or an earlier
    // one is not done (D-proc-bmr-play-before-characters).
    let mut holding = stages[..at]
        .iter()
        .flat_map(|s| &s.items)
        .any(|i| i.hold && !i.done);
    for stage in stages.iter().skip(at).take(2) {
        held |= stage.items.iter().any(|i| i.first && !i.done);
        holding |= stage.items.iter().any(|i| i.hold && !i.done);
        for r in stage.rows.iter().filter_map(row) {
            let subject = r.id.as_str();
            let fill = [("row", subject)];
            let owner_item = |kind, what: &str, why: &str| {
                item(
                    Role::Owner,
                    kind,
                    subject,
                    phrases.text(what, &fill),
                    phrases.text(why, &[]),
                    Some(stage),
                )
            };
            let mut add = |role, what: &str, why: &str| {
                let mut it = item(
                    role,
                    ItemKind::Work,
                    subject,
                    phrases.text(what, &fill),
                    phrases.text(why, &[]),
                    Some(stage),
                );
                it.rules.clone_from(&r.rules);
                work.push(it);
            };
            if !r.out_of_reach.is_empty() {
                let rules = r.out_of_reach.join(", ");
                let mut it = item(
                    Role::Owner,
                    ItemKind::Info,
                    subject,
                    phrases.text("out_of_reach_what", &[("row", subject), ("rules", &rules)]),
                    phrases.text("out_of_reach_why", &[]),
                    Some(stage),
                );
                it.rules = r.out_of_reach.clone();
                owner.push(it);
            }
            if r.waiting_on_owner {
                if r.pending_findings.is_empty() {
                    owner.push(owner_item(
                        ItemKind::Unresolved,
                        "unresolved_what",
                        "unresolved_why",
                    ));
                }
                continue;
            }
            if held {
                continue;
            }
            match r.step {
                Step::NotStarted | Step::Reviewed => {}
                Step::FindingsRuled => add(Role::Implementer, "register_what", "register_why"),
                Step::Registered => {
                    add(Role::FixtureAuthor, "fixtures_what", "fixtures_why");
                    // Fixtures the vocabulary cannot yet express wait on the implementer (D59).
                    if r.implementable && r.stale.is_empty() && !holding {
                        add(
                            Role::Implementer,
                            "implement_some_what",
                            "implement_some_why",
                        );
                    }
                }
                // A stale fixture is re-derived before anyone implements to it.
                Step::Fixtures if r.stale.is_empty() && !holding => {
                    add(Role::Implementer, "implement_what", "implement_why");
                }
                Step::Fixtures => {}
                Step::Implemented => {
                    let on_main: Vec<Option<bool>> =
                        r.keys.iter().map(|(rs, id)| merged(rs, id)).collect();
                    if on_main.contains(&None) {
                        owner.push(owner_item(ItemKind::Info, "main_what", "main_why"));
                    } else if on_main.iter().all(|m| *m == Some(true)) && r.stale.is_empty() {
                        add(Role::Reviewer, "review_what", "review_why");
                    }
                }
            }
        }
        for it in &stage.items {
            let ready = !it.done
                && it.needs.iter().all(|need| {
                    stages
                        .iter()
                        .flat_map(|s| &s.items)
                        .any(|o| &o.id == need && o.done)
                });
            if ready {
                let what = Text {
                    en: it.en.clone(),
                    zh: it.zh.clone(),
                };
                work.push(item(
                    Role::Kernel,
                    ItemKind::Work,
                    &it.id,
                    what,
                    phrases.text("kernel_why", &[("stage", &stage.id)]),
                    Some(stage),
                ));
            }
        }
    }
    // Fixtures a newer decision may have made wrong, in any stage, done ones included.
    for stage in stages {
        for r in stage
            .rows
            .iter()
            .filter_map(row)
            .filter(|r| !r.stale.is_empty())
        {
            let fixtures = r.stale.join(", ");
            let mut it = item(
                Role::FixtureAuthor,
                ItemKind::Work,
                &r.id,
                phrases.text("stale_what", &[("row", &r.id), ("fixtures", &fixtures)]),
                phrases.text("stale_why", &[]),
                Some(stage),
            );
            it.rules.clone_from(&r.rules);
            work.push(it);
        }
    }
    owner.extend(work);
    Ok(owner)
}

/// The table in one language, and a closing line when only the owner can act
/// or nothing is listed. `current` is the current stage, `None` when every stage is done.
pub fn render(items: &[WorkItem], current: Option<&str>, zh: bool) -> String {
    let phrases = Phrases(serde_saphyr::from_str(STRINGS).unwrap_or(Value::Null));
    let pick = |t: Text| if zh { t.zh } else { t.en };
    let head = |key| pick(phrases.text(key, &[]));
    let mut table = vec![[
        head("column_role"),
        head("column_subject"),
        head("column_what"),
        head("column_why"),
    ]];
    for item in items {
        table.push([
            pick(phrases.text(item.role.key(), &[])),
            item.subject.clone(),
            pick(item.what.clone()),
            pick(item.why.clone()),
        ]);
    }
    let width = |col: usize| {
        table
            .iter()
            .map(|r| r[col].chars().count())
            .max()
            .unwrap_or(0)
    };
    let widths = [width(0), width(1), width(2)];
    let mut out = String::new();
    for row in &table {
        let pad = |col: usize| {
            let fill = widths[col].saturating_sub(row[col].chars().count());
            format!("{}{}  ", row[col], " ".repeat(fill))
        };
        out.push_str(&format!("{}{}{}{}\n", pad(0), pad(1), pad(2), row[3]));
    }
    let line = match current {
        _ if !items.is_empty() && items.iter().all(|i| i.role == Role::Owner) => {
            Some(phrases.text("waits", &[]))
        }
        _ if !items.is_empty() => None,
        None => Some(phrases.text("all_done", &[])),
        Some(stage) => Some(phrases.text("nothing_ready", &[("stage", stage)])),
    };
    if let Some(line) = line {
        out.push_str(&pick(line));
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn text() -> Text {
        Text {
            en: "x".into(),
            zh: "x".into(),
        }
    }

    fn row(id: &str, kind: Kind, step: Step, findings: &[&str]) -> Row {
        Row {
            id: id.into(),
            kind,
            script: "tb".into(),
            en: id.into(),
            zh: id.into(),
            step,
            waiting_on_owner: !findings.is_empty(),
            pending_findings: findings
                .iter()
                .map(|f| json!({"id": f, "url": format!("https://x/{f}"), "choices": ["adopt", "reject", "open"]}))
                .collect(),
            rules: vec![format!("{id}-1")],
            implementable: false,
            stale: Vec::new(),
            out_of_reach: Vec::new(),
            keys: vec![("tb".into(), format!("{id}-1"))],
            shared_findings: 0,
        }
    }

    fn stage(id: &str, done: bool, rows: &[&str], items: Vec<crate::progress::Item>) -> Stage {
        Stage {
            id: id.into(),
            en: id.into(),
            zh: id.into(),
            delivers: text(),
            exit: text(),
            done,
            rows: rows.iter().map(ToString::to_string).collect(),
            items,
        }
    }

    fn item(id: &str, done: bool, needs: &[&str]) -> crate::progress::Item {
        crate::progress::Item {
            id: id.into(),
            en: id.into(),
            zh: id.into(),
            done,
            needs: needs.iter().map(ToString::to_string).collect(),
            first: false,
            hold: false,
        }
    }

    /// A root whose tracker has the given questions (a YAML list body).
    fn root_with(name: &str, tracker: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("clocktower-next-{name}-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("specs")).expect("dir");
        std::fs::write(dir.join(TRACKER), tracker).expect("write");
        dir
    }

    fn run(rows: &[Row], stages: &[Stage], merged: Option<bool>) -> Vec<WorkItem> {
        // Tests run in parallel, so each gets its own directory, named after its thread (the test).
        let thread = std::thread::current();
        let name = thread.name().unwrap_or("main").replace("::", "-");
        let root = root_with(&name, "questions: []\n");
        next(&root, rows, stages, &|_, _| merged).expect("items")
    }

    fn run_in(root: &Path, rows: &[Row], stages: &[Stage]) -> Result<Vec<WorkItem>, Vec<String>> {
        next(root, rows, stages, &|_, _| Some(true))
    }

    fn roles(items: &[WorkItem]) -> Vec<(Role, &str)> {
        items.iter().map(|i| (i.role, i.subject.as_str())).collect()
    }

    #[test]
    fn an_out_of_reach_rule_is_information_not_work() {
        let mut far = row("a", Kind::Topic, Step::Implemented, &[]);
        far.out_of_reach = vec![String::from("a-2 (refused)")];
        let stages = [stage("S", false, &["a"], Vec::new())];
        let items = run(&[far], &stages, Some(false));
        assert_eq!(roles(&items), [(Role::Owner, "a")]);
        assert_eq!(items[0].kind, ItemKind::Info);
        assert_eq!(items[0].rules, ["a-2 (refused)"]);
    }

    #[test]
    fn owner_items_come_first() {
        let rows = [
            row("a", Kind::Character, Step::FindingsRuled, &[]),
            row("b", Kind::Character, Step::NotStarted, &["b.1"]),
        ];
        let stages = [stage("S", false, &["a", "b"], vec![item("k", false, &[])])];
        let items = run(&rows, &stages, Some(true));
        assert_eq!(
            roles(&items),
            [
                (Role::Owner, "b"),
                (Role::Implementer, "a"),
                (Role::Kernel, "k")
            ]
        );
    }

    #[test]
    fn only_the_current_stage_and_the_next_are_ready() {
        let rows = [
            row("a", Kind::Character, Step::FindingsRuled, &[]),
            row("b", Kind::Character, Step::FindingsRuled, &[]),
            row("c", Kind::Character, Step::FindingsRuled, &[]),
        ];
        let stages = [
            stage("S1", false, &["a"], vec![]),
            stage("S2", false, &["b"], vec![]),
            stage("S3", false, &["c"], vec![]),
        ];
        let items = run(&rows, &stages, Some(true));
        assert_eq!(
            roles(&items),
            [(Role::Implementer, "a"), (Role::Implementer, "b")]
        );
    }

    #[test]
    fn the_three_characters_after_the_current_stage_queue_their_findings() {
        let names = ["c1", "c2", "c3", "c4"];
        let rows: Vec<Row> = names
            .iter()
            .map(|n| row(n, Kind::Character, Step::NotStarted, &[&format!("{n}.1")]))
            .collect();
        let stages = [
            stage("S1", false, &[], vec![]),
            stage("S2", false, &["c1", "c2"], vec![]),
            stage("S3", false, &["c3", "c4"], vec![]),
        ];
        let items = run(&rows, &stages, Some(true));
        assert_eq!(
            roles(&items),
            [
                (Role::Owner, "c1"),
                (Role::Owner, "c2"),
                (Role::Owner, "c3")
            ]
        );
    }

    #[test]
    fn characters_without_pending_findings_do_not_use_up_the_three() {
        let mut rows: Vec<Row> = ["r1", "r2"]
            .iter()
            .map(|n| row(n, Kind::Character, Step::Reviewed, &[]))
            .collect();
        for n in ["c1", "c2", "c3", "c4"] {
            rows.push(row(
                n,
                Kind::Character,
                Step::NotStarted,
                &[&format!("{n}.1")],
            ));
        }
        let stages = [
            stage("S1", false, &[], vec![]),
            stage("S2", false, &["r1", "r2"], vec![]),
            stage("S3", false, &["c1", "c2", "c3", "c4"], vec![]),
        ];
        let items = run(&rows, &stages, Some(true));
        assert_eq!(
            roles(&items),
            [
                (Role::Owner, "c1"),
                (Role::Owner, "c2"),
                (Role::Owner, "c3")
            ]
        );
    }

    #[test]
    fn review_needs_the_implementation_on_main() {
        let rows = [row("a", Kind::Character, Step::Implemented, &[])];
        let stages = [stage("S", false, &["a"], vec![])];
        assert!(run(&rows, &stages, Some(false)).is_empty());
        assert_eq!(
            roles(&run(&rows, &stages, Some(true))),
            [(Role::Reviewer, "a")]
        );
        assert_eq!(roles(&run(&rows, &stages, None)), [(Role::Owner, "a")]);
    }

    #[test]
    fn main_unreadable_is_one_owner_item_not_one_per_rule() {
        let mut a = row("a", Kind::Character, Step::Implemented, &[]);
        a.rules = vec!["r1".into(), "r2".into()];
        a.keys = vec![("tb".into(), "r1".into()), ("tb".into(), "r2".into())];
        let stages = [stage("S", false, &["a"], vec![])];
        assert_eq!(run(&[a], &stages, None).len(), 1);
    }

    #[test]
    fn fixtures_come_before_implementation() {
        let rows = [
            row("a", Kind::Character, Step::Registered, &[]),
            row("b", Kind::Character, Step::Fixtures, &[]),
        ];
        let stages = [stage("S", false, &["a", "b"], vec![])];
        assert_eq!(
            roles(&run(&rows, &stages, Some(true))),
            [(Role::FixtureAuthor, "a"), (Role::Implementer, "b")]
        );
    }

    #[test]
    fn a_row_with_some_fixtures_can_be_implemented() {
        let mut a = row("a", Kind::Character, Step::Registered, &[]);
        a.implementable = true;
        let stages = [stage("S", false, &["a"], vec![])];
        assert_eq!(
            roles(&run(&[a], &stages, Some(true))),
            [(Role::FixtureAuthor, "a"), (Role::Implementer, "a")]
        );
    }

    #[test]
    fn a_stale_fixture_is_re_derived_before_implementation_or_review() {
        let mut done = row("c1", Kind::Character, Step::Implemented, &[]);
        done.stale = vec!["f1 (D-rule-x)".into()];
        let mut fixtures = row("c2", Kind::Character, Step::Fixtures, &[]);
        fixtures.stale = vec!["f2 (D-rule-x)".into()];
        let stages = [
            stage("S1", true, &["c1"], vec![]),
            stage("S2", false, &["c2"], vec![]),
        ];
        let items = run(&[done, fixtures], &stages, Some(true));
        // Listed even in a done stage; no implementer or reviewer while it is stale.
        assert_eq!(
            roles(&items),
            [(Role::FixtureAuthor, "c1"), (Role::FixtureAuthor, "c2")]
        );
        assert!(items[0].what.en.contains("f1 (D-rule-x)"));
    }

    #[test]
    fn row_work_waits_for_a_first_item_of_its_stage_or_an_earlier_one() {
        let mut gate = item("g", false, &[]);
        gate.first = true;
        let rows = [
            row("a", Kind::Character, Step::FindingsRuled, &[]),
            row("b", Kind::Character, Step::Registered, &[]),
            row("c", Kind::Character, Step::Fixtures, &["c.1"]),
        ];
        let stages = [
            stage("S1", false, &["a"], vec![gate.clone()]),
            stage("S2", false, &["b", "c"], vec![]),
        ];
        // Only the gate itself and the owner's finding; no row work in either stage.
        assert_eq!(
            roles(&run(&rows, &stages, Some(true))),
            [(Role::Owner, "c"), (Role::Kernel, "g")]
        );
        gate.done = true;
        let stages = [
            stage("S1", false, &["a"], vec![gate]),
            stage("S2", false, &["b", "c"], vec![]),
        ];
        assert_eq!(
            roles(&run(&rows, &stages, Some(true))),
            [
                (Role::Owner, "c"),
                (Role::Implementer, "a"),
                (Role::FixtureAuthor, "b")
            ]
        );
    }

    #[test]
    fn implementing_waits_for_a_hold_item_but_other_row_work_does_not() {
        let mut gate = item("g", false, &[]);
        gate.hold = true;
        let mut b = row("b", Kind::Character, Step::Registered, &[]);
        b.implementable = true;
        let rows = [
            row("a", Kind::Character, Step::FindingsRuled, &[]),
            b,
            row("c", Kind::Character, Step::Fixtures, &[]),
        ];
        let stages = [
            stage("S1", false, &["a"], vec![gate.clone()]),
            stage("S2", false, &["b", "c"], vec![]),
        ];
        assert_eq!(
            roles(&run(&rows, &stages, Some(true))),
            [
                (Role::Implementer, "a"),
                (Role::Kernel, "g"),
                (Role::FixtureAuthor, "b")
            ]
        );
        gate.done = true;
        let stages = [
            stage("S1", false, &["a"], vec![gate]),
            stage("S2", false, &["b", "c"], vec![]),
        ];
        assert_eq!(
            roles(&run(&rows, &stages, Some(true))),
            [
                (Role::Implementer, "a"),
                (Role::FixtureAuthor, "b"),
                (Role::Implementer, "b"),
                (Role::Implementer, "c")
            ]
        );
    }

    #[test]
    fn a_kernel_item_waits_for_its_needs() {
        let stages = [stage(
            "S",
            false,
            &[],
            vec![
                item("a", false, &[]),
                item("b", false, &["a"]),
                item("c", true, &[]),
            ],
        )];
        assert_eq!(roles(&run(&[], &stages, Some(true))), [(Role::Kernel, "a")]);
    }

    #[test]
    fn nothing_ready_says_it_waits_on_the_owner() {
        let rows = [row("a", Kind::Character, Step::NotStarted, &["a.1"])];
        let stages = [stage("S", false, &["a"], vec![])];
        let items = run(&rows, &stages, Some(true));
        assert!(render(&items, Some("S"), false).contains("waits on the owner"));
        assert!(render(&items, Some("S"), true).contains("所有者"));
        let ready = [row("a", Kind::Character, Step::FindingsRuled, &[])];
        let items = run(&ready, &stages, Some(true));
        assert!(!render(&items, Some("S"), false).contains("waits on the owner"));
    }

    #[test]
    fn every_phrase_exists_in_both_languages() {
        let mut problems = Vec::new();
        let strings: Value = serde_saphyr::from_str(STRINGS).expect("strings");
        crate::dashboard::missing_language(&strings["next"], "next", &mut problems);
        assert!(problems.is_empty(), "{problems:?}");
        assert!(strings["next"]["waits"]["zh"].is_string());
    }

    #[test]
    fn an_open_tracker_question_is_an_owner_item() {
        let tracker = "questions:\n  - {id: Q1, status: open, en: Why, zh: 为何}\n  - {id: Q2, status: recorded}\n";
        let stages = [stage("S", false, &[], vec![])];
        let items = run_in(&root_with("open", tracker), &[], &stages).expect("items");
        assert_eq!(roles(&items), [(Role::Owner, "Q1")]);
        assert!(items[0].what.en.contains("Why") && items[0].what.zh.contains("为何"));
    }

    #[test]
    fn an_unreadable_or_malformed_tracker_is_a_problem() {
        let stages = [stage("S", false, &[], vec![])];
        assert!(run_in(Path::new("/nonexistent"), &[], &stages).is_err());
        for (name, tracker) in [
            ("garbled", "questions: [\n"),
            ("noid", "questions:\n  - {status: open, en: a, zh: b}\n"),
            ("badstatus", "questions:\n  - {id: Q, status: maybe}\n"),
            ("nolist", "other: 1\n"),
        ] {
            let result = run_in(&root_with(name, tracker), &[], &stages);
            assert!(result.is_err(), "{name}");
        }
    }

    #[test]
    fn an_unresolved_ruling_is_an_owner_item() {
        let mut a = row("a", Kind::Character, Step::FindingsRuled, &[]);
        a.waiting_on_owner = true;
        let stages = [stage("S", false, &["a"], vec![])];
        assert_eq!(roles(&run(&[a], &stages, Some(true))), [(Role::Owner, "a")]);
    }

    #[test]
    fn items_say_their_kind_rules_and_choices() {
        let rows = [
            row("a", Kind::Character, Step::Registered, &[]),
            row("b", Kind::Character, Step::NotStarted, &["b.1"]),
        ];
        let stages = [stage("S", false, &["a", "b"], vec![item("k", false, &[])])];
        let items = run(&rows, &stages, Some(true));
        let kinds: Vec<ItemKind> = items.iter().map(|i| i.kind).collect();
        assert_eq!(kinds, [ItemKind::Finding, ItemKind::Work, ItemKind::Work]);
        assert_eq!(items[0].choices, ["adopt", "reject", "open"]);
        assert!(items[0].rules.is_empty());
        assert_eq!(items[1].rules, ["a-1"]);
        assert!(items[1].choices.is_empty() && items[2].rules.is_empty());
        let json = serde_json::to_value(&items[0]).expect("json");
        assert_eq!(json["kind"], "finding");
        assert_eq!(json["choices"], json!(["adopt", "reject", "open"]));
    }

    #[test]
    fn a_question_main_or_unresolved_item_has_its_kind() {
        let tracker = "questions:\n  - {id: Q1, status: open, en: Why, zh: 为何}\n";
        let mut u = row("u", Kind::Character, Step::FindingsRuled, &[]);
        u.waiting_on_owner = true;
        let m = row("m", Kind::Character, Step::Implemented, &[]);
        let stages = [stage("S", false, &["u", "m"], vec![])];
        let root = root_with("kinds", tracker);
        let items = next(&root, &[u, m], &stages, &|_, _| None).expect("items");
        let kinds: Vec<ItemKind> = items.iter().map(|i| i.kind).collect();
        assert_eq!(
            kinds,
            [ItemKind::Question, ItemKind::Unresolved, ItemKind::Info]
        );
    }

    #[test]
    fn a_finding_without_an_id_link_or_choices_is_a_problem() {
        let stages = [stage("S", false, &["a"], vec![])];
        for broken in [
            json!({"url": "u", "choices": ["open"]}),
            json!({"id": "a.1", "choices": ["open"]}),
            json!({"id": "a.1", "url": "u"}),
        ] {
            let mut a = row("a", Kind::Character, Step::NotStarted, &[]);
            a.pending_findings = vec![broken.clone()];
            let root = root_with("broken", "questions: []\n");
            assert!(
                next(&root, &[a], &stages, &|_, _| Some(true)).is_err(),
                "{broken}"
            );
        }
    }

    #[test]
    fn with_every_stage_done_open_questions_are_still_listed_and_checked() {
        let stages = [stage("S", true, &[], vec![])];
        let open = "questions:\n  - {id: Q1, status: open, en: Why, zh: 为何}\n";
        let items = run_in(&root_with("alldone", open), &[], &stages).expect("items");
        assert_eq!(roles(&items), [(Role::Owner, "Q1")]);
        assert_eq!(items[0].stage, None);
        let bad = "questions:\n  - {id: Q, status: maybe}\n";
        assert!(run_in(&root_with("alldonebad", bad), &[], &stages).is_err());
    }

    #[test]
    fn an_empty_list_says_all_done_not_that_it_waits() {
        let line = render(&[], None, false);
        assert!(line.contains("Nothing is left") && !line.contains("waits on the owner"));
        assert!(render(&[], None, true).contains("没有待办"));
    }

    #[test]
    fn an_empty_list_with_a_stage_still_open_says_nothing_is_ready_and_names_it() {
        let line = render(&[], Some("M1a"), false);
        assert!(
            line.contains("Nothing is ready yet") && line.contains("M1a"),
            "{line}"
        );
        assert!(!line.contains("every stage is done"));
        let zh = render(&[], Some("M1a"), true);
        assert!(
            zh.contains("目前没有可开始的工作") && zh.contains("M1a"),
            "{zh}"
        );
    }
}
