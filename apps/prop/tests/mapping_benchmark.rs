//! Gates the build on the mapping benchmark being well formed, and on the
//! reference mapper knowing exactly the development sentences. A score on the
//! held-out split is a measurement (`cargo prop bench`) and gates nothing.

use clocktower_prop::bench::{Score, Split, dev_examples, load, phrasebook, run};
use clocktower_propositions::Limits;
use std::path::Path;

fn benchmark() -> clocktower_prop::bench::Benchmark {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/mapping");
    match load(&dir) {
        Ok(benchmark) => benchmark,
        Err(errors) => panic!("{}", errors.join("\n")),
    }
}

#[test]
fn the_benchmark_is_well_formed() {
    let benchmark = benchmark();
    assert!(!benchmark.tables.is_empty());
    for split in [Split::Dev, Split::Heldout] {
        assert!(
            benchmark.items.iter().any(|item| item.split == split),
            "no item in {split:?}"
        );
    }
}

#[test]
fn the_phrasebook_answers_every_development_sentence_as_expected() {
    let benchmark = benchmark();
    let mapper = phrasebook(&benchmark);
    let scores = match run(&benchmark, &mapper, Split::Dev, &Limits::default()) {
        Ok(scores) => scores,
        Err(error) => panic!("{error}"),
    };
    let wrong: Vec<String> = scores
        .iter()
        .filter(|score| score.score != Score::CorrectIdentical)
        .map(|score| {
            format!(
                "{} ({:?}): {:?} {}",
                score.item, score.lang, score.score, score.detail
            )
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_model_mappers_examples_hold_no_held_out_sentence() {
    let benchmark = benchmark();
    let examples = dev_examples(&benchmark);
    for item in benchmark
        .items
        .iter()
        .filter(|item| item.split == Split::Heldout)
    {
        for statement in &item.statements {
            let quoted = serde_json::to_string(&statement.text).unwrap_or_default();
            assert!(
                !examples.contains(&quoted),
                "held-out sentence of {} in the examples",
                item.id
            );
        }
    }
}
