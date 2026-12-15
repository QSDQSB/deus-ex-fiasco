# Phase II roadmap

Stages with what each delivers and how it is accepted. Stage P2.0 is this milestone; the others are proposed and not started. Phase II runs on its own track beside Phase I (D-proc-phase2-parallel-track): no stage here blocks a Phase I stage, and a stage that needs something from Phase I says which requirement of `integration-contract.md` it is and waits for Phase I to decide it.

An acceptance criterion is a thing the build or a named reader checks. "Implemented" never means "verified": `status.md` keeps the two apart.

## P2.0 The vertical slice (this milestone)

**Delivers.** The language, its validation, rendering and evaluation semantics, specified before they were implemented; `crates/propositions` with a mock context; the mapper boundary with a reference phrasebook mapper; `cargo prop`; independently written evaluation fixtures and a bilingual mapping benchmark with a development and a held-out split.

**Accepted when.**

- `scripts/check` passes with the new crates in the workspace, and Phase I's own tests are unchanged.
- A proposition can be read from JSON, validated, rendered in English and Chinese, and evaluated against a scenario, with a result that names what an unresolved verdict rests on.
- The evaluation fixtures were written from `proposition-language.md` by an author who did not read the implementation, and every one of them passes or is recorded as an open disagreement in `status.md`.
- At least one fixture is compositional (a count over a filter with a conjunction) and at least one has a verdict that is neither true nor false.
- The benchmark is well formed, every accepted proposition validates, and the reference mapper's scores are reported for both splits.
- No external model is needed for any of the above.

## P2.1 Review and a per-operator ledger

**Delivers.** A reviewer other than the fixture author and the implementer reads the fixtures against the specification (`testing.md`, Roles). Each operator and each rule of §5 gets a status with its evidence, as rules have in the registry, and `cargo prop` prints it. The open semantic decisions of `status.md` are put to the owner and recorded.

**Accepted when.** Every operator of §2.1 is listed with a status and the fixtures that support it; no operator is called verified without a recorded reviewer; each open decision has an owner's answer or stays listed as open.

## P2.2 A context over Trouble Brewing, the present only

**Status.** Built, 2026-12-14; `status.md` §1 has the evidence. The contract is `integration-contract.md` §7.

**Needed.** G2 (public script metadata). The owner's choice, 2026-12-14 (D-arch-proposition-adapter-plan): the Trouble Brewing ruleset exposes its characters with their types through one small read-only function; the generic runtime boundary is not widened. That was the one Phase I change of this stage: `tb::characters()`, recorded as D-arch-tb-script-table.

**Delivers.** An adapter crate, `crates/game-context`, implementing `SemanticContext` from a game's config, setup and view, with two thin constructors: one that replays a recorded log into a private copy, and one that reads a live runtime session. It answers the vocabulary, `now`, and actual character, alignment and life. Every other question answers that the context does not hold it. `cargo prop eval` accepts a recorded game in place of a scenario.

**Accepted when.** The adapter appends nothing (a test replays the log before and after and compares); fixtures written from recorded Trouble Brewing games agree with the view; a proposition about a past moment, a perceived character or an apparent death evaluates to `UNKNOWN` or `UNDEFINED` with the right issue and never to a value; a proposition about a registration is refused, because this context names no determination (as first written this line expected `UNKNOWN` for it; with no determination in the vocabulary the proposition does not pass validation, which is the stricter outcome); Phase I's crates do not depend on the adapter.

## P2.3 History

**Needs.** G1, G3, G4, G5.

**Delivers.** `dawn`, `dusk` and `entry` resolved on the active branch of a real log; facts at an earlier entry; snapshots of a branch that was left. A kept proposition has `now` pinned to the entry it was confirmed at.

**Accepted when.** Fixtures over logs with a branch and an override show that an entry off the branch is `MOMENT_NOT_ON_BRANCH`, that a day number reached twice on different branches resolves to the entry of the branch asked, and that a result names the entries it read.

## P2.4 Registration, perception and delivery

**Needs.** G6, G7, G8, on Phase I's schedule.

**Delivers.** Determinations listed with labels; registered lookups answered from the engine's record as settled, pending, not asked or not applicable; perceived character as told; apparent life where a script models it.

**Accepted when.** For a recorded game with a misregistering player, a proposition on basis `registered` is `DECISION_REQUIRED` exactly while the engine's own decision is pending and takes the answered value after; no registered lookup ever returns an actual value that was not registered.

## P2.5 A model-backed mapper, measured

**Status.** Built, not measured, 2026-12-15 (D-arch-model-mapper): `apps/prop/src/model.rs`, `cargo prop bench --mapper model` and `cargo prop map`. No held-out score has been taken; it needs an API key and the owner's go-ahead to spend, and is run by someone other than the mapper's author.

**Delivers.** One mapper that calls a language model, behind the same `Mapper` trait, outside the core and optional. Its prompt holds the operator table, the conventions of `examples.md` and development items only.

**Accepted when.** Its scores on the held-out split are reported per language and per measure before any target is set (baseline `architecture.md` §9); incorrect acceptance is reported first; every tree it returns went through validation, and the Storyteller-facing flow shows the rendering and takes a confirmation before anything is evaluated. The held-out split has not been used to tune it.

## P2.6 Growing the language

**Delivers.** Primitives the benchmark shows are missing, each general: the reserved operators as the facts behind them become available (events and their order, claims as recorded, ability facts, distance over a subset, an external number), and a time on external facts.

**Accepted when.** Each addition comes with the benchmark items that could not be said before, a specification change that precedes the code, and independent fixtures. Nothing is added to answer one sentence.

## Not planned

Advice (Phase 3 of the baseline), any use of a verdict to act on the game, a general theorem prover, supervaluation over pending determinations, and a text syntax for propositions. Each would need its own decision.
