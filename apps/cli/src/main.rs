//! A thin driver over the runtime boundary. It holds no game logic: everything
//! it prints comes from a report, and everything it sends is an input.

use clocktower_domain::{DecisionId, GameConfig, Input, Status};
use clocktower_harness::{SuiteLocation, format_ledger, run_conformance};
use clocktower_runtime::{Playable, Report, playable};
use clocktower_synthetic::Synthetic;
use serde_json::Value;
use std::io::BufRead;
use std::path::PathBuf;
use std::process::ExitCode;

mod dashboard;
#[allow(
    dead_code,
    reason = "consumed by cargo next and the dashboard grid in later tasks"
)]
mod progress;

const USAGE: &str = "Usage:
  cargo ledger [--synthetic]          Coverage ledger: every rule with its status and evidence.
  cargo dashboard [<out dir>]         Write the bilingual progress page (default target/dashboard).
  cargo play <ruleset> <setup>        Play a game. <setup> is JSON; answers are read from stdin,
                                      one per line: [decision number] <answer JSON>";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn playables() -> Vec<Box<dyn Playable>> {
    let mut all = clocktower_rulesets::all();
    all.push(playable::<Synthetic>());
    all
}

fn real_report(root: PathBuf) -> clocktower_harness::ConformanceReport {
    let location = SuiteLocation {
        registry_dir: root.join("specs/ruleset-registry"),
        fixtures_dir: root.join("tests/fixtures"),
        root,
    };
    run_conformance(&location, &clocktower_rulesets::all())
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
    match dashboard::build(&root, &report) {
        Ok(page) => {
            let file = out.join("index.html");
            match std::fs::create_dir_all(&out).and_then(|()| std::fs::write(&file, page)) {
                Ok(()) => {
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
    let setup: Value = match serde_json::from_str(setup) {
        Ok(setup) => setup,
        Err(error) => {
            eprintln!("! the setup must be JSON: {error}");
            return ExitCode::from(2);
        }
    };
    let config = GameConfig {
        ruleset: ruleset.id().to_string(),
        ruleset_version: ruleset.version().to_string(),
        players: Vec::new(),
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
        Some((command, rest)) if command == "play" => play(rest),
        Some((command, rest)) if command == "dashboard" => dashboard(rest),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
