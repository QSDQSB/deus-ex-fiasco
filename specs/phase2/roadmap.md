# Phase II roadmap

Stages, what each delivers and how it is accepted. P2.0 and P2.2 are built; the rest are proposed and not started. Phase II runs on its own track beside Phase I (D-proc-phase2-parallel-track): no stage here blocks a Phase I stage, and a stage that needs something from Phase I names the gap of `integration-contract.md` and waits for Phase I to decide it.

An acceptance criterion is a thing the build or a named reader checks. "Implemented" never means "verified": `status.md` keeps the two apart.

## Where it is going

Four milestones, each something a Storyteller can use, in the order proposed. Each lists its stages; the stages are below.

| Milestone | What the Storyteller gets | Stages | State |
| --- | --- | --- | --- |
| **A. Typed questions about the present** | A proposition written as a tree is evaluated against a real Trouble Brewing game, with a verdict that names what it rests on | P2.0, P2.2 | Built |
| **B. Plain sentences about the present** | A sentence in English or Chinese becomes a proposition the Storyteller confirms, then is evaluated; the mapper's error rate is measured | P2.1, P2.5a, P2.5b | Next |
| **C. Sentences about earlier in the game** | "Yesterday", "at dawn", "last night"; who nominated, voted, was executed or died, and when | P2.3, P2.6 (events) | Needs Phase I |
| **D. Registration and perception** | "Registers as", "thinks they are", "appears dead" | P2.4 | On Phase I's schedule |

Three tracks can move at once, because they touch different things:

```text
Evidence:  P2.1 review ─────────────────────────────┐
Mapping:   P2.5a boundary ──[owner: model]── P2.5b measured ── P2.5c Jev, optional
Game:      P2.3 history ──[Phase I: G1 G3 G4 G5]── P2.4 ──[Phase I: G6 G7 G8]
Language:  P2.6 grows from what P2.3 and P2.4 make readable and the benchmark shows missing
```

## Decisions that gate stages

These are the owner's. A stage that needs one does not start before it is made, and the answer is recorded as a named decision.

| Gate | Question | Needed by |
| --- | --- | --- |
| **G-model** | Which language model the mapper calls, and the budget | P2.5b |
| **G-data** | What may be sent to it: the sentence, the script's characters, and either real player names or `p1…pN` in their place. Pinned source text is never sent (D6, D16, D49) | P2.5b |
| **G-access** | Opening this environment's network to the model's host, and its key through the credential form | P2.5b |
| **G-conventions** | Rulings on the conventions `status.md` §4 lists as missing (conditionals, "either … or", "earlier", a character named as subject, quantifier scope) | P2.5b measurement; items without one are left out |
| **G-history** | Phase I's decisions on G1 (history id), G3 (phase marks), G4 (active branch) and G5 (view at an entry) | P2.3 |
| **G-jev** | Whether to try a classifier model (TypeSafe's Jev) beside the language model, given that it is hosted, closed and behind a waitlist | P2.5c |

## P2.0 The vertical slice

**Status.** Built and merged, 2026-12-14 (#122).

**Delivers.** The language, its validation, rendering and evaluation semantics, specified before they were implemented; `crates/propositions` with a mock context; the mapper boundary with a reference phrasebook mapper; `cargo prop`; independently written evaluation fixtures and a bilingual mapping benchmark with a development and a held-out split.

**Accepted when.** `scripts/check` passes with Phase I's own tests unchanged; a proposition is read, validated, rendered in both languages and evaluated, naming what an unresolved verdict rests on; the fixtures were written by an author who did not read the implementation, and pass; at least one fixture is compositional and one is neither true nor false; the benchmark is well formed and the reference mapper's scores are reported for both splits; no external model is needed.

## P2.2 A context over Trouble Brewing, the present only

**Status.** Built and merged, 2026-12-14 (#123); `status.md` §1 has the evidence. The contract is `integration-contract.md` §7.

**Needed.** G2, closed for Trouble Brewing by `tb::characters()` (D-arch-tb-script-table), the one Phase I change of the stage.

**Delivers.** `crates/game-context`: `SemanticContext` from a game's config, setup and view, built from a recorded log or a live session. It answers the vocabulary, `now`, and actual character, alignment and life, and says it does not hold anything else. `cargo prop eval` accepts a recorded game.

**Accepted when.** The adapter appends nothing; fixtures written from recorded games agree with the view; a past moment, a perceived character or an apparent death is `UNKNOWN` or `UNDEFINED` with the right issue and never a value; a registration is refused, because this context names no determination (stricter than the `UNKNOWN` first written here); Phase I's crates do not depend on the adapter.

## P2.1 Review and a per-operator ledger

**Starts.** Now; it needs nothing from anyone but a reviewer.

**Delivers.** A reviewer other than the fixture authors and the implementer reads the 545 evaluation fixtures against the specification and the contract (`testing.md`, Roles). Each operator, each rule of `proposition-language.md` §5 and the context of `integration-contract.md` §7 gets a status with its evidence, as rules have in the registry, and `cargo prop` prints it. The open decisions of `status.md` §4 (O3 to O16) and the missing conventions are put to the owner and recorded.

**Accepted when.** Every operator of §2.1 is listed with a status and the fixtures that support it; nothing is called verified without a recorded reviewer; each open decision has the owner's answer or stays listed as open.

## P2.5a The mapper boundary, ready for a model

**Starts.** Now, in parallel with P2.1; it calls no model and needs no gate.

**Delivers.**

- **A confirmation step.** `cargo prop map` takes a sentence and a game, runs a mapper, validates what it returns, shows each reading rendered in both languages, and evaluates only the reading the Storyteller confirms. An ambiguous outcome shows every reading and evaluates none until one is chosen. This is the Storyteller-facing flow P2.5b's acceptance requires; it lives in `apps/prop`, so no Phase I app depends on it.
- **Pseudonymisation.** A request can be sent with players as `p1…pN` and seats only, and the answer mapped back, so that G-data can be answered either way.
- **Recorded replies.** A mapper's replies can be recorded to a file and replayed, so the build and CI never call a model, and a measurement can be re-scored without calling it again.
- **The prompt as a file.** The prompt is assembled from the operator table, `examples.md` and development items only, by a function a test checks: no held-out text and no pinned source text can enter it.

**Accepted when.** The phrasebook mapper runs through the whole flow; a test shows the prompt holds no held-out statement and no line of `specs/sources/`; a replayed run scores the same as the run recorded; `scripts/check` needs no network.

## P2.5b A model-backed mapper, measured

**Needs.** G-model, G-data, G-access; G-conventions for the items it would add.

**Delivers.** One mapper that calls the chosen language model behind the `Mapper` trait, in its own crate outside the core, used only when asked for. Its prompt is P2.5a's. Its replies on both splits are recorded and committed, so the measurement can be checked without calling the model.

**Accepted when.** Scores on the held-out split are reported per language and per measure before any target is set (`architecture.md` §7), with incorrect acceptance first; every tree it returns went through validation; the confirmation step is the only way its readings reach evaluation; the held-out split was not used to tune it, and its author never read it.

**After.** Once measured, the held-out split is spent for tuning. A second held-out split, from an author who has seen neither the first nor the mapper, is written before the mapper is changed and measured again.

## P2.5c A classifier beside the model (optional)

**Needs.** G-jev, and P2.5b measured.

**Delivers.** A mapper that uses a classifier model for what it is good at: deciding whether a sentence is about the game at all (mapped, unsupported, or an unresolved reference), and picking players, characters and types from the vocabulary. Two arrangements are compared: the classifier as a filter in front of the language model, and the classifier alone filling the slots of fixed templates for the sentence classes of `examples.md`, with the tree assembled by code.

**Accepted when.** Both are scored on the same benchmark as P2.5b and reported beside it, incorrect acceptance first and per language; a classifier's score chooses nothing on its own, and an ambiguous sentence still goes to the Storyteller.

## P2.3 History

**Needs.** G-history: G1, G3, G4, G5 from Phase I, each its own decision there.

**Delivers.** `dawn`, `dusk` and `entry` resolved on the active branch of a real log; facts at an earlier entry; snapshots of a branch that was left; a kept proposition with `now` pinned to the entry it was confirmed at. Settles O14 (a day not yet begun).

**Accepted when.** Fixtures over logs with a branch and an override show that an entry off the branch is `MOMENT_NOT_ON_BRANCH`, that a day number reached on two branches resolves on the branch asked, and that a result names the entries it read.

## P2.4 Registration, perception and delivery

**Needs.** G6, G7, G8, on Phase I's schedule.

**Delivers.** Determinations listed with labels; registered lookups answered from the engine's record as settled, pending, not asked or not applicable; perceived character as told; apparent life where a script models it. Settles O15.

**Accepted when.** For a recorded game with a misregistering player, a proposition on basis `registered` is `DECISION_REQUIRED` exactly while the engine's decision is pending and takes the answered value after; no registered lookup returns an actual value that was not registered.

## P2.6 Growing the language

**Needs.** The facts behind each addition to be readable (P2.3 for events, P2.4 for ability facts).

**Delivers.** Primitives the benchmark shows are missing, each general, first those milestone C needs: events and their order (nominated, voted, executed, died), then claims as recorded, ability facts, distance over a subset, an external number, and a time on external facts.

**Accepted when.** Each addition comes with the benchmark items that could not be said before, a specification change that precedes the code, and independent fixtures. Nothing is added to answer one sentence.

## Not planned

Advice (Phase 3 of the baseline); any use of a verdict to act on the game; a model deciding whether a statement is true; a general theorem prover; supervaluation over pending determinations; a text syntax for propositions; showing Phase II inside the Grimoire, which would make a Phase I app depend on Phase II. Each would need its own decision.
