//! Gates the build on the mapping benchmark being well formed, and on the
//! reference mapper knowing exactly the development sentences. A score on the
//! held-out split is a measurement (`cargo prop bench`) and gates nothing.

use clocktower_prop::bench::{Score, Split, load, phrasebook, run};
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
    let scores = run(&benchmark, &mapper, Split::Dev, &Limits::default());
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
