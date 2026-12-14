//! Record a Trouble Brewing game for the proposition fixtures: play one
//! seeded random game (`clocktower-randsim`), optionally keep only the first
//! entries of its log, check that the ruleset rebuilds what is kept, and
//! write it as a saved game (config, setup, log), one log entry to a line.
//!
//! `cargo run -p clocktower-prop --example record -- --seed S --players N [--entries K] <out.json>`
//!
//! This holds no expectation: it only writes down what the engine did. What a
//! proposition about the game must evaluate to is worked out by a fixture's
//! author from the file, not here.

use clocktower_randsim::{Rng, play, setup};
use clocktower_rulesets::tb::Tb;
use serde_json::Value;
use std::process::ExitCode;

const USAGE: &str =
    "usage: record --seed S --players N [--entries K] <out.json>   (N from 5 to 15)";

fn run(args: &[String]) -> Result<String, String> {
    let (mut seed, mut players, mut entries, mut out) = (None, None, None, None);
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        let mut number = |name: &str| {
            rest.next()
                .and_then(|value| value.parse::<u64>().ok())
                .ok_or_else(|| format!("{name} needs a number\n{USAGE}"))
        };
        match arg.as_str() {
            "--seed" => seed = Some(number("--seed")?),
            "--players" => players = Some(number("--players")? as usize),
            "--entries" => entries = Some(number("--entries")? as usize),
            path => out = Some(path.to_string()),
        }
    }
    let (Some(seed), Some(players), Some(out)) = (seed, players, out) else {
        return Err(String::from(USAGE));
    };
    if !(5..=15).contains(&players) {
        return Err(String::from(USAGE));
    }

    let playable = clocktower_runtime::playable::<Tb>();
    let game = play(playable.as_ref(), seed, Some(players));
    // The config `play` used: the same seed draws the same players.
    let (mut config, _) = setup(&mut Rng::new(seed), players);
    config.ruleset = playable.id().to_string();
    config.ruleset_version = playable.version().to_string();

    let all = game.log.as_array().cloned().unwrap_or_default();
    let wanted = entries.unwrap_or(all.len()).min(all.len());
    // The longest history of at most `wanted` entries the ruleset rebuilds:
    // one that ends where the game rested.
    let kept = (1..=wanted)
        .rev()
        .find(|&length| {
            let prefix = Value::Array(all.iter().take(length).cloned().collect());
            playable
                .restore(config.clone(), game.setup.clone(), prefix)
                .is_ok()
        })
        .ok_or_else(|| String::from("no history of that length rebuilds"))?;

    let lines: Vec<String> = all.iter().take(kept).map(Value::to_string).collect();
    let config = serde_json::to_string(&config).map_err(|error| error.to_string())?;
    let text = format!(
        "{{\n\"config\": {config},\n\"setup\": {},\n\"log\": [\n{}\n]\n}}\n",
        game.setup,
        lines.join(",\n")
    );
    std::fs::write(&out, text).map_err(|error| format!("{out}: {error}"))?;
    Ok(format!(
        "{out}: seed {seed}, {players} players, {kept} of {} entries",
        all.len()
    ))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(done) => {
            println!("{done}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}
