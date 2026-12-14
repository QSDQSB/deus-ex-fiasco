//! The grimoire's bilingual catalogue (D31): every text in English and
//! Chinese, every engine word of Trouble Brewing with an entry, every event
//! type with the channel it belongs to.

use serde_json::{Map, Value};
use std::collections::BTreeSet;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn catalogue() -> Value {
    let text = std::fs::read_to_string(root().join("apps/grimoire/strings.yaml")).expect("read");
    serde_saphyr::from_str(&text).expect("strings.yaml is YAML")
}

/// The `{placeholders}` of a text.
fn placeholders(text: &str) -> BTreeSet<String> {
    text.split('{')
        .skip(1)
        .filter_map(|part| part.split_once('}').map(|(name, _)| name.to_string()))
        .collect()
}

/// Every problem under `path`: a text entry is a mapping with `en` and `zh`,
/// both non-empty and with the same placeholders; anything else is a mapping
/// of entries.
fn check(path: &str, value: &Value, problems: &mut Vec<String>) {
    let Value::Object(map) = value else {
        problems.push(format!("{path}: not a mapping of texts"));
        return;
    };
    if map.contains_key("en") || map.contains_key("zh") {
        let text = |lang: &str| map.get(lang).and_then(Value::as_str).unwrap_or_default();
        for lang in ["en", "zh"] {
            if text(lang).trim().is_empty() {
                problems.push(format!("{path}: no {lang}"));
            }
        }
        if placeholders(text("en")) != placeholders(text("zh")) {
            problems.push(format!("{path}: en and zh have different placeholders"));
        }
        if let Some(short) = map.get("short") {
            check(&format!("{path}.short"), short, problems);
        }
        return;
    }
    for (key, value) in map {
        check(&format!("{path}.{key}"), value, problems);
    }
}

#[test]
fn every_entry_has_en_and_zh() {
    let mut problems = Vec::new();
    check("strings", &catalogue(), &mut problems);
    assert!(problems.is_empty(), "{problems:#?}");
}

/// Each `pub enum` of the Trouble Brewing vocabulary with its variant names,
/// read from the source files.
fn vocabulary() -> Vec<(String, Vec<String>)> {
    let dir = root().join("crates/rulesets/src/tb/vocabulary");
    let mut enums = Vec::new();
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .expect("vocabulary")
        .flatten()
        .map(|entry| entry.path())
        .collect();
    files.sort();
    for file in files {
        let source = std::fs::read_to_string(&file).expect("read");
        let mut current: Option<(String, Vec<String>)> = None;
        for line in source.lines() {
            if let Some(name) = line
                .strip_prefix("pub enum ")
                .and_then(|rest| rest.strip_suffix(" {"))
            {
                current = Some((name.to_string(), Vec::new()));
            } else if line == "}" {
                enums.extend(current.take());
            } else if let Some((_, variants)) = current.as_mut()
                && let Some(rest) = line.strip_prefix("    ")
                && rest.starts_with(|c: char| c.is_ascii_uppercase())
            {
                let name: String = rest
                    .chars()
                    .take_while(char::is_ascii_alphanumeric)
                    .collect();
                variants.push(name);
            }
        }
    }
    enums
}

/// The catalogue section each vocabulary enum's variants belong in.
fn section(name: &str) -> &'static str {
    match name {
        "StatusKind" => "statuses",
        "PhaseView" => "phases",
        "Change" => "overrides",
        _ if name.ends_with("Event") => "events",
        _ if name.ends_with("Prompt") => "prompts",
        _ if name.ends_with("Answer") => "answers",
        _ => "values",
    }
}

#[test]
fn every_tb_prompt_and_event_type_has_an_entry() {
    let catalogue = catalogue();
    let enums = vocabulary();
    assert!(
        enums.iter().any(|(name, _)| name == "PoisonerEvent"),
        "the vocabulary is read"
    );
    let mut missing = Vec::new();
    for (name, variants) in &enums {
        let section = section(name);
        for variant in variants {
            if catalogue[section][variant].is_null() {
                missing.push(format!("{section}.{variant} ({name})"));
            }
        }
    }
    assert!(missing.is_empty(), "no entry for {missing:#?}");
}

#[test]
fn every_event_type_has_a_channel() {
    let catalogue = catalogue();
    let events = catalogue["events"].as_object().expect("events");
    let mut problems = Vec::new();
    for (name, entry) in events {
        let channels: Vec<&str> = match &entry["channel"] {
            Value::String(channel) => vec![channel.as_str()],
            Value::Array(list) => list.iter().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        };
        if channels.is_empty() {
            problems.push(format!("{name}: no channel"));
        }
        for channel in &channels {
            if !["public", "told", "actual"].contains(channel) {
                problems.push(format!("{name}: unknown channel {channel}"));
            }
        }
        // Information told to a player names the field that holds who.
        if channels.contains(&"told") && entry["recipient"].as_str().is_none() {
            problems.push(format!("{name}: told, but no recipient field"));
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn every_section_the_page_reads_exists() {
    let catalogue = catalogue();
    for section in [
        "ui",
        "values",
        "prompts",
        "answers",
        "events",
        "statuses",
        "phases",
        "kinds",
        "channels",
        "diagnostics",
        "errors",
        "overrides",
        "teams",
        "reminders",
    ] {
        assert!(
            catalogue[section]
                .as_object()
                .is_some_and(|m: &Map<_, _>| !m.is_empty()),
            "{section}"
        );
    }
}

#[test]
fn every_character_has_both_names_and_abilities() {
    let characters = clocktower_grimoire::characters(&root(), "tb").expect("characters");
    let characters = characters.as_array().expect("a list");
    assert_eq!(
        characters.len(),
        22,
        "13 Townsfolk, 4 Outsiders, 4 Minions, 1 Demon"
    );
    for character in characters {
        for key in ["en", "zh", "ability_en", "ability_zh"] {
            assert!(
                character[key].as_str().is_some_and(|s| !s.is_empty()),
                "{character}: {key}"
            );
        }
        let icon = root().join(format!(
            "assets/icons/{}.webp",
            character["id"].as_str().unwrap_or("")
        ));
        assert!(icon.exists(), "{}", icon.display());
    }
}

#[test]
fn a_chinese_ability_keeps_every_paragraph() {
    // zh-wiki/mayor.wiki and spy.wiki give the ability in two paragraphs.
    let characters = clocktower_grimoire::characters(&root(), "tb").expect("characters");
    let ability = |id: &str| {
        characters
            .as_array()
            .and_then(|all| all.iter().find(|c| c["id"] == id))
            .and_then(|c| c["ability_zh"].as_str())
            .unwrap_or("")
            .to_string()
    };
    assert!(ability("mayor").contains("可能会有一名其他玩家代替你死亡"));
    assert!(ability("spy").contains("即使你已死亡"));
    assert!(ability("fortuneteller").contains("始终被你的能力当作恶魔"));
}

/// Every catalogue key the page names literally (`t('ui.x')`, `entry('…')`,
/// `data-t="…"`, or a quoted `'ui.x'` passed on) has an entry, so a text added
/// to the page without both languages fails the build (D31). A floor, not
/// full coverage: keys the page builds from engine words (`prompts.${type}`,
/// `events.${type}`) are checked against the vocabulary above instead.
#[test]
fn every_key_the_page_names_exists() {
    let catalogue = catalogue();
    let web = root().join("apps/grimoire/web");
    let mut files: Vec<_> = std::fs::read_dir(&web)
        .expect("web")
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "js" || e == "html"))
        .collect();
    files.sort();
    let sections = [
        "ui",
        "display",
        "reminders",
        "statuses",
        "errors",
        "values",
        "fields",
        "channels",
    ];
    let mut problems = Vec::new();
    for file in files {
        let source = std::fs::read_to_string(&file).expect("read");
        for quote in ['\'', '"'] {
            for section in sections {
                let opening = format!("{quote}{section}.");
                for (at, _) in source.match_indices(&opening) {
                    let rest = &source[at + opening.len()..];
                    let key: String = rest
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    // Only a whole quoted key: `'ui.x'`, not `'ui.x' + y` or a template.
                    if key.is_empty() || !rest[key.len()..].starts_with(quote) {
                        continue;
                    }
                    let text = &catalogue[section][key.as_str()];
                    if !(text["en"].is_string() && text["zh"].is_string()) {
                        problems.push(format!("{}: {section}.{key}", file.display()));
                    }
                }
            }
        }
        // A page error is named bare (`error: 'reloaded'`) and shown as `errors.<name>`.
        for (at, _) in source.match_indices("error: '") {
            let rest = &source[at + "error: '".len()..];
            let key: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            let text = &catalogue["errors"][key.as_str()];
            if !(text["en"].is_string() && text["zh"].is_string()) {
                problems.push(format!("{}: errors.{key}", file.display()));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// Every Trouble Brewing prompt has a control in the page (`FORMS` in
/// `web/answer.js`), so a whole game runs by clicking; the raw JSON box stays
/// a fallback for other rulesets, not a step of a Trouble Brewing game.
#[test]
fn every_tb_prompt_has_a_control() {
    let answer = std::fs::read_to_string(root().join("apps/grimoire/web/answer.js")).expect("read");
    let forms = answer
        .split_once("const FORMS = {")
        .and_then(|(_, rest)| rest.split_once("\n};"))
        .map(|(forms, _)| forms)
        .expect("FORMS in answer.js");
    let mut missing = Vec::new();
    for (name, variants) in vocabulary() {
        if !name.ends_with("Prompt") {
            continue;
        }
        for variant in variants {
            if !forms.contains(&format!("\n  {variant}: [")) {
                missing.push(format!("{name}::{variant}"));
            }
        }
    }
    assert!(missing.is_empty(), "no control for {missing:#?}");
}
