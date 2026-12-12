//! `cargo pin`: fetch every source in `specs/ruleset-registry/pin-plan.yaml`
//! at its current version, commit the text under `specs/sources/` and write
//! `specs/ruleset-registry/sources.yaml`.
//!
//! `cargo pin inferred` fetches nothing. It checks the English texts under
//! `specs/sources/en-inferred/`, which this repository writes from Chinese
//! passages the English text lacks, against the pinned Chinese text, and
//! rewrites only their entries at the end of `sources.yaml`. A full pin
//! writes those entries too.
//!
//! `cargo pin files` fetches only the plan's `scriptToolFiles` and records
//! them in `sources.yaml` where a full pin puts them, leaving every other pin
//! as it is.
//!
//! It only fetches and records. What is pinned is decided in the plan, and a
//! changed pin shows up as a diff for a person to read. Requests go through
//! `curl`, so the machine's own proxy and certificate settings apply.

use base64::Engine;
use serde::Deserialize;
use serde_json::Value;
use sha1::Sha1;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::thread::sleep;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Sent with every request, so the sites can see what is fetching and why.
const USER_AGENT: &str = "rule-source-pinner/0.1 (automated; fetches a page once to pin its hash)";
/// Titles per wiki request.
const BATCH: usize = 20;
/// Pause between requests to the same site.
const PAUSE: Duration = Duration::from_millis(300);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Plan {
    ruleset_version: String,
    script_tool: String,
    editions: Vec<String>,
    excluded_teams: Vec<String>,
    #[serde(default)]
    script_tool_files: Vec<ToolFile>,
    en_wiki: Wiki,
    zh_wiki: Wiki,
    zh_helper: Helper,
    #[serde(default)]
    zh_titles: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Wiki {
    api: String,
    pages: Vec<Page>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Page {
    slug: String,
    title: String,
    authority: String,
}

/// A file of the script tool, pinned as it is.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ToolFile {
    slug: String,
    /// Path on the script tool's site.
    path: String,
    title: String,
    /// A text the file must contain, so that another page served in its place is refused.
    contains: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Helper {
    roles: String,
    /// The helper site's id for a character, where it is not the script tool's.
    #[serde(default)]
    ids: BTreeMap<String, String>,
}

/// One character of the planned editions, from the script tool's data.
struct Character {
    id: String,
    name: String,
    edition: String,
}

/// One source ready to be written.
struct Pinned {
    id: String,
    title: String,
    authority: String,
    language: &'static str,
    url: String,
    version: String,
    /// Path under the repository root.
    file: String,
    bytes: Vec<u8>,
    notes: Option<String>,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn curl(url: &str, query: &[(&str, &str)]) -> Result<Vec<u8>, String> {
    let mut command = Command::new("curl");
    command.args(["--silent", "--show-error", "--fail", "--max-time", "120"]);
    command.args(["--retry", "2", "--user-agent", USER_AGENT]);
    if !query.is_empty() {
        command.arg("--get");
    }
    for (key, value) in query {
        command.args(["--data-urlencode", &format!("{key}={value}")]);
    }
    let output = command
        .arg(url)
        .output()
        .map_err(|error| format!("could not run curl: {error}"))?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(format!(
            "{url}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

fn text(bytes: Vec<u8>, what: &str) -> Result<String, String> {
    String::from_utf8(bytes).map_err(|_| format!("{what} is not UTF-8"))
}

/// The first occurrence in `haystack` of `prefix`, then characters accepted by
/// `body`, then `suffix`; returned without the prefix.
fn find_token<'a>(
    haystack: &'a str,
    prefix: &str,
    suffix: &str,
    body: impl Fn(char) -> bool,
) -> Option<&'a str> {
    haystack.match_indices(prefix).find_map(|(at, _)| {
        let rest = haystack.get(at + prefix.len()..)?;
        let end = rest.find(|c| !body(c)).unwrap_or(rest.len());
        let (token, after) = rest.split_at(end);
        (!token.is_empty() && after.starts_with(suffix))
            .then(|| rest.get(..end + suffix.len()))
            .flatten()
    })
}

fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

/// The script tool's character data, jinxes and night order, and the
/// characters of the planned editions.
fn script_tool(plan: &Plan) -> Result<(Vec<Pinned>, Vec<Character>), String> {
    let base = plan.script_tool.trim_end_matches('/');
    let index = text(curl(&format!("{base}/"), &[])?, "the script tool's page")?;
    let bundle_name = find_token(&index, "/assets/index-", ".js", is_name_char)
        .map(|rest| format!("index-{rest}"))
        .ok_or("the script tool's page names no /assets/index-*.js bundle")?;
    let bundle_bytes = curl(&format!("{base}/assets/{bundle_name}"), &[])?;
    let bundle_hash = hex(&Sha256::digest(&bundle_bytes));
    let bundle = text(bundle_bytes, "the script tool's bundle")?;

    let mut pinned = Vec::new();
    let mut roles = Vec::new();
    for (what, title) in [("roles", "character data"), ("jinxes", "jinxes")] {
        let name = find_token(&bundle, &format!("/assets/{what}-"), ".json", is_name_char)
            .map(|rest| format!("{what}-{rest}"))
            .ok_or(format!("the script tool's bundle names no {what}-*.json"))?;
        let url = format!("{base}/assets/{name}");
        let bytes = curl(&url, &[])?;
        let parsed: Value = serde_json::from_slice(&bytes)
            .map_err(|error| format!("{url} is not JSON: {error}"))?;
        if what == "roles" {
            roles = parsed.as_array().cloned().ok_or("roles is not a list")?;
        }
        pinned.push(Pinned {
            id: format!("script-tool-{what}"),
            title: format!("Script tool {title}"),
            authority: String::from("official"),
            language: "en",
            url,
            version: name,
            file: format!("specs/sources/script-tool/{what}.json"),
            bytes,
            notes: None,
        });
    }

    // The night order is not a file of its own: the bundle carries it as a
    // base64 data URL registered under the name /data/nightsheet.json.
    let marker = "/data/nightsheet.json";
    let after = bundle
        .find(marker)
        .and_then(|at| bundle.get(at..))
        .ok_or("the script tool's bundle has no night sheet")?;
    let encoded = find_token(after, "data:application/json;base64,", "", |c| {
        c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '='
    })
    .ok_or("the night sheet is not an embedded data URL")?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|error| format!("the night sheet does not decode: {error}"))?;
    let sheet: Value = serde_json::from_slice(&bytes)
        .map_err(|error| format!("the night sheet is not JSON: {error}"))?;
    for night in ["firstNight", "otherNight"] {
        if sheet.get(night).and_then(Value::as_array).is_none() {
            return Err(format!("the night sheet has no {night} list"));
        }
    }
    pinned.push(Pinned {
        id: String::from("script-tool-nightsheet"),
        title: String::from("Script tool night order"),
        authority: String::from("official"),
        language: "en",
        url: format!("{base}/assets/{bundle_name}"),
        version: bundle_name,
        file: String::from("specs/sources/script-tool/nightsheet.json"),
        bytes,
        notes: Some(format!(
            "Decoded from the data URL the bundle registers as /data/nightsheet.json. Bundle sha256 {bundle_hash}."
        )),
    });

    pinned.extend(tool_files(plan, &today())?);

    let field = |role: &Value, key: &str| -> Result<String, String> {
        role.get(key)
            .and_then(Value::as_str)
            .map(String::from)
            .ok_or(format!(
                "a character in the script tool's data has no {key}"
            ))
    };
    let mut characters = Vec::new();
    for edition in &plan.editions {
        for role in &roles {
            if field(role, "edition")? == *edition
                && !plan.excluded_teams.contains(&field(role, "team")?)
            {
                characters.push(Character {
                    id: field(role, "id")?,
                    name: field(role, "name")?,
                    edition: edition.clone(),
                });
            }
        }
    }
    Ok((pinned, characters))
}

/// The plan's `scriptToolFiles`, fetched by their path.
fn tool_files(plan: &Plan, retrieved: &str) -> Result<Vec<Pinned>, String> {
    let base = plan.script_tool.trim_end_matches('/');
    plan.script_tool_files
        .iter()
        .map(|file| {
            let url = format!("{base}/{}", file.path);
            let bytes = curl(&url, &[])?;
            if !String::from_utf8_lossy(&bytes).contains(&file.contains) {
                return Err(format!("{url} does not contain \"{}\"", file.contains));
            }
            let name = file.path.rsplit('/').next().unwrap_or(&file.path);
            Ok(Pinned {
                id: format!("script-tool-{}", file.slug),
                title: file.title.clone(),
                authority: String::from("official"),
                language: "en",
                url,
                version: retrieved.to_string(),
                file: format!("specs/sources/script-tool/{name}"),
                bytes,
                notes: Some(String::from(
                    "The file as served. It has no version of its own; the sha256 pins it.",
                )),
            })
        })
        .collect()
}

/// The current revision of each of `pages`, as the wiki's own wikitext.
fn wiki(
    api: &str,
    pages: &[Page],
    prefix: &str,
    language: &'static str,
) -> Result<Vec<Pinned>, String> {
    let page_address = api.trim_end_matches("api.php");
    let mut pinned = Vec::new();
    for batch in pages.chunks(BATCH) {
        let titles: Vec<&str> = batch.iter().map(|page| page.title.as_str()).collect();
        let body = curl(
            api,
            &[
                ("action", "query"),
                ("prop", "revisions"),
                ("rvprop", "ids|timestamp|sha1|content"),
                ("rvslots", "main"),
                ("titles", &titles.join("|")),
                ("format", "json"),
                ("formatversion", "2"),
            ],
        )?;
        let reply: Value =
            serde_json::from_slice(&body).map_err(|error| format!("{api}: {error}"))?;
        let found = reply
            .pointer("/query/pages")
            .and_then(Value::as_array)
            .ok_or(format!("{api}: the reply lists no pages"))?;
        for page in batch {
            let title = &page.title;
            let revision = found
                .iter()
                .find(|entry| entry.get("title").and_then(Value::as_str) == Some(title))
                .and_then(|entry| entry.pointer("/revisions/0"))
                .ok_or(format!("{api}: no page is titled exactly \"{title}\""))?;
            let read = |pointer: &str| revision.pointer(pointer).and_then(Value::as_str);
            let (Some(revid), Some(timestamp), Some(sha1), Some(content)) = (
                revision.get("revid").and_then(Value::as_u64),
                read("/timestamp"),
                read("/sha1"),
                read("/slots/main/content"),
            ) else {
                return Err(format!("{api}: the revision of \"{title}\" is incomplete"));
            };
            if hex(&Sha1::digest(content.as_bytes())) != sha1 {
                return Err(format!(
                    "{api}: the text of \"{title}\" does not match the hash the wiki gives for it"
                ));
            }
            if content.trim_start().starts_with('#') {
                return Err(format!(
                    "{api}: \"{title}\" is a redirect; name its target in the plan"
                ));
            }
            pinned.push(Pinned {
                id: format!("{prefix}-{}", page.slug),
                title: title.clone(),
                authority: page.authority.clone(),
                language,
                url: format!("{page_address}index.php?oldid={revid}"),
                version: revid.to_string(),
                file: format!("specs/sources/{prefix}/{}.wiki", page.slug),
                bytes: content.as_bytes().to_vec(),
                notes: Some(format!("Wikitext of the revision of {timestamp}.")),
            });
        }
        sleep(PAUSE);
    }
    Ok(pinned)
}

fn percent_decoded(encoded: &str) -> Option<String> {
    let mut bytes = Vec::new();
    let mut rest = encoded.as_bytes();
    while let Some((&first, tail)) = rest.split_first() {
        if first == b'%' {
            let (code, tail) = tail.split_at_checked(2)?;
            bytes.push(u8::from_str_radix(std::str::from_utf8(code).ok()?, 16).ok()?);
            rest = tail;
        } else {
            bytes.push(first);
            rest = tail;
        }
    }
    String::from_utf8(bytes).ok()
}

/// What a reader of the page sees: the text between the tags, one piece per line.
fn visible_text(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        let (before, tag) = rest.split_at(at);
        out.push_str(before);
        out.push('\n');
        let skip_to = [
            ("<script", "</script>"),
            ("<style", "</style>"),
            ("<!--", "-->"),
        ]
        .iter()
        .find(|(open, _)| tag.starts_with(open))
        .map_or(">", |(_, close)| close);
        rest = match tag.find(skip_to) {
            Some(end) => tag.get(end + skip_to.len()..).unwrap_or(""),
            None => "",
        };
    }
    out.push_str(rest);
    let decoded = [
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&#x27;", "'"),
        ("&#39;", "'"),
        ("&nbsp;", " "),
        ("&amp;", "&"),
    ]
    .iter()
    .fold(out, |text, (entity, plain)| text.replace(entity, plain));
    let lines: Vec<&str> = decoded
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    lines.join("\n") + "\n"
}

/// Letters and digits only, in lower case, so that "Fortune Teller",
/// "fortuneteller" and "Fortune_Teller" compare equal.
fn squashed(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// The helper site's page for each character, and the 钟楼百科 title it links to.
fn helper(
    plan: &Plan,
    characters: &[Character],
    retrieved: &str,
) -> Result<(Vec<Pinned>, BTreeMap<String, String>), String> {
    let wiki_page = plan.zh_wiki.api.trim_end_matches("api.php");
    let link = format!("{wiki_page}index.php?title=");
    let mut pinned = Vec::new();
    let mut titles = BTreeMap::new();
    for character in characters {
        let helper_id = plan
            .zh_helper
            .ids
            .get(&character.id)
            .unwrap_or(&character.id);
        let url = format!("{}{helper_id}", plan.zh_helper.roles);
        let html = text(curl(&url, &[])?, &url)?;
        let page = visible_text(&html);
        if !squashed(&page).contains(&squashed(&character.name)) {
            return Err(format!("{url} does not mention \"{}\"", character.name));
        }
        let title = html
            .find(&link)
            .and_then(|at| html.get(at + link.len()..))
            .and_then(|rest| rest.split(['"', '&', '#']).next())
            .and_then(percent_decoded)
            .ok_or(format!("{url} links to no 钟楼百科 page"))?;
        pinned.push(Pinned {
            id: format!("zh-ran-{}", character.id),
            title: format!("{title} ({})", character.name),
            authority: String::from("crosscheck"),
            language: "zh",
            url,
            version: retrieved.to_string(),
            file: format!("specs/sources/zh-ran/{}.txt", character.id),
            bytes: page.into_bytes(),
            notes: Some(String::from(
                "Visible text of the page, extracted by cargo pin. The site has no revisions.",
            )),
        });
        titles.insert(character.id.clone(), title);
        sleep(PAUSE);
    }
    Ok((pinned, titles))
}

/// Today's date in UTC, as YYYY-MM-DD.
fn today() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    // Days since 1970-01-01 to a civil date (Howard Hinnant's algorithm).
    let days = i64::try_from(seconds / 86_400).unwrap_or(0) + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

fn quoted(text: &str) -> String {
    // A JSON string is also a YAML double-quoted string.
    serde_json::to_string(text).unwrap_or_default()
}

fn sources_yaml(plan: &Plan, pinned: &[Pinned], retrieved: &str) -> String {
    let mut out = format!(
        "# Written by `cargo pin` from pin-plan.yaml. Do not edit by hand: change the\n\
         # plan and pin again, then read the diff.\n\n\
         rulesetVersion: {}\nsources:\n",
        quoted(&plan.ruleset_version)
    );
    for source in pinned {
        out.push_str(&entry(source, retrieved));
    }
    out
}

fn entry(source: &Pinned, retrieved: &str) -> String {
    let mut out = format!(
        "  - id: {}\n    title: {}\n    authority: {}\n    language: {}\n    url: {}\n    version: {}\n    retrieved: {retrieved}\n    file: {}\n    sha256: {}\n",
        source.id,
        quoted(&source.title),
        source.authority,
        source.language,
        quoted(&source.url),
        quoted(&source.version),
        source.file,
        hex(&Sha256::digest(&source.bytes)),
    );
    if let Some(notes) = &source.notes {
        out.push_str(&format!("    notes: {}\n", quoted(notes)));
    }
    out
}

/// Pins only the plan's `scriptToolFiles`: replaces their entries in
/// `sources.yaml`, or adds them after the last script tool entry, as a full
/// pin orders them. Every other line stays as it is.
fn pin_files(root: &Path) -> Result<usize, String> {
    let plan_text = fs::read_to_string(root.join("specs/ruleset-registry/pin-plan.yaml"))
        .map_err(|error| format!("pin-plan.yaml: {error}"))?;
    let plan: Plan =
        serde_saphyr::from_str(&plan_text).map_err(|error| format!("pin-plan.yaml: {error}"))?;
    let retrieved = today();
    let files = tool_files(&plan, &retrieved)?;
    let path = root.join("specs/ruleset-registry/sources.yaml");
    let current = fs::read_to_string(&path).map_err(|error| format!("sources.yaml: {error}"))?;
    // Each chunk is the header, one entry, or the inferred section's comment.
    let mut chunks: Vec<String> = Vec::new();
    for line in current.split_inclusive('\n') {
        match chunks.last_mut() {
            Some(chunk) if !line.starts_with("  - id: ") && line != INFERRED_SECTION => {
                chunk.push_str(line);
            }
            _ => chunks.push(String::from(line)),
        }
    }
    let ids: Vec<String> = files
        .iter()
        .map(|file| format!("  - id: {}\n", file.id))
        .collect();
    chunks.retain(|chunk| !ids.iter().any(|id| chunk.starts_with(id.as_str())));
    let after = chunks
        .iter()
        .rposition(|chunk| chunk.starts_with("  - id: script-tool-"))
        .ok_or("sources.yaml lists no script tool entry")?;
    for (offset, file) in files.iter().enumerate() {
        fs::write(root.join(&file.file), &file.bytes)
            .map_err(|error| format!("{}: {error}", file.file))?;
        chunks.insert(after + 1 + offset, entry(file, &retrieved));
    }
    fs::write(&path, chunks.concat()).map_err(|error| format!("sources.yaml: {error}"))?;
    Ok(files.len())
}

fn pin(root: &Path) -> Result<(), String> {
    let registry = root.join("specs/ruleset-registry");
    let plan_text = fs::read_to_string(registry.join("pin-plan.yaml"))
        .map_err(|error| format!("pin-plan.yaml: {error}"))?;
    let plan: Plan =
        serde_saphyr::from_str(&plan_text).map_err(|error| format!("pin-plan.yaml: {error}"))?;
    let retrieved = today();

    eprintln!("script tool ...");
    let (mut pinned, characters) = script_tool(&plan)?;
    for edition in &plan.editions {
        let count = characters.iter().filter(|c| c.edition == *edition).count();
        eprintln!("  {edition}: {count} characters");
    }
    let character_pages = |title: &dyn Fn(&Character) -> Result<String, String>| {
        characters
            .iter()
            .map(|character| {
                Ok(Page {
                    slug: character.id.clone(),
                    title: title(character)?,
                    authority: String::from("official"),
                })
            })
            .collect::<Result<Vec<Page>, String>>()
    };

    eprintln!("English wiki ...");
    let mut english = plan.en_wiki.pages.clone();
    english.extend(character_pages(&|character| Ok(character.name.clone()))?);
    pinned.extend(wiki(&plan.en_wiki.api, &english, "en-wiki", "en")?);

    eprintln!("Chinese helper site ...");
    let (copies, linked) = helper(&plan, &characters, &retrieved)?;

    eprintln!("Chinese wiki ...");
    let mut chinese = plan.zh_wiki.pages.clone();
    chinese.extend(character_pages(&|character| {
        plan.zh_titles
            .get(&character.id)
            .or_else(|| linked.get(&character.id))
            .cloned()
            .ok_or(format!("no 钟楼百科 title for {}", character.id))
    })?);
    let chinese = wiki(&plan.zh_wiki.api, &chinese, "zh-wiki", "zh")?;
    // The title of a character's Chinese page came from the unofficial helper
    // site. Accept it only if the page itself names the character in English,
    // unless the plan gives the title outright.
    let unconfirmed: Vec<String> = characters
        .iter()
        .filter(|character| !plan.zh_titles.contains_key(&character.id))
        .filter_map(|character| {
            let page = chinese
                .iter()
                .find(|source| source.id == format!("zh-wiki-{}", character.id))?;
            let body = squashed(&String::from_utf8_lossy(&page.bytes));
            let named = body.contains(&squashed(&character.id))
                || body.contains(&squashed(&character.name));
            (!named).then(|| format!("{} -> {}", character.id, page.title))
        })
        .collect();
    if !unconfirmed.is_empty() {
        return Err(format!(
            "these 钟楼百科 pages do not name their character in English; confirm each title under zhTitles in the plan:\n  {}",
            unconfirmed.join("\n  ")
        ));
    }
    pinned.extend(chinese);
    pinned.extend(copies);

    // Everything was fetched and checked. Only now replace what is on disk.
    write(root, &plan, &pinned, &retrieved).map_err(|problem| {
        format!("{problem}\nspecs/sources may be incomplete: fix the cause and pin again")
    })?;
    eprintln!(
        "pinned {} sources for {} characters; read the diff before committing",
        pinned.len(),
        characters.len()
    );
    Ok(())
}

fn write(root: &Path, plan: &Plan, pinned: &[Pinned], retrieved: &str) -> Result<(), String> {
    let sources = root.join("specs/sources");
    for directory in ["script-tool", "en-wiki", "zh-wiki", "zh-ran"] {
        let directory = sources.join(directory);
        if directory.exists() {
            fs::remove_dir_all(&directory).map_err(|error| error.to_string())?;
        }
        fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    }
    for source in pinned {
        fs::write(root.join(&source.file), &source.bytes)
            .map_err(|error| format!("{}: {error}", source.file))?;
    }
    fs::write(
        root.join("specs/ruleset-registry/sources.yaml"),
        sources_yaml(plan, pinned, retrieved),
    )
    .map_err(|error| format!("sources.yaml: {error}"))
}

/// Starts the part of `sources.yaml` that lists the inferred English texts.
const INFERRED_SECTION: &str =
    "  # English inferred in this repository from Chinese passages (D25); not official text.\n";
/// Line of an inferred file naming the Chinese source and the hash of the text it was read from.
const INFERRED_FROM: &str = "Inferred from: ";
/// Line of an inferred file after which comes a Chinese passage, quoted with `> `.
const CHINESE_PASSAGE: &str = "Chinese passage:";

#[derive(Deserialize)]
struct Recorded {
    sources: Vec<RecordedSource>,
}

#[derive(Deserialize)]
struct RecordedSource {
    id: String,
    authority: String,
    language: String,
    url: Option<String>,
    version: String,
    retrieved: String,
    file: Option<String>,
    sha256: Option<String>,
}

/// Checks one inferred file against the pinned Chinese text it renders and
/// returns its entry for `sources.yaml`.
fn inferred_entry(
    root: &Path,
    recorded: &[RecordedSource],
    slug: &str,
    file: &str,
) -> Result<String, String> {
    let bytes = fs::read(root.join(file)).map_err(|error| format!("{file}: {error}"))?;
    let text = String::from_utf8(bytes.clone()).map_err(|_| format!("{file} is not UTF-8"))?;
    let title = text
        .lines()
        .find_map(|line| line.strip_prefix("# "))
        .ok_or(format!("{file} has no title line"))?;
    let (origin, hash) = text
        .lines()
        .find_map(|line| line.strip_prefix(INFERRED_FROM))
        .and_then(|rest| rest.split_once(", sha256 "))
        .ok_or(format!(
            "{file} has no line \"{INFERRED_FROM}<source id>, sha256 <hash>\""
        ))?;
    let chinese = recorded
        .iter()
        .find(|source| source.id == origin)
        .filter(|source| source.authority == "official" && source.language == "zh")
        .ok_or(format!(
            "{file} is inferred from {origin}, which is not a pinned official Chinese source"
        ))?;
    if chinese.sha256.as_deref() != Some(hash.trim()) {
        return Err(format!(
            "{file} was inferred from another version of {origin}; the Chinese text changed, so infer the English again"
        ));
    }
    let chinese_file = chinese
        .file
        .as_ref()
        .ok_or(format!("{origin} has no committed text"))?;
    let chinese_text = fs::read_to_string(root.join(chinese_file))
        .map_err(|error| format!("{chinese_file}: {error}"))?;
    let mut lines = text.lines();
    let mut passages = 0_usize;
    while let Some(line) = lines.next() {
        if line.trim() != CHINESE_PASSAGE {
            continue;
        }
        let passage = lines
            .by_ref()
            .find(|line| !line.trim().is_empty())
            .and_then(|line| line.strip_prefix("> "))
            .ok_or(format!(
                "{file}: \"{CHINESE_PASSAGE}\" is not followed by a passage quoted with \"> \""
            ))?;
        if !chinese_text.contains(passage) {
            return Err(format!(
                "{file}: this passage is not in {chinese_file}: {passage}"
            ));
        }
        passages += 1;
    }
    if passages == 0 {
        return Err(format!("{file} quotes no Chinese passage"));
    }
    Ok(format!(
        "  - id: en-inferred-{slug}\n    title: {}\n    authority: inferred\n    language: en\n    inferredFrom: {origin}\n    url: {}\n    version: {}\n    retrieved: {}\n    file: {file}\n    sha256: {}\n    notes: {}\n",
        quoted(title),
        quoted(chinese.url.as_deref().unwrap_or_default()),
        quoted(&chinese.version),
        chinese.retrieved,
        hex(&Sha256::digest(&bytes)),
        quoted(&format!(
            "{passages} passages, each rendered in English in this repository from {origin}. Not official English text."
        )),
    ))
}

/// Rewrites the inferred entries at the end of `sources.yaml` and returns how many there are.
fn write_inferred(root: &Path) -> Result<usize, String> {
    let path = root.join("specs/ruleset-registry/sources.yaml");
    let current = fs::read_to_string(&path).map_err(|error| format!("sources.yaml: {error}"))?;
    let recorded: Recorded =
        serde_saphyr::from_str(&current).map_err(|error| format!("sources.yaml: {error}"))?;
    let pinned = current
        .split_once(INFERRED_SECTION)
        .map_or(current.as_str(), |(before, _)| before);
    let directory = root.join("specs/sources/en-inferred");
    let mut slugs = Vec::new();
    if directory.exists() {
        for item in fs::read_dir(&directory).map_err(|error| error.to_string())? {
            let name = item
                .map_err(|error| error.to_string())?
                .file_name()
                .into_string()
                .map_err(|name| format!("en-inferred/{name:?} is not a UTF-8 name"))?;
            let slug = name
                .strip_suffix(".md")
                .ok_or(format!("en-inferred/{name} is not a .md file"))?;
            slugs.push(String::from(slug));
        }
    }
    // Directory order is not stable; the entries are.
    slugs.sort();
    let mut out = String::from(pinned);
    if !slugs.is_empty() {
        out.push_str(INFERRED_SECTION);
    }
    for slug in &slugs {
        let file = format!("specs/sources/en-inferred/{slug}.md");
        out.push_str(&inferred_entry(root, &recorded.sources, slug, &file)?);
    }
    fs::write(&path, out).map_err(|error| format!("sources.yaml: {error}"))?;
    Ok(slugs.len())
}

fn main() -> ExitCode {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mode = std::env::args().nth(1);
    let outcome = match mode.as_deref() {
        None => pin(&root).and_then(|()| {
            write_inferred(&root).map_err(|problem| {
                format!("{problem}\nsources.yaml now lists no inferred English: fix the cause and run `cargo pin inferred`")
            })
        }),
        Some("inferred") => write_inferred(&root),
        Some("files") => pin_files(&root),
        Some(other) => Err(format!(
            "unknown mode \"{other}\"; run `cargo pin`, `cargo pin inferred` or `cargo pin files`"
        )),
    };
    let what = if mode.as_deref() == Some("files") {
        "script tool files pinned; read the diff before committing"
    } else {
        "inferred English texts recorded"
    };
    match outcome.map(|count| eprintln!("{count} {what}")) {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("Pinning failed.\n{problem}");
            ExitCode::FAILURE
        }
    }
}
