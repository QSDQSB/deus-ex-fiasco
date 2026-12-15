# Phase II architecture: semantic mapping and deterministic proposition evaluation

Phase II turns a sentence about a game into a formally defined proposition and evaluates that proposition against a game context, deterministically. It is not an autonomous Storyteller, not a conversational assistant, and not a model that judges truth. It runs beside Phase I (D-proc-phase2-parallel-track) and changes nothing in it.

This file gives the boundaries, the layout and the reasons. The language and its semantics are in `proposition-language.md`, which is normative. `integration-contract.md` says what Phase II needs from Phase I, `examples.md` works representative statements, `testing.md` is the evidence policy, `roadmap.md` the stages, and `status.md` what is implemented, what is only proposed and what is open.

## 1. Six things kept apart

| Concern | Where | Authority |
| --- | --- | --- |
| Reading natural language | `crates/mapper`, behind the `Mapper` trait | None. It proposes; the Storyteller confirms a rendering |
| The typed proposition | `crates/propositions`, `ast` | The specification |
| Validation | `crates/propositions`, `validate` | The specification and the snapshot's vocabulary |
| Deterministic evaluation | `crates/propositions`, `eval` | The specification and the context's answers |
| Reading game facts and history | The `SemanticContext` trait; a mock scenario, and since P2.2 a read-only adapter over a Trouble Brewing game that answers for the present only | Phase I, through that adapter; history, perception and registrations are not readable yet |
| External facts and human adjudication | `fact` and `group` in a context, with provenance | The Storyteller |

The arrows go one way:

```
sentence ──mapper──▶ candidate trees (untrusted JSON)
                         │ validate against the vocabulary, render in EN and ZH
                         ▼
               Storyteller confirms one rendering
                         │
proposition ──evaluate──▶ verdict + issues + trace
                 ▲
     SemanticContext (read-only): vocabulary, moments, player facts,
     registrations per determination, external facts and groups
```

What follows from a verdict is not Phase II's. If a rule's outcome depends on whether a statement was true, the engine asks for an adjudication as Phase I already does; an evaluation can inform the Storyteller who answers it and never answers it for them.

## 2. What Phase II may not do

- **No mutation.** The context trait has no operation that changes anything, and `crates/propositions` does not depend on the engine, the runtime or any ruleset: only on `clocktower-domain`, for the ids and the player record. It cannot commit an event, answer a decision, or run an ability, because it holds nothing it could do that with.
- **No model in the evaluator.** `crates/propositions` is `no_std` under the same deny list and clippy configuration as the core crates. It has no clock, file, network or random source. The mapper is a different crate that the evaluator does not depend on.
- **No mechanical authority in the mapper.** A mapper is given the sentence, the public vocabulary, the names of declared facts and groups, and the determinations its caller chooses to disclose. It is given no fact of the game, so it cannot answer the sentence. What it returns is validated like any other untrusted input.
- **No guessed meaning.** A sentence with more than one material reading is returned as ambiguous with every reading; one the language cannot say is declined; a reference that cannot be bound is named. None of these is resolved by picking.
- **No silent false.** A proposition that cannot be established is `UNKNOWN`, `DECISION_REQUIRED` or `UNDEFINED`, each with what it rests on (D-arch-proposition-outcomes).

Phase I builds, tests and runs without these crates. Nothing in `crates/domain`, `engine`, `runtime`, `rulesets`, `synthetic` or `harness` was changed.

## 3. Audit of Phase I, as it stood on 2026-12-14

What Phase II can reuse, what is one script's, and what will move. The detail and the consequences are in `integration-contract.md`.

**Reusable now** (script-independent, in `crates/domain` and the kernel):

- `PlayerId`, `Player { id, seat, name }` and `Seq`. Phase II uses these directly.
- The log as the only history: append-only entries (events, decisions, inputs, branches, overrides), state as its fold, replay and rebuild from the log alone.
- State version = log length, carried by every input (D53). A snapshot is identified the same way here.
- Branching and overrides as log entries (D40, D53, D38, D54): a position on the log never repeats, which is what makes `entry S` an exact time reference.
- Rule ids and decision ids as stable names; the bilingual convention (D31); the named-decision convention.
- The fixture discipline and its roles, applied here in `testing.md`.

**One script's, today** (in `crates/rulesets/src/tb`):

- `CharacterId`, `Alignment`, `Life` and the registration context (`ability_of`, `character`) are the Trouble Brewing vocabulary's types. Phase II defines its own `CharacterId`, `CharacterType` and `Alignment` and does not import these.
- The character-to-type table and the team function are private to the ruleset.
- `View`, the ground-truth snapshot, is the ruleset's associated type: per player a character, what they think they are when that differs, alignment, life and statuses; plus the phase and what is pending. It is the present only.
- Registrations are private state, kept per ability use and cleared at dusk.

**Likely to move** as other scripts arrive, so not relied on:

- The shape of player state and of `View`. `CLAUDE.md` says the kernel's shape is provisional until the vertical slice has tested it, and the domain crate deliberately holds no player state.
- Anything fixed in Trouble Brewing that the language already treats as varying with time: a player's character and alignment are looked up at a moment, never assumed constant.
- What is not modelled at all yet: apparent death as distinct from death, information delivered as distinct from generated, claims and other social events, Travellers and Fabled.

Trouble Brewing's state is therefore not the model. The context contract was written against the language's needs and a mock, and names no ruleset.

## 4. Why a small typed tree and not CEL

D-arch-proposition-ast records the choice. The comparison, briefly:

| | A domain tree (chosen) | CEL (`cel` 0.16.1, 2026-11-24) |
| --- | --- | --- |
| Unresolved values | Three kinds with provenance, propagated by defined rules | Two truth values and an error; a missing key is an error or absent. The three kinds, their order and the absorbed issues would be built on top |
| Core constraints | `no_std`, no parser, three dependencies already in the workspace | `std`, a parser stack (antlr4rust, nom) and more |
| What a mapper can emit | Only the operators of the language; anything else is refused by name | A general expression language: macros, strings, maps, arithmetic on anything |
| Rendering for confirmation | One fixed English and one fixed Chinese text per tree | Would be written here anyway, over a larger language |
| Sort checking, cost bound | Written here, over 30 operators | Written here anyway for the domain sorts; CEL's own checks are about its types |
| Text syntax | None; JSON only | A concise text syntax, the one real gain |

CEL is more general and that is not what is needed: the hard parts (the meaning of unknown, registration per determination, moments on a branching log, rendering in two languages) are the same work either way, and the generality is surface a mapper must not have. A text syntax can be added over the tree later if people write propositions by hand.

## 5. The language in one paragraph

Seven sorts (truth value, integer, player, set of players, character, character type, alignment) and thirty operators: literals; variables bound by `filter`, `exists`, `forAll`, `min`, `max`, `sum`; lookups of a player's character, type, alignment and life, each on a stated basis (actual, perceived, registered for one determination; actually or apparently alive) and at a stated time; seats and circular distance; counting, arithmetic, comparison; `not`, `and`, `or`; named external facts and groups. There is no operator for a particular question: "is the Demon", "are neighbours" and "exactly two" are compositions. Seventeen further names are reserved and refused as unsupported, so a file or mapper that uses one learns the language lacks it, not that it made a mistake.

## 6. Crates

| Path | Holds | May depend on |
| --- | --- | --- |
| `crates/propositions` | The tree, validation, rendering, the evaluator, the context trait, the mock scenario. `no_std` | domain |
| `crates/mapper` | The `Mapper` trait (fallible: no answer, or a malformed one, is a `MapError`), the request and outcome records, the check that validates a mapper's output, the phrasebook reference mapper. No provider | propositions |
| `crates/game-context` | Contexts over real games: today `TbContext`, one snapshot of a Trouble Brewing game, the present only (`integration-contract.md` §7). `no_std` | domain, propositions, runtime, rulesets |
| `apps/prop` | `cargo prop`: runs the evaluation fixtures, scores a mapper on the benchmark, evaluates one proposition from the terminal against a scenario or a recorded game, and holds the model mapper (`model.rs`, D-arch-model-mapper), which calls the Claude Messages API through `curl` and backs `cargo prop map` | anything |

The context over the real runtime lives outside the language's crate, and the evaluator does not know that it exists. No crate of Phase I depends on any of the four; a test in `crates/game-context` reads their manifests to say so.

## 7. Verification

Three questions, measured apart (`testing.md`): whether the language can say a statement, whether a mapper produces the intended tree, and whether the evaluator gives the right result. The evaluator's fixtures are written from the specification by someone who has not read the implementation; the mapping benchmark has a development split and a held-out split that a mapper's author does not read; a mapper's tree is compared with the accepted tree, identically or on probe scenarios, never by one final verdict.
