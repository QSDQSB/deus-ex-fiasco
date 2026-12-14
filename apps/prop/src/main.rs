//! `cargo prop <command>`. A thin driver: it reads files, calls the library
//! and prints. Exit status 0 means everything asked for held.

use clocktower_prop::bench::{self, Split};
use clocktower_prop::{explain, fixtures, label};
use clocktower_propositions::{
    Language, Limits, Scenario, SemanticContext, evaluate, parse, render_both, validate,
};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "\
cargo prop eval <scenario.yaml> <proposition.json> [--lang zh] [--json]
    Evaluate one proposition against one scenario and explain the result.
cargo prop check <scenario.yaml> <proposition.json> [--lang zh]
    Validate one proposition against the scenario's vocabulary and render it.
cargo prop fixtures [dir]
    Run the evaluation fixtures (default tests/propositions).
cargo prop bench [dir] [--split dev|heldout]
    Score the reference phrasebook mapper on the mapping benchmark
    (default tests/mapping, both splits).

用法同上：eval 针对一个场景对一个命题求值并解释结果（可加 --lang zh、--json）；check 按该场景的词汇表校验命题并给出规范表述；fixtures 运行求值用例（默认 tests/propositions）；bench 在映射基准上为参考短语表映射器评分（默认 tests/mapping，可加 --split dev|heldout）。";

fn flag(args: &mut Vec<String>, name: &str) -> bool {
    match args.iter().position(|arg| arg == name) {
        Some(index) => {
            args.remove(index);
            true
        }
        None => false,
    }
}

fn option(args: &mut Vec<String>, name: &str) -> Option<String> {
    let index = args.iter().position(|arg| arg == name)?;
    if index + 1 >= args.len() {
        return None;
    }
    let value = args.remove(index + 1);
    args.remove(index);
    Some(value)
}

fn scenario(path: &str) -> Result<Scenario, String> {
    let text = std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    let scenario: Scenario =
        serde_saphyr::from_str(&text).map_err(|error| format!("{path}: {error}"))?;
    scenario
        .check()
        .map_err(|found| format!("{path}: {}", found.join("; ")))?;
    Ok(scenario)
}

fn eval(mut args: Vec<String>, only_check: bool) -> Result<bool, String> {
    let language = match option(&mut args, "--lang").as_deref() {
        Some("zh") => Language::Zh,
        Some("en") | None => Language::En,
        Some(other) => return Err(format!("--lang {other}: en or zh")),
    };
    let json = flag(&mut args, "--json");
    let [scenario_path, proposition_path] = args.as_slice() else {
        return Err(String::from(USAGE));
    };
    let scenario = scenario(scenario_path)?;
    let text = std::fs::read_to_string(proposition_path)
        .map_err(|error| format!("{proposition_path}: {error}"))?;
    let limits = Limits::default();
    let refused = |found: Vec<clocktower_propositions::Diagnostic>| {
        if json {
            println!(
                "{}",
                serde_json::to_string_pretty(&found).unwrap_or_default()
            );
        } else {
            println!(
                "{}",
                label(language, "Not a valid proposition:", "不是合法的命题：")
            );
            for diagnostic in &found {
                let code = serde_json::to_value(diagnostic.code)
                    .ok()
                    .and_then(|value| value.as_str().map(String::from))
                    .unwrap_or_default();
                println!(
                    "  - {code} @ {}: {}",
                    diagnostic.path,
                    diagnostic.message.get(language)
                );
            }
        }
        Ok(false)
    };
    let expr = match parse(&text, &limits) {
        Ok(expr) => expr,
        Err(found) => return refused(found),
    };
    if only_check {
        let found = validate(&expr, &scenario.vocabulary(), &limits);
        if !found.is_empty() {
            return refused(found);
        }
        let rendering = render_both(&expr);
        println!("{}", rendering.get(language));
        return Ok(true);
    }
    match evaluate(&scenario, &expr, &limits) {
        Ok(evaluation) => {
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&evaluation).unwrap_or_default()
                );
            } else {
                print!("{}", explain(&evaluation, language));
            }
            Ok(true)
        }
        Err(found) => refused(found),
    }
}

fn root() -> PathBuf {
    // The workspace root, two levels above this crate.
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn run_fixtures(args: &[String]) -> Result<bool, String> {
    let dir = args
        .first()
        .map_or_else(|| root().join("tests/propositions"), PathBuf::from);
    let run = fixtures::run_dir(&dir, &Limits::default());
    for error in &run.errors {
        println!("ERROR {error}");
    }
    for report in run.failed() {
        println!("FAIL  {} / {}", report.fixture, report.case);
        for failure in &report.failures {
            println!("        {failure}");
        }
    }
    let independent = run
        .reports
        .iter()
        .filter(|report| report.independent)
        .count();
    println!(
        "{} files, {} cases ({} independent), {} failed, {} errors",
        run.files,
        run.reports.len(),
        independent,
        run.failed().len(),
        run.errors.len()
    );
    Ok(run.passed())
}

fn run_bench(mut args: Vec<String>) -> Result<bool, String> {
    let splits = match option(&mut args, "--split").as_deref() {
        Some("dev") => vec![Split::Dev],
        Some("heldout") => vec![Split::Heldout],
        None => vec![Split::Dev, Split::Heldout],
        Some(other) => return Err(format!("--split {other}: dev or heldout")),
    };
    let dir = args
        .first()
        .map_or_else(|| root().join("tests/mapping"), PathBuf::from);
    let benchmark = bench::load(&dir).map_err(|errors| errors.join("\n"))?;
    let limits = Limits::default();
    let mapper = bench::phrasebook(&benchmark);
    println!(
        "Mapper: the reference phrasebook, {} sentences from the dev split. It declines every sentence it was not built from.",
        mapper.len()
    );
    for split in splits {
        let expressibility = bench::expressibility(&benchmark, split);
        println!(
            "\n[{split:?}] {} items: {} expressible, {} unresolved reference, {} unsupported",
            expressibility.items,
            expressibility.expressible,
            expressibility.unresolved_reference,
            expressibility.unsupported
        );
        for (lack, count) in &expressibility.lacks {
            println!("    the language lacks: {lack} ({count})");
        }
        let scores = bench::run(&benchmark, &mapper, split, &limits);
        for (language, tally) in bench::tally(&scores) {
            let counts: Vec<String> = tally
                .counts
                .iter()
                .map(|(score, count)| format!("{score:?} {count}"))
                .collect();
            println!(
                "    {language:?}: {} statements: {}",
                tally.statements,
                counts.join(", ")
            );
        }
        for score in scores.iter().filter(|score| !score.detail.is_empty()) {
            println!("    {:?} {}: {}", score.score, score.item, score.detail);
        }
    }
    let unseparated = bench::unseparated(&benchmark, &limits);
    if !unseparated.is_empty() {
        println!(
            "\nAmbiguous items whose readings no probe tells apart: {}",
            unseparated.join(", ")
        );
    }
    Ok(true)
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let command = if args.is_empty() {
        String::new()
    } else {
        args.remove(0)
    };
    let result = match command.as_str() {
        "eval" => eval(args, false),
        "check" => eval(args, true),
        "fixtures" => run_fixtures(&args),
        "bench" => run_bench(args),
        _ => Err(String::from(USAGE)),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}
