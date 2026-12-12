# Adding or changing a rule

Rules for the real scripts live here, one module per script. Work in this order. Each step produces something the next one depends on, and skipping ahead is how a guess gets into the engine.

1. **Find the source.** The passage must be in a source pinned in `specs/ruleset-registry/sources.yaml`, whose text is under `specs/sources/`. Read both the English and the Chinese passage (`en-wiki-` and `zh-wiki-` with the same slug), and the character's entries in `specs/ruleset-registry/language-differences.md`. If the two say the same, cite both, as `source` and `sourceZh`. If only the Chinese text speaks, cite its passage in `specs/sources/en-inferred/` (`en-inferred-<slug>`, located by finding id) as `source` and the Chinese passage as `sourceZh`; if the passage has no inferred English, it was judged a conflict or unclear, so stop and ask. If both speak and differ, that is a conflict to record as `UNRESOLVED_RULING` and raise with the user, not something to settle yourself. If the source is not pinned, stop: pinning sources is a decision for the user, not a side effect of implementing a character.

2. **Write the registry entry**, with status `UNIMPLEMENTED`. Split a character into rules small enough that each can be tested on its own: usually one for the normal ability, and one for each exception, timing condition or interaction the source describes. Record what is required, what the Storyteller is permitted to choose, what is forbidden, and what needs a human judgement. If the source does not settle something, the status is `UNRESOLVED_RULING` and the `unresolved` field says what is open. `specs/ruleset-registry/README.md` has the format.

3. **Write the vocabulary** the entry needs in `src/<script>/vocabulary/<character>.rs` (shared types in `common.rs`, all re-exported by the script's `vocabulary.rs`): the event, prompt and answer types, with no logic. Name them after what the source describes, not after how you plan to implement it. Fixtures are written in these names, so this file is a contract; `crates/synthetic/src/vocabulary.rs` shows the shape.

4. **Get fixtures written from the entry, the source and the vocabulary**, before the implementation exists. Use the `fixture-author` agent or ask the user; do not write the independent fixtures for your own implementation. They will report `UNSUPPORTED` until the rule exists. That is the expected state.

5. **Implement against the `Ruleset` trait** (`specs/execution-semantics.md`; `crates/synthetic/src/lib.rs` is a complete small example).
   - Match on events, prompts and answers exhaustively; a `_ =>` arm does not compile here.
   - Keep logic and internal state out of the vocabulary files. A fixture author reads them, and must learn nothing from it about how a rule is implemented.
   - State changes only in `apply`. `step` and `answer` receive the state by shared reference and return events.
   - Every event and decision cites the ids of the rules that justify it.
   - Where the Storyteller has a choice, or a human must judge, suspend with a decision whose prompt states the legal answers. Do not pick, even if only one answer is legal.
   - A branch the rules do not cover returns `Step::Unsupported`. Do not fill it with something plausible, and do not reach for `todo!`.
   - Ordering between abilities is written down and cites a rule. It never falls out of the order things were declared in.

6. **Set the status** to `IMPLEMENTED_UNVERIFIED` and name the implementing file. Run `scripts/check` and `cargo ledger`. The build fails if a rule claiming an implementation has a fixture that does not pass.

7. **Hand promotion to someone else.** `VERIFIED_AGAINST_CASES` needs passing independent fixtures and a recorded review by a human or by the `rule-reviewer` agent. Do not promote a rule you implemented or wrote the fixtures for.

## Change should stay local

Adding a character should touch its own module, the vocabulary, its registry entries and its fixtures. If it forces edits to another character, or to the kernel, stop and tell the user before making them: either a shared primitive is missing or the kernel contract is wrong, and both are design decisions. Extract a primitive only when a second tested character needs the same thing.

## The core is `no_std`

This crate cannot name `std`, so it cannot read a clock, a file or the environment, and it has no `HashMap`. Use `alloc` collections (`Vec`, `BTreeMap`, `String`). If something here seems to need `std`, it does not belong in a ruleset. Do not remove `#![no_std]` or the `#![deny(...)]` list to make code compile.

## What you may not use as a source

Your own recall of the game, community pages that are not pinned or are pinned only as a cross-check, other implementations, and the synthetic ruleset. Another project's behaviour can suggest a question to check against the source. It cannot answer one.
