//! The words of the general rules (`specs/ruleset-registry/rules/general/`),
//! which apply to Bad Moon Rising as to Trouble Brewing
//! (D-arch-general-rules-per-script). They mean the same in every script, so
//! they are Trouble Brewing's words, re-exported under the same names
//! (D-arch-bmr-ruleset). Read them in `crates/rulesets/src/tb/vocabulary/`:
//! `common.rs` (players, characters, alignment, life, the phase, the block, a
//! ruling), `character_types.rs`, `phases.rs`, `nominations.rs`, `voting.rs`,
//! `executions.rs`, `death.rs`, `abilities.rs`, and `game_end.rs`. The overrides
//! are this script's own (`overrides.rs`). A Trouble Brewing character named in their comments is
//! an example from that script, not a word of this one.

pub use crate::tb::vocabulary::{
    AbilityAnswer, AbilityEvent, AbilityPrompt, Alignment, Block, CharacterId, CharacterType,
    DeathEvent, DeathTriggerTiming, ExecutionEvent, GameEndAnswer, GameEndEvent, GameEndPrompt,
    Life, NominationAnswer, NominationEvent, NominationPrompt, PhaseAnswer, PhaseEvent,
    PhasePrompt, PhaseView, PlayerId, Ruling, VoteAnswer, VoteEvent, VotePrompt,
};
