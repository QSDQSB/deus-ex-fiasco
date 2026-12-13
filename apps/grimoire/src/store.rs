//! Game files under `games/` (git-ignored): `{ config, setup, log, notes,
//! names, status }`, one per game, named by the time it started.

use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Write `value` to `path` so that a crash leaves either the old file or the
/// new one, never a truncated one: write a temporary file beside it, flush it
/// to disk, then rename it over the old.
pub fn save(path: &Path, value: &Value) -> std::io::Result<()> {
    use std::io::Write;
    let temporary = path.with_extension("json.tmp");
    let mut file = std::fs::File::create(&temporary)?;
    file.write_all(&serde_json::to_vec_pretty(value).unwrap_or_default())?;
    file.sync_all()?;
    std::fs::rename(&temporary, path)
}

pub fn load(path: &Path) -> Result<Value, String> {
    let bytes = std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    serde_json::from_slice(&bytes).map_err(|error| format!("{}: {error}", path.display()))
}

/// Whether `name` is a game file's own name, not a path elsewhere.
pub fn is_game_name(name: &str) -> bool {
    name.ends_with(".json")
        && name.len() > 5
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
        && !name.starts_with('.')
}

/// Saved games, newest first: each file's name, status and player count.
/// Temporary files left by a crash are not games and are not listed.
pub fn list(dir: &Path) -> Vec<Value> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| is_game_name(name))
        .collect();
    names.sort_by(|a, b| b.cmp(a));
    names
        .into_iter()
        .map(|name| {
            let game = load(&dir.join(&name)).unwrap_or(Value::Null);
            json!({
                "file": name,
                "status": game["status"],
                "players": game["config"]["players"].as_array().map_or(0, Vec::len),
            })
        })
        .collect()
}

/// A new game's file: `<YYYYMMDD-HHMMSS>.json`, in UTC, with a suffix if a
/// game already started in the same second.
pub fn new_file(dir: &Path) -> PathBuf {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let stamp = stamp(seconds);
    let mut path = dir.join(format!("{stamp}.json"));
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{stamp}-{n}.json"));
        n += 1;
    }
    path
}

/// `YYYYMMDD-HHMMSS` for seconds since 1970 (UTC), by the civil-from-days
/// algorithm, as the standard library has no calendar.
pub fn stamp(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let rest = seconds % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}{month:02}{day:02}-{:02}{:02}{:02}",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("grimoire-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("dir");
        dir
    }

    #[test]
    fn save_is_atomic() {
        let dir = dir("atomic");
        let file = dir.join("20261213-100000.json");
        save(&file, &json!({ "log": [1] })).expect("save");
        // A crash between writing the temporary file and renaming it leaves
        // the temporary file behind; the game is still the last good save.
        std::fs::write(file.with_extension("json.tmp"), "{\"log\": [1, 2").expect("write");
        assert_eq!(load(&file), Ok(json!({ "log": [1] })));
        assert_eq!(list(&dir).len(), 1, "a temporary file is not a game");
        // The next save replaces both.
        save(&file, &json!({ "log": [1, 2] })).expect("save");
        assert_eq!(load(&file), Ok(json!({ "log": [1, 2] })));
        assert!(!file.with_extension("json.tmp").exists());
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn games_are_listed_newest_first() {
        let dir = dir("list");
        save(&dir.join("20261212-090000.json"), &json!({})).expect("save");
        save(
            &dir.join("20261213-090000.json"),
            &json!({ "status": "TERMINAL" }),
        )
        .expect("save");
        let list = list(&dir);
        assert_eq!(list[0]["file"], "20261213-090000.json");
        assert_eq!(list[0]["status"], "TERMINAL");
        assert_eq!(list[1]["file"], "20261212-090000.json");
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn only_plain_game_names_are_accepted() {
        assert!(is_game_name("20261213-101500.json"));
        assert!(!is_game_name("../secret.json"));
        assert!(!is_game_name(".x.json"));
        assert!(!is_game_name("a/b.json"));
        assert!(!is_game_name("game.json.tmp"));
    }

    #[test]
    fn stamps_are_calendar_dates() {
        assert_eq!(stamp(0), "19700101-000000");
        assert_eq!(stamp(1_797_163_200), "20261213-120000");
        assert_eq!(stamp(951_782_400), "20000229-000000");
    }
}
