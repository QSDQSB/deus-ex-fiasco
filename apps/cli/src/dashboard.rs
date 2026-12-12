//! `cargo dashboard`: the bilingual progress page of `decisions.md` D32,
//! generated from the record and never edited by hand.

use crate::{next, progress};
use clocktower_harness::{Cites, ConformanceReport, LedgerRow, SuiteLocation, load_suite};
use serde_json::{Map, Value, json};
use std::path::Path;
use std::process::Command;

const TEMPLATE: &str = include_str!("../dashboard/index.html");
pub(crate) const STRINGS: &str = include_str!("../dashboard/strings.yaml");
const REPO: &str = "https://github.com/QSDQSB/deus-ex-fiasco/";
const DIFFERENCES: &str = "specs/ruleset-registry/language-differences.md";

/// Every text in a catalogue has both languages (D31). Returns where one is missing.
pub(crate) fn missing_language(value: &Value, path: &str, out: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            let has = |key: &str| {
                map.get(key)
                    .and_then(Value::as_str)
                    .is_some_and(|s| !s.trim().is_empty())
            };
            let text = map.contains_key("en") || map.contains_key("zh");
            if text && !(has("en") && has("zh")) {
                out.push(format!("{path}: needs non-empty en and zh"));
            }
            // `{en: a, b, zh: c}` in YAML cuts the English at the comma and leaves a key `b` with no value.
            if text && map.values().any(Value::is_null) {
                out.push(format!(
                    "{path}: a key has no value; quote a text that holds a comma"
                ));
            }
            for (key, child) in map {
                missing_language(child, &format!("{path}.{key}"), out);
            }
        }
        Value::Array(items) => {
            for (index, child) in items.iter().enumerate() {
                missing_language(child, &format!("{path}[{index}]"), out);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

/// Checks the `**D1. English title / 中文标题**` lines of decisions.md (D33)
/// and returns how many there are.
fn decisions(text: &str, problems: &mut Vec<String>) -> usize {
    let mut out = 0;
    for line in text.lines() {
        let Some(inner) = line
            .strip_prefix("**D")
            .and_then(|rest| rest.strip_suffix("**"))
        else {
            continue;
        };
        let Some((number, title)) = inner.split_once(". ") else {
            continue;
        };
        match title.rsplit_once(" / ") {
            Some(_) => out += 1,
            None => problems.push(format!("decisions.md D{number}: the title has no Chinese")),
        }
    }
    out
}

/// A quoted excerpt as plain text: the quotes and a trailing `(file.wiki)` dropped,
/// and wiki markup reduced to the word it shows (`{{Good|Butler}}` is Butler).
fn plain(excerpt: &str) -> String {
    // shortcut: nested markup such as {{X|[[Y]]}} is not handled; upgrade when a queued excerpt has it.
    let inner = excerpt
        .strip_prefix('"')
        .and_then(|rest| rest.rsplit_once('"'))
        .map_or(excerpt, |(inner, _)| inner);
    let mut rest = inner.replace("'''", "").replace("''", "");
    let mut out = String::new();
    while let Some(start) = rest.find(['{', '[']) {
        let close = if rest[start..].starts_with("{{") {
            "}}"
        } else if rest[start..].starts_with("[[") {
            "]]"
        } else {
            out.push_str(&rest[..=start]);
            rest = rest[start + 1..].to_string();
            continue;
        };
        let Some(end) = rest[start..].find(close).map(|end| start + end) else {
            break;
        };
        out.push_str(&rest[..start]);
        out.push_str(rest[start + 2..end].rsplit('|').next().unwrap_or(""));
        rest = rest[end + 2..].to_string();
    }
    out.push_str(&rest);
    out
}

/// The prefix of a link to a file at the commit the record was read from, so a
/// finding's line number matches what the link shows. `main` when git cannot
/// name the commit; the page's footer then says the commit is unknown.
pub(crate) fn blob(root: &Path) -> String {
    let commit = git(root, &["rev-parse", "HEAD"]).unwrap_or_else(|| "main".into());
    format!("{REPO}blob/{commit}/")
}

/// Per character or topic of language-differences.md: the findings still waiting
/// for the owner, linked by line under `blob` (see [`blob`]), with the short
/// excerpts the entry already quotes and its description, for the owner's window (D48).
/// Only a `- Ruling:` line (or the older "ruled on it (D…)") rules a finding;
/// an `- Owner note:` does not (D50).
pub(crate) fn findings(text: &str, blob: &str) -> Vec<Value> {
    let mut groups: Vec<Value> = Vec::new();
    let mut script = String::new();
    // (the finding, two-sided, owner conflict, ruled)
    let mut current: Option<(Value, bool, bool, bool)> = None;
    let mut pending: Vec<Value> = Vec::new();
    let mut counts = (0_u32, 0_u32);

    let close = |current: &mut Option<(Value, bool, bool, bool)>,
                 pending: &mut Vec<Value>,
                 counts: &mut (u32, u32)| {
        if let Some((mut finding, two_sided, conflict, ruled)) = current.take()
            && (two_sided || conflict)
        {
            counts.0 += 1;
            if ruled {
                counts.1 += 1;
            } else {
                // D48: a one-sided finding is adopted or not; a two-sided one is ruled between.
                finding["choices"] = if two_sided {
                    json!(["follow-en", "follow-zh", "align", "open"])
                } else {
                    json!(["adopt", "reject", "open"])
                };
                pending.push(finding);
            }
        }
    };
    let flush = |groups: &mut Vec<Value>, pending: &mut Vec<Value>, counts: &mut (u32, u32)| {
        if let Some(Value::Object(group)) = groups.last_mut() {
            group.insert("pending".into(), Value::Array(core::mem::take(pending)));
            group.insert("owner".into(), json!(counts.0));
            group.insert("ruled".into(), json!(counts.1));
        }
        *counts = (0, 0);
    };

    for (index, line) in text.lines().enumerate() {
        if let Some(title) = line.strip_prefix("## ") {
            close(&mut current, &mut pending, &mut counts);
            flush(&mut groups, &mut pending, &mut counts);
            script = title.to_string();
        } else if let Some(heading) = line.strip_prefix("### ") {
            close(&mut current, &mut pending, &mut counts);
            flush(&mut groups, &mut pending, &mut counts);
            let (slug, names) = heading.split_once(" (").unwrap_or((heading, ""));
            let (en, zh) = names
                .trim_end_matches(')')
                .split_once(" / ")
                .unwrap_or((heading, heading));
            groups.push(json!({"script": script, "slug": slug, "en": en, "zh": zh}));
        } else if let Some(rest) = line.strip_prefix("**").filter(|_| line.contains("** · ")) {
            close(&mut current, &mut pending, &mut counts);
            let mut parts = rest.split(" · ");
            let id = parts
                .next()
                .unwrap_or("")
                .trim_end_matches("**")
                .to_string();
            let kind = parts.next().unwrap_or("").to_string();
            let impact = parts
                .next()
                .unwrap_or("")
                .trim_start_matches("could change play: ")
                .to_string();
            let finding = json!({"id": id, "kind": kind, "impact": impact,
                "url": format!("{blob}{DIFFERENCES}#L{}", index + 1),
                "english": null, "chinese": null, "says": {}});
            current = Some((finding, true, false, false));
        } else if let Some(finding) = current.as_mut() {
            if line == "- English: absent" || line == "- Chinese: absent" {
                finding.1 = false;
            } else if let Some(excerpt) = line.strip_prefix("- English: ") {
                finding.0["english"] = json!(plain(excerpt));
            } else if let Some(excerpt) = line.strip_prefix("- Chinese: ") {
                finding.0["chinese"] = json!(plain(excerpt));
            } else if let Some(zh) = line.strip_prefix("- 中文说明: ") {
                finding.0["says"]["zh"] = json!(zh);
            } else if let Some(en) = line.strip_prefix("- ").filter(|_| {
                finding.0["says"].get("en").is_none()
                    && !line.starts_with("- Second reading")
                    && !line.starts_with("- Ruling:")
                    && !line.starts_with("- Owner note:")
            }) {
                // The first other bullet says what differs, in plain words.
                finding.0["says"]["en"] = json!(en);
            }
            if line.contains("**a conflict for the owner**") || line.contains("**unclear**") {
                finding.2 = true;
            }
            if line.starts_with("- Ruling:") || line.contains("ruled on it (D") {
                finding.3 = true;
            }
        }
    }
    close(&mut current, &mut pending, &mut counts);
    flush(&mut groups, &mut pending, &mut counts);
    groups.retain(|group| group.get("slug").is_some());
    groups
}

/// The window names each queued finding's kind, impact and difference in both
/// languages, so one it cannot name is refused rather than shown half (D31, D48).
fn window(queued: &[Value], strings: &Value, problems: &mut Vec<String>) {
    for finding in queued {
        let id = finding["id"].as_str().unwrap_or("?");
        let has = |key: &str| {
            finding["says"][key]
                .as_str()
                .is_some_and(|s| !s.trim().is_empty())
        };
        if !has("en") {
            problems.push(format!(
                "{DIFFERENCES} {id}: a queued finding needs a description"
            ));
        }
        if !has("zh") {
            problems.push(format!(
                "{DIFFERENCES} {id}: a queued finding needs a `- 中文说明:` line"
            ));
        }
        for section in ["kind", "impact"] {
            let value = finding[section].as_str().unwrap_or("");
            if strings[section].get(value).is_none() {
                problems.push(format!(
                    "{DIFFERENCES} {id}: {section} {value} has no entry in strings.yaml {section}"
                ));
            }
        }
    }
}

/// The page names a row's script and a stage's clock mark only from the
/// catalogue, so a value it lacks is refused rather than dropped or shown raw.
fn catalogued(strings: &Value, scripts: &[&str], stages: &[&str], problems: &mut Vec<String>) {
    for script in scripts {
        let known = strings["scripts"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|s| s["id"] == *script);
        if !known {
            problems.push(format!(
                "row script {script} has no entry in strings.yaml scripts"
            ));
        }
    }
    for stage in stages {
        // The M2 batches share one mark on the clock, as the page draws it.
        let group = if stage.starts_with("M2-") {
            "M2"
        } else {
            stage
        };
        if strings["clock"].get(group).is_none() {
            problems.push(format!("stage {stage} has no label in strings.yaml clock"));
        }
    }
}

/// The key of a rule's citation in strings.yaml `ledger.cites`.
fn cites_key(cites: Cites) -> &'static str {
    match cites {
        Cites::English => "english",
        Cites::EnglishAndChinese => "english_and_chinese",
        Cites::InferredEnglish => "inferred_english",
        Cites::HouseRule => "house_rule",
    }
}

/// The ledger rows, with status, citation and evidence as keys of strings.yaml
/// `ledger`, which the page shows in both languages (D31).
fn ledger(report: &ConformanceReport) -> Vec<Value> {
    let row = |row: &LedgerRow| {
        json!({"id": row.id, "ruleset": row.ruleset, "title": row.title, "status": row.status,
            "cites": cites_key(row.cites), "evidence": row.evidence, "fixtures": row.fixtures.len()})
    };
    report.rows.iter().map(row).collect()
}

/// git's output, or `None` when git cannot run or refuses.
fn git(root: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Builds the page, or lists why it cannot be built.
/// `merged` says whether a rule is implemented on `main`, as for `cargo next`.
pub fn build(
    root: &Path,
    report: &ConformanceReport,
    merged: &dyn Fn(&str) -> Option<bool>,
) -> Result<String, Vec<String>> {
    let read = |path: &str| {
        std::fs::read_to_string(root.join(path)).map_err(|e| vec![format!("{path}: {e}")])
    };
    let parse = |name: &str, text: &str| -> Result<Value, Vec<String>> {
        serde_saphyr::from_str(text).map_err(|e| vec![format!("{name}: {e}")])
    };
    let tracker = parse("specs/tracker.yaml", &read("specs/tracker.yaml")?)?;
    let strings = parse("apps/cli/dashboard/strings.yaml", STRINGS)?;

    let mut problems = Vec::new();
    missing_language(&tracker, "tracker", &mut problems);
    missing_language(&strings, "strings", &mut problems);
    // The decisions are no longer shown (the owner, 2026-12-12), but their titles stay bilingual.
    decisions(&read("specs/decisions.md")?, &mut problems);
    let location = SuiteLocation {
        registry_dir: root.join("specs/ruleset-registry"),
        fixtures_dir: root.join("tests/fixtures"),
        root: root.to_path_buf(),
    };
    let blob = blob(root);
    let rows = progress::rows(root, &load_suite(&location), report, &blob)?;
    let stages = progress::roadmap(root, &rows)?;
    // The owner's queue: the owner items of `cargo next` (D44).
    let queue: Vec<_> = next::next(root, &rows, &stages, merged)?
        .into_iter()
        .filter(|item| item.role == next::Role::Owner)
        .collect();
    let scripts: Vec<&str> = rows.iter().map(|r| r.script.as_str()).collect();
    let ids: Vec<&str> = stages.iter().map(|s| s.id.as_str()).collect();
    catalogued(&strings, &scripts, &ids, &mut problems);
    // The queued findings, in queue order, as the page tells them apart (D48).
    let mut queued: Vec<Value> = Vec::new();
    for item in queue.iter().filter(|i| i.kind == next::ItemKind::Finding) {
        let Some(row) = rows.iter().find(|r| r.id == item.subject) else {
            continue;
        };
        for finding in &row.pending_findings {
            if !queued.iter().any(|q| q["id"] == finding["id"]) {
                let mut finding = finding.clone();
                finding["row"] = json!(row.id);
                queued.push(finding);
            }
        }
    }
    window(&queued, &strings, &mut problems);
    let differences = read(DIFFERENCES)?;
    for question in tracker["questions"].as_array().into_iter().flatten() {
        let id = question["id"].as_str().unwrap_or("?");
        // A question may ask about one finding of language-differences.md (D44).
        if let Some(finding) = question.get("finding") {
            let known = finding.as_str().is_some_and(|f| {
                differences
                    .lines()
                    .any(|line| line.starts_with(&format!("**{f}** · ")))
            });
            if !known {
                problems.push(format!(
                    "tracker question {id}: finding {finding} is not in {DIFFERENCES}"
                ));
            }
        }
        match question["status"].as_str() {
            Some("open") => {}
            Some("recorded") if question["record"].is_string() => {}
            _ => problems.push(format!(
                "tracker question {id}: status must be open, or recorded with a record"
            )),
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }

    let mut data = Map::new();
    data.insert("strings".into(), strings);
    // Only queued findings carry their excerpts into the page (D48).
    let mut rows = json!(rows);
    for row in rows.as_array_mut().into_iter().flatten() {
        for finding in row["pending_findings"].as_array_mut().into_iter().flatten() {
            if let Some(finding) = finding.as_object_mut() {
                for key in ["english", "chinese", "says", "choices"] {
                    finding.remove(key);
                }
            }
        }
    }
    data.insert("rows".into(), rows);
    data.insert("findings".into(), Value::Array(queued));
    data.insert("stages".into(), json!(stages));
    data.insert(
        "current".into(),
        json!(progress::current(&stages).map(|s| &s.id)),
    );
    data.insert("queue".into(), json!(queue));
    // Only open questions are shown; recorded ones are past (the owner, 2026-12-12).
    let open: Vec<&Value> = tracker["questions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|q| q["status"] == "open")
        .collect();
    data.insert("questions".into(), json!(open));
    data.insert("ledger".into(), Value::Array(ledger(report)));
    data.insert("rulesetVersion".into(), json!(report.ruleset_version));
    // null where git cannot say, which the footer shows as unknown, never as clean.
    data.insert(
        "commit".into(),
        json!(git(root, &["rev-parse", "--short", "HEAD"])),
    );
    data.insert(
        "dirty".into(),
        json!(git(root, &["status", "--porcelain"]).map(|out| !out.is_empty())),
    );
    data.insert(
        "date".into(),
        json!(git(root, &["log", "-1", "--format=%cs"])),
    );

    // JSON inside <script>: every `<` escaped so the data cannot close the tag.
    let json = Value::Object(data).to_string().replace('<', "\\u003c");
    Ok(TEMPLATE.replace("\"__DATA__\"", &json))
}

#[cfg(test)]
mod tests {
    use super::*;
    use clocktower_domain::{FixtureResult, RuleStatus};

    #[test]
    fn a_text_missing_either_language_is_refused() {
        let mut out = Vec::new();
        missing_language(
            &json!({"a": [{"en": "x", "zh": ""}], "b": {"zh": "y"}}),
            "t",
            &mut out,
        );
        assert_eq!(
            out,
            [
                "t.a[0]: needs non-empty en and zh",
                "t.b: needs non-empty en and zh"
            ]
        );
    }

    #[test]
    fn an_unquoted_comma_in_a_text_is_refused() {
        let strings: Value = serde_saphyr::from_str("a: {en: One, two, zh: 一}\n").expect("yaml");
        let mut out = Vec::new();
        missing_language(&strings, "t", &mut out);
        assert_eq!(
            out,
            ["t.a: a key has no value; quote a text that holds a comma"]
        );
    }

    #[test]
    fn findings_waiting_for_the_owner_are_two_sided_or_conflicts_and_not_ruled() {
        let text = "## Trouble Brewing\n\n### spy (Spy / 间谍)\n\n\
            **spy.1** · ability · could change play: unsure\n\n- English: \"a\"\n- Chinese: \"b\"\n\n\
            **spy.2** · only in chinese · could change play: yes\n\n- English: absent\n- Chinese: \"c\"\n\n\
            **spy.3** · only in chinese · could change play: yes\n\n- English: absent\n\
            - Second reading (D25): **a conflict for the owner** (D17)\n\n\
            **spy.4** · rule · could change play: yes\n\n- English: \"d\"\n- Chinese: \"e\"\n- Ruling: D40\n";
        let groups = findings(text, "B/");
        assert_eq!(groups.len(), 1);
        let ids: Vec<&str> = groups[0]["pending"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|f| f["id"].as_str())
            .collect();
        assert_eq!(ids, ["spy.1", "spy.3"]);
        assert_eq!(groups[0]["owner"], 3);
        assert_eq!(groups[0]["ruled"], 1);
        assert_eq!(groups[0]["zh"], "间谍");
    }

    #[test]
    fn a_queued_finding_without_a_chinese_description_is_refused() {
        let text = "## Trouble Brewing\n\n### spy (Spy / 间谍)\n\n\
            **spy.1** · rule · could change play: yes\n\n- English: \"a\"\n- Chinese: \"b\"\n\
            - They differ.\n- 中文说明: 两者不同。\n\n\
            **spy.2** · rule · could change play: yes\n\n- English: \"c\"\n- Chinese: \"d\"\n\
            - They differ again.\n";
        let groups = findings(text, "B/");
        let queued = groups[0]["pending"].as_array().cloned().unwrap_or_default();
        let strings: Value = serde_saphyr::from_str(STRINGS).expect("strings");
        let mut problems = Vec::new();
        window(&queued, &strings, &mut problems);
        assert_eq!(
            problems,
            [format!(
                "{DIFFERENCES} spy.2: a queued finding needs a `- 中文说明:` line"
            )]
        );
    }

    #[test]
    fn a_finding_carries_both_excerpts_and_its_kind() {
        let text = "## Trouble Brewing\n\n### poisoner (Poisoner / 投毒者)\n\n\
            **poisoner.5** · clarification · could change play: unsure\n\n\
            - English: \"(e.g. {{Good|Butler}}, '''POISONED''' [[Chef|chef]])\" (x.wiki)\n\
            - Chinese: \"（比如你是[[陌客]]）\"\n\
            - English names the Butler; Chinese names the Recluse.\n\
            - 中文说明: 英文举的是管家；中文举的是陌客。\n\
            - Second reading (D25): nothing.\n";
        let finding = &findings(text, "B/")[0]["pending"][0];
        assert_eq!(finding["kind"], "clarification");
        assert_eq!(finding["impact"], "unsure");
        assert_eq!(finding["english"], "(e.g. Butler, POISONED chef)");
        assert_eq!(finding["chinese"], "（比如你是陌客）");
        assert_eq!(
            finding["says"],
            json!({"en": "English names the Butler; Chinese names the Recluse.",
                "zh": "英文举的是管家；中文举的是陌客。"})
        );
        assert_eq!(
            finding["choices"],
            json!(["follow-en", "follow-zh", "align", "open"])
        );
    }

    #[test]
    fn a_one_sided_finding_offers_adopt_reject_open() {
        let text = "## Trouble Brewing\n\n### spy (Spy / 间谍)\n\n\
            **spy.3** · only in chinese · could change play: yes\n\n- English: absent\n\
            - Chinese: \"c\"\n- Chinese says more.\n\
            - Second reading (D25): **a conflict for the owner** (D17)\n";
        let finding = &findings(text, "B/")[0]["pending"][0];
        assert_eq!(finding["english"], Value::Null);
        assert_eq!(finding["chinese"], "c");
        assert_eq!(finding["choices"], json!(["adopt", "reject", "open"]));
    }

    #[cfg(unix)]
    #[test]
    fn a_finding_question_must_name_a_known_finding() {
        use clocktower_harness::run_conformance;
        let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let root = std::env::temp_dir().join(format!(
            "clocktower-dashboard-finding-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("specs")).expect("dir");
        // Everything is the real repository except the tracker.
        for entry in std::fs::read_dir(real.join("specs")).expect("specs") {
            let path = entry.expect("entry").path();
            if path.file_name().is_some_and(|n| n != "tracker.yaml") {
                std::os::unix::fs::symlink(
                    &path,
                    root.join("specs").join(path.file_name().expect("name")),
                )
                .expect("link");
            }
        }
        let tracker = "questions:\n  - id: Q-1\n    status: open\n    finding: nosuch.1\n    \
            en: a\n    zh: a\n    options:\n      - {id: a, en: a, zh: a}\n";
        std::fs::write(root.join("specs/tracker.yaml"), tracker).expect("write");
        let location = SuiteLocation {
            registry_dir: root.join("specs/ruleset-registry"),
            fixtures_dir: root.join("tests/fixtures"),
            root: root.clone(),
        };
        let report = run_conformance(&location, &clocktower_rulesets::all());
        let problems = build(&root, &report, &|_| None).err().unwrap_or_default();
        std::fs::remove_dir_all(&root).ok();
        assert!(
            problems.iter().any(|p| p.contains("nosuch.1")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_row_of_an_unknown_script_or_a_stage_without_a_clock_label_is_refused() {
        let strings = json!({"scripts": [{"id": "tb", "en": "x", "zh": "x"}],
            "clock": {"M0": {"en": "M0", "zh": "M0"}, "M2": {"en": "M2", "zh": "M2"}}});
        let mut problems = Vec::new();
        catalogued(
            &strings,
            &["tb", "xyz"],
            &["M0", "M2-1", "Later"],
            &mut problems,
        );
        assert_eq!(
            problems,
            [
                "row script xyz has no entry in strings.yaml scripts",
                "stage Later has no label in strings.yaml clock"
            ]
        );
    }

    #[test]
    fn every_decision_title_is_bilingual() {
        let mut problems = Vec::new();
        let text = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs/decisions.md"),
        )
        .unwrap_or_default();
        let found = decisions(&text, &mut problems);
        assert!(problems.is_empty(), "{problems:?}");
        assert!(found >= 33);
    }

    #[test]
    fn an_owner_note_does_not_rule_a_finding() {
        let text = "## Trouble Brewing\n\n### spy (Spy / 间谍)\n\n\
            **spy.1** · rule · could change play: yes\n\n- English: \"a\"\n- Chinese: \"b\"\n\
            - Owner note: 2026-12-12, think about it.\n- They differ.\n\n\
            **spy.2** · rule · could change play: yes\n\n- English: \"c\"\n- Chinese: \"d\"\n\
            - They differ.\n- Ruling: 2026-12-12, follow English.\n\n\
            **spy.3** · rule · could change play: yes\n\n- English: \"e\"\n- Chinese: \"f\"\n\
            - Second reading (D25): a conflict; the project owner ruled on it (D28).\n";
        let group = &findings(text, "B/")[0];
        let pending: Vec<&str> = group["pending"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|f| f["id"].as_str())
            .collect();
        assert_eq!(pending, ["spy.1"]);
        assert_eq!(group["owner"], 3);
        assert_eq!(group["ruled"], 2);
        // The note is not taken for the description either.
        assert_eq!(group["pending"][0]["says"]["en"], "They differ.");
    }

    #[test]
    fn a_finding_links_to_its_line_at_the_given_commit() {
        let text = "## Trouble Brewing\n\n### spy (Spy / 间谍)\n\n\
            **spy.1** · rule · could change play: yes\n\n- English: \"a\"\n- Chinese: \"b\"\n";
        let url = findings(text, "https://x/blob/abc123/")[0]["pending"][0]["url"].clone();
        assert_eq!(url, format!("https://x/blob/abc123/{DIFFERENCES}#L5"));
    }

    #[test]
    fn git_that_fails_is_unknown_not_empty() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert_eq!(git(root, &["no-such-command"]), None);
        assert!(git(root, &["rev-parse", "HEAD"]).is_some());
    }

    #[test]
    fn every_ledger_value_has_a_label_in_both_languages() {
        let strings: Value = serde_saphyr::from_str(STRINGS).expect("strings");
        let mut keys = Vec::new();
        for status in [
            RuleStatus::Unimplemented,
            RuleStatus::ImplementedUnverified,
            RuleStatus::VerifiedAgainstCases,
            RuleStatus::UnresolvedRuling,
        ] {
            keys.push(("status", json!(status)));
        }
        for cites in [
            Cites::English,
            Cites::EnglishAndChinese,
            Cites::InferredEnglish,
            Cites::HouseRule,
        ] {
            keys.push(("cites", json!(cites_key(cites))));
        }
        for evidence in [
            FixtureResult::Pass,
            FixtureResult::Fail,
            FixtureResult::Unsupported,
            FixtureResult::Untested,
        ] {
            keys.push(("evidence", json!(evidence)));
        }
        for column in ["id", "status", "cites", "evidence"] {
            keys.push(("columns", json!(column)));
        }
        for (section, key) in keys {
            let entry = &strings["ledger"][section][key.as_str().expect("a key")];
            assert!(
                entry["en"].is_string() && entry["zh"].is_string(),
                "ledger.{section}.{key}"
            );
        }
    }
}
