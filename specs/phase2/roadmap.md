# Phase II roadmap

Stages, what each delivers and how it is accepted. P2.0 and P2.2 are built, and P2.5 is built and not measured; the rest are proposed and not started. Phase II runs on its own track beside Phase I (D-proc-phase2-parallel-track): no stage here blocks a Phase I stage, and a stage that needs something from Phase I names the gap of `integration-contract.md` and waits for Phase I to decide it.

An acceptance criterion is a thing the build or a named reader checks. "Implemented" never means "verified": `status.md` keeps the two apart.

## Where it is going

Four milestones, each something a Storyteller can use, in the order proposed. Each lists its stages; the stages are below.

| Milestone | What the Storyteller gets | Stages | State |
| --- | --- | --- | --- |
| **A. Typed questions about the present** | A proposition written as a tree is evaluated against a real Trouble Brewing game, with a verdict that names what it rests on | P2.0, P2.2 | Built |
| **B. Plain sentences about the present** | A sentence in English or Chinese becomes a proposition the Storyteller confirms, then is evaluated; the mapper's error rate is measured | P2.1, P2.5, P2.5m | Mapper built; review and measurement next |
| **C. Sentences about earlier in the game** | "Yesterday", "at dawn", "last night"; who nominated, voted, was executed or died, and when | P2.3, P2.6 (events) | Needs Phase I |
| **D. Registration and perception** | "Registers as", "thinks they are", "appears dead" | P2.4 | On Phase I's schedule |

Three tracks can move at once, because they touch different things:

```text
Evidence:  P2.1 review ─────────────────────────────┐
Mapping:   P2.5 built ──[owner: key, spend]── P2.5m measured ── P2.5c Jev, optional
Game:      P2.3 history ──[Phase I: G1 G3 G4 G5]── P2.4 ──[Phase I: G6 G7 G8]
Language:  P2.6 grows from what P2.3 and P2.4 make readable and the benchmark shows missing
```

## Decisions that gate stages

These are the owner's. A stage that needs one does not start before it is made, and the answer is recorded as a named decision.

| Gate | Question | Needed by |
| --- | --- | --- |
| **G-model** | Which language model the mapper calls. **Decided** by D-arch-model-mapper: Claude over the Messages API, default `claude-opus-5-5` | P2.5 (built) |
| **G-data** | What may be sent to the model. Today the mapper sends the sentence, the players with their display names and seats, and the script (D-arch-model-mapper). Whether to send `p1…pN` in place of names is the owner's question; pinned source text is never sent (D6, D16, D49) | P2.5m on real games |
| **G-access** | An API key, this environment's network opened to the API's host, and the owner's go-ahead to spend on one held-out run | P2.5m |
| **G-conventions** | Rulings on the conventions `status.md` §4 lists as missing (conditionals, "either … or", "earlier", a character named as subject, quantifier scope) | Benchmark items for those sentences; until then they are left out |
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

**Status.** The means are built, 2026-12-15: the review record and the five statuses (`testing.md`, "Review of the evaluation fixtures"), the `proposition-reviewer` agent, and `cargo prop ledger`, which prints every operator, section and the Trouble Brewing context with its status and stamps a record. The reviews themselves are run in sessions that implemented neither the evaluator nor the adapter: the session that built them reviews nothing of its own.

The owner answered O3 to O15 on 2026-12-15 (D-arch-proposition-open-answers, D-arch-proposition-time-words, D-arch-proposition-facts-in-the-game). Two answers change what is expected of the mapping benchmark ("the end of yesterday" has no reading; a fact or group only about the game) and one the language (a fact's time, version 0.2, in P2.6). The conventions the benchmark's author found missing (`status.md` §4) are still to be put to the owner.

Reviewed 2026-12-15: three reviews read all 545 cases and found no wrong expectation; 36 of 43 subjects are `VERIFIED`, 7 `UNREVIEWED` (`status.md` §1). Left in P2.1: amend §8.1 (the order of a pending determination's options), have a fixture author correct the weak cases and write the missing ones for `in`, `min`, `max`, `sum` and §5.4, and review what changed. `context.tb` stays unreviewed until its refusals can be written as fixtures. O17, whether a dead Imp is still the Imp, goes to Phase I. Done the same day: §8.1 amended, 38 cases added (583 in all), two defects of the harness and evaluator fixed, and a second round of three reviews: 39 of 43 subjects `VERIFIED`, every operator among them. Left: cases for §2.3 and §4 (rows listed in `status.md` §1), one review of the §7 renderings across all files, the renaming of weak case and fact names, and `context.tb`, whose refusals are not fixtures. Third round, 2026-12-16: 41 more cases (624), the renames, and two reviews of the changed files: §2.3 and §7 verified, 35 of 43 `VERIFIED`, 7 `STALE` until one review reads every core file for them, plus the untested limits of §4 (`status.md` §1). Final review the same day, of all core files: 40 of 43 `VERIFIED`. Left: three `min` rows and the exact limits of §4 (a fixture author's), and `context.tb`.

**Delivers.** A reviewer other than the fixture authors and the implementer reads the 545 evaluation fixtures against the specification and the contract (`testing.md`, Roles). Each operator, each rule of `proposition-language.md` §5 and the context of `integration-contract.md` §7 gets a status with its evidence, as rules have in the registry, and `cargo prop` prints it. The open decisions of `status.md` §4 (O3 to O16) and the missing conventions are put to the owner and recorded.

**Accepted when.** Every operator of §2.1 is listed with a status and the fixtures that support it; nothing is called verified without a recorded reviewer; each open decision has the owner's answer or stays listed as open.

## P2.5 A model-backed mapper

**Status.** Built, not measured, 2026-12-15 (#128, D-arch-model-mapper).

**Delivers.** `apps/prop/src/model.rs`: one mapper that calls Claude over the Messages API through `curl`, behind the `Mapper` trait, outside the core and used only when asked for. Its system prompt is the task, `proposition-language.md`, `examples.md`, the vocabularies and the development items, cached, and a test checks that no held-out sentence is in it. The `Mapper` trait is fallible: no answer stops a run and is never scored, and a reply that is not one of the four outcomes is scored as Invalid. `cargo prop bench --mapper model` scores it; `cargo prop map` is the Storyteller-facing flow, which shows each valid reading's rendering and evaluates only the one confirmed.

**Accepted when.** As built: every tree it returns goes through validation, the confirmation step is the only way a reading reaches evaluation, and the build calls no model. Its measurement is P2.5m.

## P2.5m The model mapper, measured

**Needs.** G-access.

**Delivers.** One run of the model mapper on the held-out split, by someone other than its author, with the model, effort and prompt recorded, and the scores reported per language and per measure before any target is set (`architecture.md` §7), incorrect acceptance first.

**Accepted when.** The run and its settings are recorded in `status.md`; the held-out split was not used to tune the mapper and its author never read it.

**After.** Once measured, the held-out split is spent for tuning. A second held-out split, from an author who has seen neither the first nor the mapper, is written before the mapper is changed and measured again.

**Worth adding, not built.** Recorded replies, so a run can be re-scored without calling the model again and a measurement can be checked by anyone; and an option to send players as `p1…pN` and map the answer back, if G-data is answered that way.

## P2.5c A classifier beside the model (optional)

**Needs.** G-jev, and P2.5m.

**Delivers.** A mapper that uses a classifier model for what it is good at: deciding whether a sentence is about the game at all (mapped, unsupported, or an unresolved reference), and picking players, characters and types from the vocabulary. Two arrangements are compared: the classifier as a filter in front of the language model, and the classifier alone filling the slots of fixed templates for the sentence classes of `examples.md`, with the tree assembled by code.

**Accepted when.** Both are scored on the same benchmark as P2.5m and reported beside it, incorrect acceptance first and per language; a classifier's score chooses nothing on its own, and an ambiguous sentence still goes to the Storyteller.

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

**Delivers.** Primitives the benchmark shows are missing, each general, first those milestone C needs: events and their order (nominated, voted, executed, died), then the time at which a supplied fact happened (decided by the owner, D-arch-proposition-facts-in-the-game: language version 0.2), ability facts, distance over a subset, and an external number.

**Accepted when.** Each addition comes with the benchmark items that could not be said before, a specification change that precedes the code, and independent fixtures. Nothing is added to answer one sentence.

## Not planned

Claims, and any fact or group that is not about what really happens in the game (the owner, D-arch-proposition-facts-in-the-game); advice (Phase 3 of the baseline); any use of a verdict to act on the game; a model deciding whether a statement is true; a general theorem prover; supervaluation over pending determinations; a text syntax for propositions; showing Phase II inside the Grimoire, which would make a Phase I app depend on Phase II. Each would need its own decision.
