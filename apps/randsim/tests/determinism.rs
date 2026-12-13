//! The random simulator is deterministic and always finishes. Engine stops are
//! findings the simulator reports, not failures of this test.

use clocktower_randsim::{Ending, play};
use clocktower_runtime::Playable;

fn tb() -> Box<dyn Playable> {
    clocktower_rulesets::all()
        .into_iter()
        .find(|playable| playable.id() == "tb")
        .expect("Trouble Brewing is built in")
}

#[test]
fn the_same_seed_gives_the_same_log() {
    let tb = tb();
    let first = play(tb.as_ref(), 7, None);
    let second = play(tb.as_ref(), 7, None);
    assert_eq!(first.setup, second.setup);
    assert_eq!(first.log, second.log);
    assert_ne!(first.log, play(tb.as_ref(), 8, None).log);
}

#[test]
fn fifty_seeds_finish_with_a_sound_history() {
    let tb = tb();
    for seed in 0..50 {
        let game = play(tb.as_ref(), seed, None);
        assert!(
            matches!(
                game.ending,
                Ending::Won { .. } | Ending::EngineStop { .. } | Ending::Cap
            ),
            "seed {seed}: {:?}",
            game.ending
        );
        // A refused setup is a generator bug, not an engine stop.
        assert!(
            !matches!(&game.ending, Ending::EngineStop { prompt: Some(p), .. } if p == "setup"),
            "seed {seed}: {:?}",
            game.ending
        );
        assert!(game.audit.is_empty(), "seed {seed}: {:?}", game.audit);
    }
}
