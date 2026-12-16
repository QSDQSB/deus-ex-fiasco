//! `cargo prop <command>`. A thin driver: it reads files, calls the library
//! and prints. Exit status 0 means everything asked for held.

use clocktower_mapper::{Checked, MapError, MapRequest, Mapper, check};
use clocktower_prop::bench::{self, Split};
use clocktower_prop::model::{self, ModelMapper};
use clocktower_prop::world::World;
use clocktower_prop::{explain, fixtures, label, ledger};
use clocktower_propositions::{
    Language, Limits, PublicVocabulary, evaluate, parse, render_both, validate,
};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "\
cargo prop eval <scenario.yaml | game.json> <proposition.json> [--lang zh] [--json]
    Evaluate one proposition and explain the result: against a scenario, or
    against a recorded Trouble Brewing game (a saved game with config, setup
    and log), of which only the present is read.
cargo prop check <scenario.yaml | game.json> <proposition.json> [--lang zh]
    Validate one proposition against that vocabulary and render it.
cargo prop fixtures [dir]
    Run the evaluation fixtures (default tests/propositions).
cargo prop bench [dir] [--split dev|heldout]
    Score the reference phrasebook mapper on the mapping benchmark
    (default tests/mapping, both splits).
cargo prop bench [dir] --mapper model [--model ID] [--effort LEVEL] [--split dev|heldout]
    Score the model mapper (needs ANTHROPIC_API_KEY; each sentence is a paid
    request). Default split dev, whose items are its own examples, so that
    score is not evidence. The held-out split prints counts only.
cargo prop ledger [--stamp <record.yaml>]
    The status of each operator, section and context from the review records
    under tests/proposition-reviews; --stamp records the digest of each file
    a review names.
cargo prop map <scenario.yaml | game.json> \"<sentence>\" [--lang zh] [--model ID] [--effort LEVEL]
    Map a sentence with the model, show every valid reading's rendering, and
    evaluate the one you confirm by its number.

用法同上：eval 对一个命题求值并解释结果，对象是一个场景，或一局已记录的暗流涌动对局（含 config、setup 和 log 的存档，只读取其当前状态）（可加 --lang zh、--json）；check 按该场景或对局的词汇表校验命题并给出规范表述；fixtures 运行求值用例（默认 tests/propositions）；bench 在映射基准上为参考短语表映射器评分（默认 tests/mapping，dev 与 heldout 两部分都评；可加 --split dev|heldout 只评其一）；bench --mapper model 为模型映射器评分（可加 --model、--effort；需要 ANTHROPIC_API_KEY，每个句子是一次付费请求；默认只评 dev，其条目就是它的示例，因此该分数不算证据；heldout 只输出计数）；map 用模型映射一个句子，列出每个合法解读的规范表述，并对你按编号确认的那个求值（可加 --lang zh、--model、--effort）；ledger 根据 tests/proposition-reviews 下的审阅记录，列出每个运算符、章节和上下文的状态，加 --stamp <record.yaml> 则为该审阅记录所列的每个文件记下摘要。";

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

fn eval(mut args: Vec<String>, only_check: bool) -> Result<bool, String> {
    let language = match option(&mut args, "--lang").as_deref() {
        Some("zh") => Language::Zh,
        Some("en") | None => Language::En,
        Some(other) => return Err(format!("--lang {other}: en or zh")),
    };
    let json = flag(&mut args, "--json");
    let [world_path, proposition_path] = args.as_slice() else {
        return Err(String::from(USAGE));
    };
    let world = World::read(Path::new(world_path))?;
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
        let found = validate(&expr, &world.context().vocabulary(), &limits);
        if !found.is_empty() {
            return refused(found);
        }
        let rendering = render_both(&expr);
        println!("{}", rendering.get(language));
        return Ok(true);
    }
    match evaluate(world.context(), &expr, &limits) {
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

/// The model mapper, its prompt built from the specification, the
/// conventions and the development items of `benchmark` only.
fn model_mapper(
    args: &mut Vec<String>,
    benchmark: &bench::Benchmark,
) -> Result<ModelMapper, String> {
    let read = |path: &str| {
        std::fs::read_to_string(root().join(path)).map_err(|error| format!("{path}: {error}"))
    };
    Ok(ModelMapper {
        prompt: model::system_prompt(
            &read("specs/phase2/proposition-language.md")?,
            &read("specs/phase2/examples.md")?,
            &bench::dev_examples(benchmark),
        ),
        model: option(args, "--model").unwrap_or_else(|| String::from(model::DEFAULT_MODEL)),
        effort: option(args, "--effort").unwrap_or_else(|| String::from(model::DEFAULT_EFFORT)),
    })
}

fn run_bench(mut args: Vec<String>) -> Result<bool, String> {
    let use_model = match option(&mut args, "--mapper").as_deref() {
        Some("model") => true,
        Some("phrasebook") | None => false,
        Some(other) => return Err(format!("--mapper {other}: phrasebook or model")),
    };
    let splits = match option(&mut args, "--split").as_deref() {
        Some("dev") => vec![Split::Dev],
        Some("heldout") => vec![Split::Heldout],
        // A model is paid per sentence, and its author must not see held-out answers.
        None if use_model => vec![Split::Dev],
        None => vec![Split::Dev, Split::Heldout],
        Some(other) => return Err(format!("--split {other}: dev or heldout")),
    };
    let dir = args
        .first()
        .map_or_else(|| root().join("tests/mapping"), PathBuf::from);
    let benchmark = bench::load(&dir).map_err(|errors| errors.join("\n"))?;
    let limits = Limits::default();
    let phrasebook = bench::phrasebook(&benchmark);
    let model;
    let mapper: &dyn Mapper = if use_model {
        model = model_mapper(&mut args, &benchmark)?;
        println!(
            "Mapper: {} at effort {}, prompt of {} characters (the specification, the conventions and the dev items).",
            model.model,
            model.effort,
            model.prompt.chars().count()
        );
        &model
    } else {
        println!(
            "Mapper: the reference phrasebook, {} sentences from the dev split. It declines every sentence it was not built from.",
            phrasebook.len()
        );
        &phrasebook
    };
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
        let scores = bench::run(&benchmark, mapper, split, &limits)?;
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
        // A model's author must not read what it got wrong on held-out items.
        if use_model && split == Split::Heldout {
            continue;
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

fn map(mut args: Vec<String>) -> Result<bool, String> {
    let language = match option(&mut args, "--lang").as_deref() {
        Some("zh") => Language::Zh,
        Some("en") | None => Language::En,
        Some(other) => return Err(format!("--lang {other}: en or zh")),
    };
    let benchmark =
        bench::load(&root().join("tests/mapping")).map_err(|errors| errors.join("\n"))?;
    let mapper = model_mapper(&mut args, &benchmark)?;
    let [world_path, text] = args.as_slice() else {
        return Err(String::from(USAGE));
    };
    let world = World::read(Path::new(world_path))?;
    let vocabulary = world.context().vocabulary();
    // The players and the script only: a world file declares no names, facts or groups.
    let request = MapRequest {
        language,
        text: text.clone(),
        vocabulary: PublicVocabulary {
            players: vocabulary.players,
            script: vocabulary.script,
        },
        names: std::collections::BTreeMap::new(),
        facts: Vec::new(),
        groups: Vec::new(),
        determinations: Vec::new(),
        now: None,
    };
    let limits = Limits::default();
    let outcome = match mapper.map(&request) {
        Ok(outcome) => outcome,
        Err(MapError::Failed { reason }) => return Err(reason),
        Err(MapError::Malformed { reason, output }) => {
            println!(
                "{} ({reason})\n{output}",
                label(
                    language,
                    "The model's answer is not a valid outcome; nothing is evaluated.",
                    "模型的回答不是合法的结果；不进行求值。"
                )
            );
            return Ok(false);
        }
    };
    let candidates = match check(outcome, &request, &limits) {
        Checked::Mapped { candidate } => vec![candidate],
        Checked::Ambiguous { candidates } => {
            println!(
                "{}",
                label(
                    language,
                    "The sentence has several readings:",
                    "该句子有多种解读："
                )
            );
            candidates
        }
        Checked::Unsupported { reason, lacks } => {
            println!(
                "{} {reason} {}",
                label(
                    language,
                    "Declined: the language cannot say this.",
                    "已拒绝：命题语言无法表达这句话。"
                ),
                lacks.join(", ")
            );
            return Ok(true);
        }
        Checked::UnresolvedReference { references } => {
            println!(
                "{} {}",
                label(
                    language,
                    "Declined: these cannot be bound:",
                    "已拒绝：以下指称无法确定："
                ),
                references.join(", ")
            );
            return Ok(true);
        }
        Checked::Invalid { diagnostics } => {
            println!(
                "{}",
                label(
                    language,
                    "The model returned an invalid proposition; nothing is evaluated.",
                    "模型返回了不合法的命题；不进行求值。"
                )
            );
            for diagnostic in &diagnostics {
                println!(
                    "  - {:?} @ {}: {}",
                    diagnostic.code,
                    diagnostic.path,
                    diagnostic.message.get(language)
                );
            }
            return Ok(false);
        }
    };
    for (number, candidate) in candidates.iter().enumerate() {
        println!("  {}. {}", number + 1, candidate.rendering.get(language));
    }
    println!(
        "{}",
        label(
            language,
            "Type the number of the reading you confirm, or press Enter to evaluate nothing:",
            "输入你确认的解读的编号，或直接按回车不求值："
        )
    );
    let mut line = String::new();
    std::io::stdin()
        .read_line(&mut line)
        .map_err(|error| error.to_string())?;
    let Some(candidate) = line
        .trim()
        .parse::<usize>()
        .ok()
        .and_then(|number| number.checked_sub(1))
        .and_then(|index| candidates.get(index))
    else {
        println!(
            "{}",
            label(
                language,
                "Nothing confirmed; nothing evaluated.",
                "未确认任何解读；不进行求值。"
            )
        );
        return Ok(true);
    };
    match evaluate(world.context(), &candidate.proposition, &limits) {
        Ok(evaluation) => {
            print!("{}", explain(&evaluation, language));
            Ok(true)
        }
        Err(found) => Err(format!("{found:?}")),
    }
}

/// The status of each operator, section and context from the review records
/// (`testing.md`, "Review of the evaluation fixtures"), or `--stamp` a record.
fn run_ledger(mut args: Vec<String>) -> Result<bool, String> {
    let root = root();
    if let Some(record) = option(&mut args, "--stamp") {
        let path = PathBuf::from(&record);
        let text = std::fs::read_to_string(&path).map_err(|error| format!("{record}: {error}"))?;
        let stamped = ledger::stamp(&text, &root).map_err(|error| format!("{record}: {error}"))?;
        std::fs::write(&path, stamped).map_err(|error| format!("{record}: {error}"))?;
        println!("stamped {record}");
        return Ok(true);
    }
    let run = fixtures::run_dir(&root.join("tests/propositions"), &Limits::default());
    let reviews = match ledger::load_reviews(&root.join("tests/proposition-reviews")) {
        Ok(reviews) => reviews,
        Err(errors) => return Err(errors.join("\n")),
    };
    let errors = ledger::check(&reviews, &run, &root);
    for error in run.errors.iter().chain(&errors) {
        println!("ERROR {error}");
    }
    let lines = ledger::ledger(&reviews, &run, &root);
    let width = lines
        .iter()
        .map(|line| line.subject.len())
        .max()
        .unwrap_or(0);
    for line in &lines {
        println!(
            "{:width$}  {:10}  {:>3} cases  {}",
            line.subject,
            line.status.code(),
            line.cases,
            line.reviews.join(", ")
        );
    }
    let count = |status: ledger::Status| lines.iter().filter(|line| line.status == status).count();
    println!(
        "{} subjects: {} verified, {} unreviewed, {} untested, {} stale, {} disputed; {} reviews, {} failed cases",
        lines.len(),
        count(ledger::Status::Verified),
        count(ledger::Status::Unreviewed),
        count(ledger::Status::Untested),
        count(ledger::Status::Stale),
        count(ledger::Status::Disputed),
        reviews.len(),
        run.failed().len()
    );
    Ok(errors.is_empty() && run.passed())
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
        "map" => map(args),
        "ledger" => run_ledger(args),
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
