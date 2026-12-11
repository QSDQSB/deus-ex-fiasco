# Adding or changing a rule

Rules for the real scripts live here, one directory per script. Work in this order. Each step produces something the next one depends on, and skipping ahead is how a guess gets into the engine.

1. **Find the source.** The passage must be in a source pinned in `specs/ruleset-registry/sources.yaml`. If the source is not pinned, stop: pinning sources is a decision for the user, not a side effect of implementing a character.

2. **Write the registry entry**, with status `UNIMPLEMENTED`. Split a character into rules small enough that each can be tested on its own: usually one for the normal ability, and one for each exception, timing condition or interaction the source describes. Record what is required, what the Storyteller is permitted to choose, what is forbidden, and what needs a human judgement. If the source does not settle something, the status is `UNRESOLVED_RULING` and the `unresolved` field says what is open. `specs/ruleset-registry/README.md` has the format.

3. **Get fixtures written from the entry and the source**, before the implementation exists. Use the `fixture-author` agent or ask the user; do not write the independent fixtures for your own implementation. They will report `UNSUPPORTED` until the rule exists. That is the expected state.

4. **Implement against the `Ruleset` contract** (`specs/execution-semantics.md`).
   - State changes only by returning events. Never mutate; state and history are frozen and will throw.
   - Every event and decision cites the ids of the rules that justify it.
   - Where the Storyteller has a choice, or a human must judge, suspend with a decision that states the legal answers. Do not pick.
   - A branch the rules do not cover returns `unsupported`. Do not fill it with something plausible.
   - Ordering between abilities is written down and cites a rule. It never falls out of the order things were registered in.

5. **Set the status** to `IMPLEMENTED_UNVERIFIED` and name the implementing file. Run `pnpm check` and `pnpm ledger`. The build fails if a rule claiming an implementation has a fixture that does not pass.

6. **Leave promotion to review.** `VERIFIED_AGAINST_CASES` needs passing independent fixtures and a human who has checked them against the source. Propose it; do not do it to your own work in the same change.

## Change should stay local

Adding a character should touch its own files, its registry entries and its fixtures. If it forces edits to another character, or to the kernel, stop and tell the user before making them: either a shared primitive is missing or the kernel contract is wrong, and both are design decisions. Extract a primitive only when a second tested character needs the same thing.

## What you may not use as a source

Your own recall of the game, community wikis that are not pinned, other implementations, and the synthetic ruleset in `packages/harness/synthetic`. Another project's behaviour can suggest a question to check against the source. It cannot answer one.
