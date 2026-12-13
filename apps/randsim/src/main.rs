//! `cargo randsim --seed S --games G [--players N] [--verbose]`: play G random
//! games of Trouble Brewing from seeds S, S+1, ..., one line each, then a
//! summary. `--seed S --games 1 --verbose` prints that game's log.

use clocktower_randsim::{Ending, GameResult, play, readable_log};
use clocktower_rulesets::tb::vocabulary::{Alignment, PhaseView};
use std::collections::BTreeMap;
use std::process::ExitCode;

const USAGE: &str = "usage: cargo randsim --seed S --games G [--players N] [--verbose]";

fn phase(phase: PhaseView) -> String {
    match phase {
        PhaseView::Setup => String::from("setup"),
        PhaseView::Night { number } => format!("night {number}"),
        PhaseView::Day { number } => format!("day {number}"),
    }
}

fn number(phase: PhaseView) -> u32 {
    match phase {
        PhaseView::Setup => 0,
        PhaseView::Night { number } | PhaseView::Day { number } => number,
    }
}

/// A stop or refusal kind: digits blurred so that the same diagnostic about
/// different players or nights counts once.
fn kind(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if !c.is_ascii_digit() {
            out.push(c);
        } else if !out.ends_with('#') {
            out.push('#');
        }
    }
    out
}

fn ending(ending: &Ending) -> String {
    match ending {
        Ending::Won { team } => format!("{team:?} wins"),
        Ending::EngineStop {
            prompt,
            code,
            rule,
            message,
        } => format!(
            "STOP {code} [{}] at {}: {message}",
            rule.as_deref().unwrap_or("-"),
            prompt.as_deref().unwrap_or("start"),
        ),
        Ending::Stuck { prompt, message } => format!("SIMULATOR STUCK at {prompt}: {message}"),
        Ending::Cap => String::from("STEP CAP"),
    }
}

fn line(game: &GameResult) -> String {
    let mut line = format!(
        "seed {:<6} players {:<2}  {}, {}",
        game.seed,
        game.players,
        ending(&game.ending),
        phase(game.phase)
    );
    if !game.refusals.is_empty() {
        line.push_str(&format!("  ({} refused)", game.refusals.len()));
    }
    if !game.audit.is_empty() {
        line.push_str(&format!("  AUDIT: {}", game.audit.join("; ")));
    }
    line
}

fn main() -> ExitCode {
    let mut seed = 1u64;
    let mut games = 1u64;
    let mut players = None;
    let mut verbose = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().and_then(|v| v.parse::<u64>().ok());
        let ok = match arg.as_str() {
            "--seed" => value().map(|v| seed = v).is_some(),
            "--games" => value().map(|v| games = v).is_some(),
            "--players" => value()
                .filter(|n| (5..=15).contains(n))
                .map(|n| players = Some(n as usize))
                .is_some(),
            "--verbose" => {
                verbose = true;
                true
            }
            _ => false,
        };
        if !ok {
            eprintln!("{USAGE}\n(--players is 5..=15)");
            return ExitCode::FAILURE;
        }
    }
    let Some(tb) = clocktower_rulesets::all()
        .into_iter()
        .find(|playable| playable.id() == "tb")
    else {
        eprintln!("! the Trouble Brewing ruleset is not built in");
        return ExitCode::FAILURE;
    };

    let mut wins: BTreeMap<String, (u32, u32)> = BTreeMap::new(); // team: (games, days)
    let mut stops: BTreeMap<String, (u32, u64)> = BTreeMap::new(); // kind: (count, example seed)
    let mut refusals: BTreeMap<String, (u32, u64)> = BTreeMap::new();
    let mut audits = 0;
    for seed in seed..seed.saturating_add(games) {
        let game = play(tb.as_ref(), seed, players);
        println!("{}", line(&game));
        if verbose {
            println!("setup: {}", game.setup);
            print!("{}", readable_log(&game.log));
        }
        match &game.ending {
            Ending::Won { team } => {
                let entry = wins.entry(format!("{team:?}")).or_default();
                entry.0 += 1;
                entry.1 += number(game.phase);
            }
            // A stop counts once whatever was answered before it.
            Ending::EngineStop {
                code,
                rule,
                message,
                ..
            } => {
                let key = format!(
                    "STOP {code} [{}]: {message}",
                    rule.as_deref().unwrap_or("-")
                );
                stops.entry(kind(&key)).or_insert((0, seed)).0 += 1;
            }
            other => stops.entry(kind(&ending(other))).or_insert((0, seed)).0 += 1,
        }
        for refusal in &game.refusals {
            let key = kind(&format!("{}: {}", refusal.prompt, refusal.message));
            refusals.entry(key).or_insert((0, seed)).0 += 1;
        }
        audits += usize::from(!game.audit.is_empty());
    }

    println!("\n== {games} games from seed {seed}");
    for team in [Alignment::Good, Alignment::Evil] {
        let (count, days) = wins.get(&format!("{team:?}")).copied().unwrap_or_default();
        let average = if count == 0 {
            0.0
        } else {
            f64::from(days) / f64::from(count)
        };
        println!("{team:?} wins: {count} (average day {average:.1})");
    }
    println!("games failing the audit: {audits}");
    println!("\n== stops (count, example seed)");
    for (kind, (count, example)) in &stops {
        println!("{count:>5}  seed {example:<6} {kind}");
    }
    println!("\n== refusals (count, example seed)");
    for (kind, (count, example)) in &refusals {
        println!("{count:>5}  seed {example:<6} {kind}");
    }
    ExitCode::SUCCESS
}
