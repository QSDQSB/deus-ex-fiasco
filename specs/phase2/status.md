# Phase II status: what is implemented, what is verified, what is open

As of 2026-12-15: stages P2.0 and P2.2 are done and P2.5 is built but not measured (`roadmap.md`); P2.1, the review of the fixtures by a third reader, has its means (the review record, the `proposition-reviewer` agent and `cargo prop ledger`) and four rounds of review: 40 of 43 subjects are `VERIFIED` (§1). This file keeps apart four things that are easy to run together: what is specified, what is implemented, what evidence the implementation has, and what is only proposed. It is updated when a stage ends.

## 1. Implemented, with the evidence it has

| What | Implemented in | Evidence | Result on 2026-12-14 |
| --- | --- | --- | --- |
| Reading and validating a proposition (§4) | `crates/propositions`, `validate` | 46 independent cases that expect a refusal, with valid neighbours at the limits, mostly in `tests/propositions/validation-*.yaml`; all fifteen diagnostic codes | All pass |
| Evaluation (§5, §6): the five verdicts, strict and Kleene propagation, sets and quantifiers, moments, registration, external facts and groups | `crates/propositions`, `eval`, `scenario` | 248 independent cases: 104 `TRUE`, 35 `FALSE`, 59 `UNKNOWN`, 38 `UNDEFINED`, 12 `DECISION_REQUIRED`; all thirteen issue codes; `issues`, `absorbed` and `moments` asserted where they matter | All pass |
| Canonical rendering (§7) | `crates/propositions`, `render` | 70 of those cases assert both renderings exactly; the runner checks over all fixtures that no two different trees share a rendering | All pass |
| The runner's invariants: JSON round trip, the same result twice, the scenario unchanged, no verdict for an invalid tree, no issue both reached and absorbed | `apps/prop`, `fixtures` | Checked on every case | All pass |
| Order independence of `and` and `or`, the limits, the 64-diagnostic cap, names that cannot carry a second proposition | `crates/propositions` | 7 regression tests by the implementer (`crates/propositions/tests/regression.rs`); not independent | All pass |
| The mapper boundary: untrusted output, validation before anything is shown, declining | `crates/mapper` | 5 regression tests by the implementer; not independent | All pass |
| The mapping benchmark is well formed and every accepted proposition validates | `apps/prop`, `bench` | `tests/mapping/`: 31 development items (128 statements) and 29 held-out items (114 statements), English and Chinese, over two vocabularies with six probe scenarios each | Passes |
| The reference phrasebook mapper | `crates/mapper` | Scored by `cargo prop bench` | Development: 128 of 128 statements answered as expected, which is what a phrasebook built from them must do. Held-out, after the revision of 2026-12-15 (D-arch-proposition-time-words, D-arch-proposition-facts-in-the-game): 0 incorrect acceptances; 74 abstentions; 24 statements answered as expected; 16 statements of unresolved-reference items declined as unsupported, the wrong reason. On 2026-12-15 the session that wrote this mapper received from the benchmark author a coarse description of held-out items (how many the decisions changed and to what outcome; that three rest on a declared group about a real event, and that one names a dusk together with "yesterday"), with no sentence, id or reading; the phrasebook was not changed after it |
| The one change to Phase I: the Trouble Brewing script table is public (D-arch-tb-script-table) | `crates/rulesets`, `tb::characters()` | The table is the one GEN-TYPE-TB-CHARACTERS already verifies, given out unchanged; the adapter's test compares the vocabulary with it, type by type | Passes; `scripts/check` passes, so no Phase I fixture moved |
| A context over a Trouble Brewing game, the present only (`integration-contract.md` §7): from a recorded log, and from a live session | `crates/game-context`, `TbContext` | 251 independent cases about five recorded games (`tests/propositions/tb/`): 101 `TRUE`, 53 `FALSE`, 63 `UNKNOWN`, 13 `UNDEFINED`, 21 refusals. The present is worked by hand from each log's events, with cases a context that read the setup would fail (a Minion who became the Imp, the Scarlet Woman who became the Demon, the dead) | All pass |
| The context gives no value for what it does not hold | `crates/game-context` | Among those cases: 42 with `HISTORY_UNAVAILABLE` (earlier entries, every `dawn` and `dusk`), 12 with `MOMENT_NOT_REACHED`, 51 with `MISSING_FACT` (perceived character, apparent life), 11 with a missing external fact or group; refusals for a registered basis, a Traveller, another script's character, an unknown player | All pass |
| The context appends nothing; its two constructors agree; it repeats the view; a game it cannot describe is refused; no Phase I manifest names a Phase II crate | `crates/game-context` | 7 tests by the implementer over the five recordings (`crates/game-context/tests/recorded_games.rs`); not independent | All pass |
| `cargo prop eval` and `check` against a saved game | `apps/prop`, `world` | Tried by hand on a recording in both languages; the fixture runner reads every recording through the same path | Works |
| The model mapper (stage P2.5, D-arch-model-mapper): the Claude Messages API over `curl`, a cached prompt of the specification, the conventions and the dev items only; `cargo prop bench --mapper model` and the Storyteller-facing `cargo prop map`, which shows each valid reading's rendering and evaluates only the one confirmed | `apps/prop`, `model` | 3 tests by the implementer on the request body and on reading a reply (`model.rs`), and one that no held-out sentence is in the prompt's examples (`tests/mapping_benchmark.rs`); not independent. Run against the API with an invalid key: the error comes back as a failure and the run stops | Built. **Not measured**: no dev or held-out score has been taken. A dev score would not be evidence, since the dev items are its examples |

The evaluation fixtures (19 files, 294 cases) were written by a subagent from `proposition-language.md` alone, without reading or running the implementation. On their first complete run against the evaluator all 294 passed. That agreement was reached after the specification had been amended three times while the fixtures were being written (the issue fields, the design review's changes, one Chinese term); each time the author was told what had moved and worked the cases again from the text. No expectation was edited by the implementer.

The fixtures about recorded games (6 files, 251 cases) were written by a second subagent from `integration-contract.md` §7, the language's specification, the five recordings and the ruleset's vocabulary files, without reading or running the adapter or the evaluator; it had no shell. On their first run all 251 passed, and no expectation was edited. Three things about them should be read with that result:

- The recordings come from the random simulator, played by this engine. A fixture's author works out the present from the log's events, so these cases check that the context reports what the engine's history says. They do not check that the engine played the game by the rules; that is Phase I's own evidence.
- The author assumed that a dead Imp is still the Imp when another player becomes the Imp, since no event changes the dead player's character. Eight cases rest on it (two players of type Demon, one alive). The view agrees; the rule itself is Phase I's.
- The author could not assert the history id, the script id or a refusal to build a context: the fixture format has no key for them. Those are covered only by the implementer's tests.

Where the author found the contract unclear (which issue an earlier entry gives; an `entry` that is not a non-negative integer; a rendering in one language) the text was made explicit afterwards, in the direction the author had read it. A `dawn` or `dusk` not yet begun is O14 below.

Expressibility on the benchmark: of the 60 items, 42 are expressible (34 with one reading, 8 ambiguous), 8 name a reference a mapper cannot bind, and 10 are outside the language, six of them for a reserved operator (`claimed` twice, `nominated`, `executed`, `ringDistance`, `clockwiseDistance`).

The phrasebook's score says nothing about how well natural language can be mapped: it knows the development sentences by heart and declines every other one. It shows that the boundary and the scoring work without a model, and that a mapper which declines is scored as abstaining, not as wrong.

Since 2026-12-15 the fixtures have a third reader (stage P2.1; `testing.md`, "Review of the evaluation fixtures"; `reviews.md`). Three `proposition-reviewer` agents, each run from a session that implemented and wrote nothing of Phase II, read all 545 cases against the specification and the contract: `review.core-values` (132 cases), `review.core-time-logic` (162) and `review.tb` (251), under `tests/proposition-reviews/`. None found a wrong or unsupported expectation. `cargo prop ledger` then gives 36 of the 43 subjects `VERIFIED` and 7 `UNREVIEWED`:

| Subject | Why it is not verified |
| --- | --- |
| `op.in`, `section.5.7` | No case asserts that another player's unresolved membership is neither an issue of `in` nor absorbed by it (two cases could, and do not assert `absorbed`) |
| `op.min`, `op.max`, `op.sum`, `section.5.4` | Uncovered rows: `ARITHMETIC_OVERFLOW` of a sum, `max` and `min` with an unresolved membership or `of`, `of` not evaluated for an unresolved member |
| `context.tb` | Its refusals (no context over an empty log, a log that does not rebuild) and the derived history id cannot be written as evaluation fixtures; they are covered only by the implementer's tests in `crates/game-context/tests/` |

What the reviews found, none of it a wrong expectation:

- **Unclear in the specification** (4 cases, `prop.mixed-sources`): §8.1 does not say that the mock context gives a pending determination's options in the order the scenario lists them, which §6's "in the order the context gives them" then needs. A one-sentence amendment of §8.1.
- **Unclear, a question for Phase I** (8 cases, `prop.tb.five-new-imp.present` and `prop.tb.five-scarlet-woman.present`): whether a dead Imp is still the Imp once a Minion has become the Imp. The fixtures expect it is, as the view shows; no event's description and no registered rule says so outright (O17 below).
- **Weak** (8 cases): assumption lines that §4 and §6 have since settled, a comment that still calls `dusk N` "the end of yesterday", and the two `in` cases above.

**Follow-up, 2026-12-15.** §8.1 now gives the order of options, and its example group and fact are about the game (commits 10a9212 and after). A fixture author in a separate session corrected the weak cases, renamed the groups and facts that were not about the game, and wrote 38 new cases for the rows the reviews found uncovered (`membership-aggregates-and-kinds.yaml`, #132): 583 cases in all. Two of the new cases failed, and neither expectation was wrong. A plain `y` was read as a boolean by the YAML loader of `apps/prop` (now read with YAML 1.2 booleans, `read_yaml`). An `in` over a `filter` reported what the filter settled for other players as absorbed, against §5.7 (the evaluator now evaluates an `in`'s set for the asked player alone; a regression test pins it). All 583 pass. Every agreement lapsed with the specification change, so the 583 cases are reviewed again; the earlier records stay as history. Left as it is: `facts.yaml` still names a fact `the-toast-was-sincere`, a judgement rather than something that happened. Fact names do not change evaluation, and renaming it is a fixture author's change.

**Second round, 2026-12-15.** Three new reviewers, in sessions that wrote nothing they read, read the 583 cases of the commit 094c879: `review.core-values-2` (170 cases), `review.core-time-logic-2` (162) and `review.tb-2` (251). None found a wrong or unsupported expectation, and the only unclear-spec findings are the 8 cases that rest on O17. `cargo prop ledger` gives 39 of the 43 subjects `VERIFIED`; every operator is among them. The four that are not:

| Subject | Status | What no case covers yet |
| --- | --- | --- |
| `section.2.3` | `STALE` (round 1 only) | An `entry` that is not a non-negative integer (negative, fractional, a string), which is `MALFORMED` |
| `section.4` | `STALE` (round 1 only) | An unknown `cmp`, `fn`, `basis` or form of `at`; an integer outside 64 bits; `TOO_LARGE` over 65 536 bytes; a `var` used in its own binder's `in`; the 64-diagnostic cap; `TOO_DEEP` reported once |
| `section.7` | `STALE` (round 1 only) | No one review found every template rendered in its files: `core-time-logic-2` lacks `or`, `fact`, `group`, `seatOf`, `seatDistance`, the arithmetic and aggregates, a non-empty `players` and the order comparisons; `core-values-2` lacks the registered and apparent bases, Outsider and the `dawn`, `dusk` and `entry` forms. Whether the files together cover §7 is for a reviewer who reads them together to say |
| `context.tb` | `UNREVIEWED` | Its refusals (another ruleset, an empty log, a bad or duplicate player id, a mismatch with the view, a character not on the script, a log that does not rebuild), the derived history id and the script id `tb` cannot be asserted by an evaluation fixture; they rest on the implementer's tests in `crates/game-context/tests/`. The 8 O17 cases are left uncited |

Weak findings of the second round, none of them a wrong expectation: 15 case names in `prop.external-groups` and `prop.mixed-sources` still speak of hats, a bar, cloaks and a bell after their groups and facts were renamed; the assumption lines of `validation-when-reading/reserved-implies` and of one `five-first-night` case repeat what the specification already settles; and the fact `p4-claimed-mayor` is named as a claim, which D-arch-proposition-facts-in-the-game rules out. They, `the-toast-was-sincere`, and the cases for the first three rows of the table are a fixture author's next round. `review.tb-2` lists the eight TB vocabulary sources and `character-types.yaml` among its documents, so a change to any of them makes it stale.

**Third round, 2026-12-16.** A fixture author in a separate session, who neither read nor ran the implementation, wrote 41 cases for the rows of the second round's table (#136; 28 files, 624 cases, all pass). It added `renderings.yaml`, which renders every template of §7 in both languages, and renamed the 15 weak case names and the facts `the-toast-was-sincere` (now `p3-was-executed-on-day-1`) and `p4-claimed-mayor` (now `p4-was-nominated-on-day-1`); no expectation changed. Two reviewers then read the nine changed files: `review.core-3` (130 cases) and `review.tb-3` (90). No wrong, unsupported or unclear-spec finding; two weak findings (an assumption line of `tb/five-evil-wins-not-held.yaml` that restates §5.2, §5.3 and contract §7). §2.3 and §7 are now `VERIFIED`; the ledger gives 35 of 43 `VERIFIED`, 7 `STALE` and `context.tb` `UNREVIEWED`. The seven stale subjects (`op.forAll`, `op.min`, `op.not`, §2.2, §4, §5.4, §5.7) were agreed in earlier rounds on cases spread over files that changed and files that did not; the third round read only the changed files, which do not reach all their rows. A review that reads every core file for those seven subjects would settle them. Rows of §4 the third round found observable and untested: a `players` id counted as one node for `TOO_LARGE`, `UNBOUND_VARIABLE` before `INVALID_NAME`, the exact limits (24 and 25 deep, 400 and 401 nodes, 65 536 bytes, JSON depth 128 and 129), `dusk 0`, and the saturating cost. Not observable in the fixture format: the 64-diagnostic cap, `TOO_DEEP` reported once, and paths; §4 does not say which 64 diagnostics are kept, which no case yet depends on.

**Final review, 2026-12-16.** One reviewer read all 22 core files (373 cases) for the seven stale subjects (`review.core-4`, #139). No finding of any kind. `op.forAll`, `op.not`, §2.2, §5.4 and §5.7 agree, and with them `op.and`, `op.or`, `op.alive`, `op.seatDistance`, §5.2 and §5.6. The ledger gives 40 of 43 `VERIFIED`. What is left:

| Subject | Status | What no case covers |
| --- | --- | --- |
| `op.min` | `STALE` | A `min` decided by a pending membership alone (`DECISION_REQUIRED`), `of` left unevaluated for a non-member, an `UNKNOWN` `of` for a member; `max` and `sum` have these cases, `min` does not. `review.core-values-2` had judged `min` covered; this reviewer, reading every file, did not |
| `section.4` | `STALE` | A `players` id counted as one node; `UNBOUND_VARIABLE` before `INVALID_NAME`; the exact limits (24 and 25 deep, 400 and 401 nodes, exactly 65 536 bytes accepted, JSON depth 128 and 129, a cost near its limit); `dusk 0`; the saturating cost. Not observable in the fixture format, and not counted against it: the 64-diagnostic cap, `TOO_DEEP` reported once, paths |
| `context.tb` | `UNREVIEWED` | Its refusals, the derived history id and the script id, which an evaluation fixture cannot assert |

These are put right together, because any change to `proposition-language.md` lapses every agreement and any change to a fixture file lapses the agreements that cite it (`reviews.md`): the specification amendments first, then a fixture author's corrections and the missing cases, then a review of what changed. A passing fixture is still evidence, not proof, and `VERIFIED` here means agent-reviewed.

## 2. Specified and not built

| What | Where it is specified | Stage |
| --- | --- | --- |
| A context that reads a game's history, and one that reads perception, delivery and registrations | `integration-contract.md` §2, §3 | P2.3, P2.4 |
| An external fact store beside a real game (G9) | `integration-contract.md` §3 | Not placed |
| Pinning `now` to an entry when a proposition is kept | `proposition-language.md` §2.3 | P2.3 |
| The seventeen reserved operators | `proposition-language.md` §10 | P2.6 |

## 3. Compatibility risks

Each is a way Phase II's assumptions could stop fitting Phase I as it grows.

1. **No history id.** A snapshot is named by a history id and a state version, and the kernel has no history id (G1). Until it has one, two games with equal state versions are told apart only by what an adapter invents.
2. **The past is not readable.** The runtime exposes the present view and the whole log, not the state at an entry (G5), and not which entries are on the active branch (G4). Every time reference but `now` depends on these.
3. **Four character types.** The language has Townsfolk, Outsider, Minion and Demon. Phase I already registers six types in its general rules; a game with a Traveller or a Fabled cannot be given as a vocabulary until the sort grows and its effect on `typeOf` and on alignment is specified.
4. **One registered value per player per determination.** An ability that registers one player differently within one use (per pair, per comparison) does not fit the key. Phase I's present rulings keep one value per use; the pinned English example for one character registers per pair, so this may not hold for every script.
5. **A registration that is not a value of a sort.** "Not a Minion" is an answer Phase I has, and is not a character type. Version 0.1 cannot say it (the adapter answers that it does not hold the type).
6. **Fixed seats and a fixed set of players.** Seats and the set of players do not vary with time in version 0.1. Anything that adds, removes or moves a player needs them looked up at a moment.
7. **Perceived character lags.** Phase I's view holds what a player thinks only where it differs, and a change that has been generated and not yet told is private. An adapter built on the view alone would be wrong between a change and its telling (G6); it must answer that it does not hold the fact until delivery is modelled.
8. **Registrations do not outlive the night.** They are cleared at dusk and have no id. A proposition about an earlier night's registration has nothing to read until G8.
9. **The view is one ruleset's type.** Each script will need its own adapter, or Phase I a common read-only view. The contract deliberately does not ask for the latter.
10. **Two definitions of the same ids.** `CharacterId` and `Alignment` exist in the Trouble Brewing vocabulary and, separately, here. The adapter maps names; if the two drift (a renamed character id) the mapping must fail loudly, not guess.

## 4. Open semantic decisions

For the owner. Each is implemented one way now, recorded here because another way is defensible. None was settled by convenience without being written down. The owner answered O3 to O15 on 2026-12-15 (D-arch-proposition-open-answers, D-arch-proposition-time-words, D-arch-proposition-facts-in-the-game); O16 is Phase I's (gap G1), and whether a group's membership is timed is still open.

| # | Question | Now | The other reading |
| --- | --- | --- | --- |
| O1 | "The Demon is alive", when the speaker means the one Demon (C7) | **Decided by the owner, 2026-12-14:** `exists` over players of that type: false with none, true if any of several fits | (Was: offer it as ambiguous, or make uniqueness part of the meaning) |
| O2 | Counting when some memberships are unknown | Strict: a count is `UNKNOWN` if any membership is unknown. **The owner, 2026-12-14:** over a real game this does not arise for mechanical facts, since the engine always holds every player's alignment and character; so the rule stays. It bites only for a Storyteller-supplied group that is not complete, a registration that is pending, and facts Phase I does not model yet | A threshold-aware comparison that is settled as soon as the known members suffice, if those cases prove to matter |
| O3 | A proposition true under every option of a pending determination | **Decided by the owner, 2026-12-15 (D-arch-proposition-open-answers):** `DECISION_REQUIRED` | Evaluate under each option and report agreement (supervaluation). Sound today, loses answers |
| O4 | The order of the unresolved kinds in `and` and `or` | **Decided by the owner, 2026-12-15 (D-arch-proposition-open-answers):** `UNKNOWN` before `DECISION_REQUIRED` before `UNDEFINED` | Report `UNDEFINED` first, as strict operators do |
| O5 | A registered lookup for a player the determination never concerned | **Decided by the owner, 2026-12-15 (D-arch-proposition-open-answers):** `UNDEFINED`, `NOT_APPLICABLE` | `UNKNOWN`, on the view that the engine could have asked |
| O6 | `entry S` in the middle of a resolution | **Decided by the owner, 2026-12-15 (D-arch-proposition-open-answers):** allowed; the context may answer that it does not hold it | Refuse any entry that is not a resting point |
| O7 | Whether a determination that does not exist yet is invalid or unresolved | **Decided by the owner, 2026-12-15 (D-arch-proposition-open-answers):** invalid against this snapshot's vocabulary (`UNKNOWN_DETERMINATION`) | An evaluation issue, as a moment not yet reached is |
| O8 | Time on external facts and groups | **Decided by the owner, 2026-12-15 (D-arch-proposition-facts-in-the-game):** a fact or group says only what really happens in the game, never a claim; a fact will record when it happened and be `UNKNOWN` before that (version 0.2, not built; 0.1 has no time). Whether a group's membership is timed is still open | Each fact records when it was supplied and is unknown before that |
| O9 | What "now" means for a statement a player made earlier | **Decided by the owner, 2026-12-15 (D-arch-proposition-open-answers):** the snapshot evaluated against, pinned on confirmation (specified, not built) | Require an explicit moment in every kept proposition from the start |
| O11 | "The end of yesterday" | **Decided by the owner, 2026-12-15 (D-arch-proposition-time-words):** "the end of yesterday" has no reading and is declined as unsupported; "yesterday" is day N − 1 and night N, ambiguous between `dawn N − 1` and `dusk N` | A time reference for the end of a day, distinct from the dusk that follows it |
| O12 | Whether C15 ("all … are not …" is ambiguous) applies to Chinese | **Decided by the owner, 2026-12-14:** English only. Chinese “都不” and “不都” are each mapped to their one reading; the benchmark holds them as separate items | (Was: ambiguous in both languages) |
| O10 | Which basis a rule intends for a particular character's statement | Not Phase II's: a rule question, settled from the pinned sources when that character is registered (D-arch-mapping-conventions) | |

### Raised by the context over a real game (stage P2.2)

Each is answered one way in `integration-contract.md` §7, by the stricter reading, and is the owner's to change.

| # | Question | Now | The other reading |
| --- | --- | --- | --- |
| O13 | A game that was created and never advanced: its log is empty, and the language names a moment only as "after entry S" | **Decided by the owner, 2026-12-15 (D-arch-proposition-open-answers):** no context is built; the reason is given | Give the state before the first entry a name of its own, so that the setup can be asked about |
| O14 | `dawn` N or `dusk` N for a day or night that has plainly not begun, asked of a context that holds no history | **Decided by the owner, 2026-12-15 (D-arch-proposition-open-answers):** `UNKNOWN`, `HISTORY_UNAVAILABLE`, until stage P2.3 | `UNDEFINED`, `MOMENT_NOT_REACHED`, read from the view's phase. Stage P2.3 settles it either way |
| O15 | The view's note of what a player thinks they are (the Drunk's Townsfolk) as the perceived character | **Decided by the owner, 2026-12-15 (D-arch-proposition-open-answers):** not read until Phase I tells information told from information prepared and not yet told | Read it for scripts and moments where nothing is pending delivery, once that can be told apart |
| O16 | The history id | Derived by the adapter from the config and the setup, marked `derived.`; two games with the same players and setup share it | An id the engine gives a game at creation (G1), which is Phase I's to decide |
| O17 | Whether a dead Imp is still the Imp after a Minion, or the Scarlet Woman, has become the Imp | The context repeats the view, which keeps the dead player's character the Imp; the fixtures expect that. Phase I's verified TB-FORTUNETELLER-LEARNS answers "yes" for "the dead old Imp", which agrees | A Phase I rule question, to be settled from the pinned sources there, not here; raised by `review.tb` |

### Conventions the benchmark's author found missing

Sentences left out of the benchmark because no convention settles how they are read. Each needs a convention (the owner's to make) before an item can expect one answer.

- A character's own name, or "the Demon", as a subject or inside another phrase ("The Fiend is dead", "the distance between Mei and the Demon"): C7 covers only "The Demon is …".
- Quantifier scope beyond C15 ("every Minion sits next to a Townsfolk": the same one?).
- Conditionals: whether "if … then …" is material implication.
- "Either … or", and Chinese “不是…就是…”: inclusive or exclusive.
- "Last night", "at dusk yesterday", "earlier": the author read the first two by extending C13, and left "earlier" out.
- "Yesterday" said on day 1, and "registers as" with no determination named: declined, but as `unsupported` or as `unresolvedReference` is not said.
- Where an undeclared fact (an unresolved reference) ends and a judgement that is no statement about the game (unsupported) begins.
- Chinese “并不是” without “都” ("所有…并不是…"): the owner's ruling on C15 covers “都不” and “不都”, and this wording is in no item.
- A bare "one" ("one of the Townsfolk is evil"); "N seats away" against "distance N" (Chinese “隔着三个座位” is distance 4).

What the item format could not express: a different expected outcome per statement or per language; display names per language (Chinese statements use the Latin names); determinations in a vocabulary, so every "registers as" item is an unresolved reference and no probe has a misregistering player; and the item's own `now`, since a probe has one present.

## 5. Deferred capabilities

- Events and their order (who nominated, voted, was executed, died, and when): reserved operators; they need the history contract (G3 to G5).
- Claims and other social statements: reserved, and not planned: the owner decided that Phase II answers only what really happens in the game, never claims (D-arch-proposition-facts-in-the-game).
- Ability facts (poisoned, drunk, whether an ability works, who has one): reserved; Phase I keeps these apart and so must the language, one operator each.
- Living neighbours and directed distance: reserved (`ringDistance`, `clockwiseDistance`).
- Set algebra, implication and division: reserved; the first two are expressible today by composition.
- An external number.
- A text syntax for writing propositions by hand.
- A measured model: the model mapper is built (§1) and no score of it has been taken.

## 6. What the design review changed

A subagent reviewed the specification before the evaluator was finished (D51). Two findings changed semantics and were applied before any fixture was run: a registered value no longer falls back to the actual value and has no time of its own; and the rendering was changed so that different trees do not read alike (`and` and `or` need two operands, `or` says it is inclusive, names have a restricted form). The others changed wording, limits and the testing policy. The review's findings on Phase I's surface are the gaps of `integration-contract.md`.
