//! A thin driver over the runtime boundary. It holds no game logic: everything
//! it prints comes from a report, and everything it sends is an input.

use clocktower_domain::{DecisionId, GameConfig, Input, RuleStatus, Status};
use clocktower_harness::{Rule, SuiteLocation, format_ledger, load_suite, run_conformance};
use clocktower_runtime::{Playable, Report, playable};
use clocktower_synthetic::Synthetic;
use serde_json::Value;
use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

mod dashboard;
mod decisions;
mod next;
mod progress;

const USAGE: &str = "Usage:
  cargo ledger [--synthetic]          Coverage ledger: every rule with its status and evidence.
  cargo dashboard [<out dir>]         Write the bilingual progress page (default target/dashboard).
  cargo next [--json] [--lang zh]     The ready work, by role, read from the repository.
  cargo next --bar <stage>[,<stage>]  The rules of those stages' rows below the prototype bar (M1c's exit).
  cargo play <ruleset> <setup>        Play a game. <setup> is JSON, with the seating as an optional key
                                      players: [{ id, seat, name }]; answers are read from stdin,
                                      one per line: [decision number] <answer JSON>";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn playables() -> Vec<Box<dyn Playable>> {
    let mut all = clocktower_rulesets::all();
    all.push(playable::<Synthetic>());
    all
}

fn real_location(root: PathBuf) -> SuiteLocation {
    SuiteLocation {
        registry_dir: root.join("specs/ruleset-registry"),
        fixtures_dir: root.join("tests/fixtures"),
        root,
    }
}

fn real_report(root: PathBuf) -> clocktower_harness::ConformanceReport {
    run_conformance(&real_location(root), &clocktower_rulesets::all())
}

/// Whether a rule is implemented on `origin/main` for `ruleset`: its file
/// there says IMPLEMENTED_UNVERIFIED or VERIFIED_AGAINST_CASES for that script
/// (a general rule keeps its status per script, D-arch-general-rules-per-script).
/// `None` when git or the branch cannot be read; a local `main` is never read
/// instead, as it may be stale.
fn merged(root: &Path, file: &str, ruleset: &str, rule: &str) -> Option<bool> {
    let git = |args: &[&str]| {
        Command::new("git")
            .current_dir(root)
            .args(args)
            .output()
            .ok()
    };
    if !git(&[
        "rev-parse",
        "--verify",
        "--quiet",
        "refs/remotes/origin/main",
    ])?
    .status
    .success()
    {
        return None;
    }
    let shown = git(&["show", &format!("refs/remotes/origin/main:{file}")])?;
    if !shown.status.success() {
        return Some(false); // the file is not on origin/main
    }
    let rules: Vec<clocktower_harness::Rule> =
        serde_saphyr::from_str(&String::from_utf8_lossy(&shown.stdout)).ok()?;
    Some(rules.into_iter().flat_map(Rule::per_script).any(|r| {
        r.id == rule
            && r.ruleset == ruleset
            && matches!(
                r.status,
                RuleStatus::ImplementedUnverified | RuleStatus::VerifiedAgainstCases
            )
    }))
}

/// `merged` for each rule of the suite, by ruleset and id, read from the file
/// that registers it.
fn on_main<'a>(
    root: &'a Path,
    suite: &'a clocktower_harness::Suite,
) -> impl Fn(&str, &str) -> Option<bool> + 'a {
    move |ruleset, rule| {
        let (file, _) = suite
            .rules
            .iter()
            .find(|(_, r)| r.id == rule && r.ruleset == ruleset)?;
        merged(root, file, ruleset, rule)
    }
}

fn next(args: &[String]) -> ExitCode {
    let root = root();
    let zh = match args.iter().position(|a| a == "--lang") {
        None => false,
        Some(i) => match args.get(i + 1).map(String::as_str) {
            Some("zh") => true,
            Some("en") => false,
            _ => {
                eprintln!("! --lang takes en or zh\n{USAGE}");
                return ExitCode::from(2);
            }
        },
    };
    let report = real_report(root.clone());
    if !report.violations.is_empty() {
        eprintln!("! the ledger has violations; run cargo ledger");
        return ExitCode::FAILURE;
    }
    let suite = load_suite(&real_location(root.clone()));
    let built = progress::rows(&root, &suite, &report, &dashboard::blob(&root))
        .and_then(|rows| progress::roadmap(&root, &rows).map(|stages| (rows, stages)));
    let (rows, stages) = match built {
        Ok(built) => built,
        Err(problems) => {
            for problem in problems {
                eprintln!("! {problem}");
            }
            return ExitCode::FAILURE;
        }
    };
    if let Some(i) = args.iter().position(|a| a == "--bar") {
        let Some(ids) = args.get(i + 1) else {
            eprintln!("! --bar takes stage ids, comma-separated\n{USAGE}");
            return ExitCode::from(2);
        };
        let ids: Vec<&str> = ids.split(',').collect();
        return match progress::bar_gaps(&report, &rows, &stages, &ids) {
            Ok(gaps) => {
                for gap in &gaps {
                    println!("{gap}");
                }
                println!(
                    "{} rule(s) of {} below the bar: implemented with a passing independent fixture, UNRESOLVED_RULING (the engine stops), or out of reach.",
                    gaps.len(),
                    ids.join(", ")
                );
                ExitCode::SUCCESS
            }
            Err(problem) => {
                eprintln!("! {problem}");
                ExitCode::from(2)
            }
        };
    }
    let items = match next::next(&root, &rows, &stages, &on_main(&root, &suite)) {
        Ok(items) => items,
        Err(problems) => {
            for problem in problems {
                eprintln!("! {problem}");
            }
            return ExitCode::FAILURE;
        }
    };
    if args.iter().any(|arg| arg == "--json") {
        match serde_json::to_string_pretty(&items) {
            Ok(json) => println!("{json}"),
            Err(error) => {
                eprintln!("! the list cannot be written as JSON: {error}");
                return ExitCode::FAILURE;
            }
        }
    } else {
        let current = progress::current(&stages).map(|s| s.id.as_str());
        print!("{}", next::render(&items, current, zh));
    }
    ExitCode::SUCCESS
}

fn dashboard(args: &[String]) -> ExitCode {
    let root = root();
    let out = args
        .first()
        .map_or_else(|| root.join("target/dashboard"), PathBuf::from);
    let report = real_report(root.clone());
    if !report.violations.is_empty() {
        eprintln!("! the ledger has violations; run cargo ledger");
        return ExitCode::FAILURE;
    }
    let suite = load_suite(&real_location(root.clone()));
    match dashboard::build(&root, &report, &on_main(&root, &suite)) {
        Ok(page) => {
            let file = out.join("index.html");
            match std::fs::create_dir_all(&out).and_then(|()| std::fs::write(&file, page)) {
                Ok(()) => {
                    // The routine publishes this path as printed, so it is given without `..`.
                    let file = std::fs::canonicalize(&file).unwrap_or(file);
                    println!("{}", file.display());
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("! {}: {error}", file.display());
                    ExitCode::FAILURE
                }
            }
        }
        Err(problems) => {
            for problem in problems {
                eprintln!("! {problem}");
            }
            ExitCode::FAILURE
        }
    }
}

fn ledger(args: &[String]) -> ExitCode {
    let root = root();
    let report = if args.iter().any(|arg| arg == "--synthetic") {
        let location = SuiteLocation {
            registry_dir: root.join("crates/synthetic/registry"),
            fixtures_dir: root.join("crates/synthetic/fixtures"),
            root,
        };
        run_conformance(&location, &[playable::<Synthetic>()])
    } else {
        real_report(root)
    };
    println!("{}", format_ledger(&report));
    if report.violations.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn show(report: &Report) {
    for diagnostic in &report.diagnostics {
        let code = serde_json::json!(diagnostic.code);
        println!("! {}: {}", code.as_str().unwrap_or("?"), diagnostic.message);
    }
    for event in &report.events {
        println!("  #{} {}  {}", event["seq"], event["event"], event["rules"]);
    }
    match report.status {
        Status::Terminal => println!(
            "Game over: {}",
            report.outcome.as_ref().unwrap_or(&Value::Null)
        ),
        Status::Blocked => println!("The engine cannot continue from here."),
        Status::Suspended => {}
    }
    for (index, decision) in report.pending.iter().enumerate() {
        println!(
            "? {}. {} [{}] {}",
            index + 1,
            decision["kind"].as_str().unwrap_or("?"),
            decision["rule"].as_str().unwrap_or("?"),
            decision["prompt"]
        );
    }
}

fn play(args: &[String]) -> ExitCode {
    let playables = playables();
    let (Some(ruleset), Some(setup)) = (
        args.first()
            .and_then(|id| playables.iter().find(|p| p.id() == id)),
        args.get(1),
    ) else {
        let ids: Vec<&str> = playables.iter().map(|p| p.id()).collect();
        eprintln!("{USAGE}\nRulesets: {}", ids.join(", "));
        return ExitCode::from(2);
    };
    let mut setup: Value = match serde_json::from_str(setup) {
        Ok(setup) => setup,
        Err(error) => {
            eprintln!("! the setup must be JSON: {error}");
            return ExitCode::from(2);
        }
    };
    // The seating travels in the setup's own "players" key, as a fixture's does.
    let players = match setup
        .as_object_mut()
        .and_then(|setup| setup.remove("players"))
    {
        None => Vec::new(),
        Some(players) => match serde_json::from_value(players) {
            Ok(players) => players,
            Err(error) => {
                eprintln!("! \"players\" must be a list of {{ id, seat, name }}: {error}");
                return ExitCode::from(2);
            }
        },
    };
    let config = GameConfig {
        ruleset: ruleset.id().to_string(),
        ruleset_version: ruleset.version().to_string(),
        players,
    };
    let mut session = match ruleset.create(config, setup) {
        Ok(session) => session,
        Err(diagnostics) => {
            for diagnostic in diagnostics {
                eprintln!("! {}", diagnostic.message);
            }
            return ExitCode::FAILURE;
        }
    };
    let mut report = session.advance(None);
    show(&report);

    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        if report.status != Status::Suspended {
            break;
        }
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        // An optional decision number, then the answer.
        let (number, answer) = match line.split_once(char::is_whitespace) {
            Some((first, rest)) if first.parse::<usize>().is_ok() => {
                (first.parse::<usize>().unwrap_or(1), rest)
            }
            _ => (1, line),
        };
        let Ok(answer) = serde_json::from_str::<Value>(answer) else {
            println!("! the answer must be JSON");
            continue;
        };
        let Some(decision) = number
            .checked_sub(1)
            .and_then(|index| report.pending.get(index))
            .and_then(|decision| decision["id"].as_u64())
        else {
            println!("! no pending decision has that number");
            continue;
        };
        report = session.advance(Some(Input {
            decision: DecisionId(decision),
            state_version: report.state_version,
            answer,
        }));
        show(&report);
    }
    if report.status == Status::Terminal {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((command, rest)) if command == "ledger" => ledger(rest),
        Some((command, rest)) if command == "next" => next(rest),
        Some((command, rest)) if command == "play" => play(rest),
        Some((command, rest)) if command == "dashboard" => dashboard(rest),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "rules/tb/x.yaml";

    fn rule_file(status: &str) -> String {
        format!(
            "- id: R-1\n  ruleset: x\n  title: t\n  source: {{ref: a, locator: b}}\n  status: {status}\n"
        )
    }

    fn git(dir: &Path, args: &[&str]) {
        // No signing and no hooks of the machine's own configuration.
        let out = Command::new("git")
            .current_dir(dir)
            .args([
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .output()
            .expect("git runs");
        assert!(out.status.success(), "{args:?}: {out:?}");
    }

    fn repo(name: &str, status: Option<&str>) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("clocktower-merged-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(dir.join("rules/tb")).expect("dir");
        git(&dir, &["init", "-q", "-b", "main"]);
        git(&dir, &["config", "user.name", "t"]);
        git(&dir, &["config", "user.email", "t@t"]);
        std::fs::write(dir.join("README"), "x").expect("write");
        if let Some(status) = status {
            std::fs::write(dir.join(FILE), rule_file(status)).expect("write");
        }
        git(&dir, &["add", "."]);
        git(&dir, &["commit", "-q", "-m", "c"]);
        git(&dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        dir
    }

    #[test]
    fn merged_reads_origin_main() {
        let implemented = repo("impl", Some("IMPLEMENTED_UNVERIFIED"));
        assert_eq!(merged(&implemented, FILE, "x", "R-1"), Some(true));
        assert_eq!(merged(&implemented, FILE, "x", "R-2"), Some(false));
        // A rule's status in one script says nothing of another (D-arch-general-rules-per-script).
        assert_eq!(merged(&implemented, FILE, "bmr", "R-1"), Some(false));
        let general = repo(
            "general",
            Some(
                "UNIMPLEMENTED\n  alsoIn:\n    - { ruleset: bmr, status: IMPLEMENTED_UNVERIFIED }",
            ),
        );
        assert_eq!(merged(&general, FILE, "bmr", "R-1"), Some(true));
        assert_eq!(merged(&general, FILE, "x", "R-1"), Some(false));
        std::fs::remove_dir_all(general).ok();
        let verified = repo("verified", Some("VERIFIED_AGAINST_CASES"));
        assert_eq!(merged(&verified, FILE, "x", "R-1"), Some(true));
        let unimplemented = repo("unimpl", Some("UNIMPLEMENTED"));
        assert_eq!(merged(&unimplemented, FILE, "x", "R-1"), Some(false));
        let absent = repo("absent", None);
        assert_eq!(merged(&absent, FILE, "x", "R-1"), Some(false));
        for dir in [implemented, verified, unimplemented, absent] {
            std::fs::remove_dir_all(dir).ok();
        }
    }

    #[test]
    fn merged_is_unknown_without_origin_main_even_with_a_local_main() {
        let dir = repo("nomain", Some("IMPLEMENTED_UNVERIFIED"));
        git(&dir, &["update-ref", "-d", "refs/remotes/origin/main"]);
        assert_eq!(merged(&dir, FILE, "x", "R-1"), None);
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn merged_reads_origin_main_not_a_stale_local_main() {
        let dir = repo("stale", Some("UNIMPLEMENTED"));
        std::fs::write(dir.join(FILE), rule_file("IMPLEMENTED_UNVERIFIED")).expect("write");
        git(&dir, &["commit", "-q", "-am", "implemented"]);
        git(&dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        git(&dir, &["reset", "-q", "--hard", "HEAD~1"]);
        assert_eq!(merged(&dir, FILE, "x", "R-1"), Some(true));
        std::fs::remove_dir_all(dir).ok();
    }
}
