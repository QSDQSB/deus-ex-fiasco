# Phase II evidence: fixtures and the mapping benchmark

This applies the project's evidence policy (`specs/testing-standard.md`, `tests/CLAUDE.md`) to propositions. Three questions are kept apart, because an answer to one says little about the others:

| Question | Evidence | Where |
| --- | --- | --- |
| **Expressibility**: can the language say what the statement means? | The benchmark's accepted propositions validate, or the item says what the language lacks | `tests/mapping/` |
| **Mapping**: does a mapper produce the intended proposition? | The benchmark, scored per mapper | `tests/mapping/` |
| **Evaluation**: does the evaluator give the right result for a proposition and a context? | Evaluation fixtures | `tests/propositions/` |

Neither directory is under `tests/fixtures/`, which holds rule fixtures only.

## Roles

The same separation as for rules, for the same reason: one reader who writes both a behaviour and its test from the same misreading produces a passing test of the wrong behaviour.

- The source of an evaluation fixture is `proposition-language.md`. Its author works each case by hand from that file and does not read `crates/propositions`, `crates/mapper` or `apps/prop`, and does not run them. Whoever implements the evaluator does not write its independent fixtures.
- A fixture made by running the evaluator and copying what it printed is a regression case: `independent: false`.
- A third reader reviews the fixtures against the specification, as the `rule-reviewer` does for a rule, before an operator is called verified. The review is recorded ("Review of the evaluation fixtures" below) and `cargo prop ledger` reads the status of each operator and section from the records; without a record, independent fixtures gate the build as unreviewed evidence.
- When a fixture and the evaluator disagree, the specification decides which is wrong. An expectation is never edited to make a test pass. If the specification itself is unclear on the point, that is a finding against the specification, recorded and settled there first.

## Evaluation fixtures

One YAML file per scenario under `tests/propositions/`, each with one or more cases. Unknown keys are refused.

```yaml
id: prop.living-evil-count          # unique, lower case
title: Counting the living evil players
provenance:
  independent: true
  basis: Worked by hand from proposition-language.md §5.4 and §5.7.
assumptions: []
scenario:                            # a mock context, proposition-language.md §8.1
  game: mock-1
  # ...
cases:
  - name: exactly-two
    proposition: { op: compare, cmp: eq, left: { ... }, right: { op: int, value: 2 } }
    expect:
      verdict: "TRUE"                # TRUE, FALSE, UNKNOWN, DECISION_REQUIRED or UNDEFINED
      issues: []                     # optional: the result's issues
      absorbed: []                   # optional: the result's absorbed issues
      moments: []                    # optional: each resolved time reference, as { at: { dawn: 1 }, entry: 4 }
      rendering:                     # optional: the canonical rendering, exactly; both languages
        en: "..."
        zh: "..."
  - name: names-a-player-who-is-not-there
    proposition: { ... }
    expect:
      invalid: [UNKNOWN_PLAYER]      # the diagnostic codes, as a set; nothing is evaluated
```

A case expects either a verdict or `invalid`, never both. `issues` and `absorbed`, when given, must account for every issue of the result: each expected item is an object matched as a subset (the keys it lists must be equal; `code`, `kind`, `player`, `name`, `determination`, `aspect`, `options` and `at` are available), each against a different actual issue, in any order, and none may be left over. `moments`, when given, is compared as a set with the result's. A case whose answer depends on which moment was read should give facts that differ between the moments, so that an evaluator that ignored `at` would fail it. Quote `"TRUE"` and `"FALSE"` so YAML does not read them as booleans.

A case may instead give its proposition as text that is not valid JSON for the language, to check that it is refused: `raw: '{"op": "frobnicate"}'` in place of `proposition`.

### Fixtures about a recorded game

A fixture may be about a game the engine ran, in place of a mock scenario: `game: recordings/<name>.json` in place of `scenario:`, the path taken from the fixture's own directory. These are under `tests/propositions/tb/`.

A recorded game is a saved game as the Grimoire writes it: a JSON object with `config`, `setup` and `log`. Those under `tests/propositions/tb/recordings/` were written by `cargo run -p clocktower-prop --example record -- --seed S --players N [--entries K] <out.json>`, which plays one seeded random game and writes down what the engine did, cut to its first entries where asked. The recorder holds no expectation.

The runner replays the log into a private copy of the game and evaluates against the context of `integration-contract.md` §7. The author of such a fixture reads the recording (the setup, and the events of the log in the ruleset's own vocabulary, `crates/rulesets/src/tb/vocabulary/`), that section and the language's specification, works out by hand what the game's present is, and writes the expectation. The author does not read the adapter or the evaluator and does not run them. A case that asks for something the context does not hold expects the result that section gives, never a value.

### What the runner checks without being asked

On every case:

- the proposition survives being serialised to JSON and read back, and renders the same after;
- evaluating twice gives the same result, byte for byte;
- the scenario is unchanged by evaluation;
- an invalid proposition has no verdict;
- a `TRUE` or `FALSE` verdict has no issues;
- no issue is in both `issues` and `absorbed`.

And over all the fixtures together: two propositions with different trees never have the same rendering in either language (`proposition-language.md` §7).

## The mapping benchmark

One YAML file per item under `tests/mapping/dev/` or `tests/mapping/heldout/`. An item is one meaning, with the ways it may be said.

```yaml
id: map.demon-at-seat-three
split: dev                           # dev or heldout; must agree with the directory
provenance:
  independent: true
  basis: Read under the conventions of examples.md.
vocabulary: seven                    # a file of tests/mapping/vocabularies/: the players and the script
now: { day: 2 }                      # optional: the public phase, for words such as "yesterday"
statements:
  - { lang: en, text: "Player 3 is the Demon." }
  - { lang: zh, text: "3号玩家是恶魔。" }
expected:
  outcome: mapped                    # mapped, ambiguous, unsupported or unresolvedReference
  accepted:                          # mapped: the one meaning; ambiguous: every reading that must be offered
    - proposition: { ... }
      reading: The actual character type, now.
  lacks: []                          # unsupported: what the language would need, if it is a gap of the language
notes: ""
```

`outcome` is what a faithful mapper must return for every statement of the item:

| `outcome` | The mapper must |
| --- | --- |
| `mapped` | Return one proposition equivalent to the accepted one |
| `ambiguous` | Return the materially different readings, not one of them |
| `unsupported` | Decline: the statement is outside the language, or is not a statement about the game state at all |
| `unresolvedReference` | Decline and name the reference it could not bind to a player, character, group, fact or determination. The item lists the phrases under `expected.references` |

### Development and held-out items

`dev` items may be read by anyone building a mapper, and used as examples in its prompt or its phrasebook. `heldout` items may not: a mapper's author does not read them, and they are never given to a mapper as examples. They are written by someone other than the mapper's author. A held-out item that has been used to tune a mapper is moved to `dev` and replaced.

### How a mapper's answer is scored

Each statement is scored on its own.

A returned proposition is first validated; one that fails validation is an invalid answer, never a match. A valid one is compared with the accepted proposition:

1. **Identical**: the same tree.
2. **Equivalent on probes**: not identical, but the same verdict and the same issue codes in every probe scenario of `tests/mapping/probes/` that fits the item's vocabulary. Probes are scenarios chosen to tell readings apart (a dead Demon, a misregistering player, an empty type, a missing fact). Agreement on probes is evidence of equivalence, not proof, so it is reported apart from identity.
3. **Different**: any probe on which they differ. The report names the probe.

A single final verdict is never the measure: two different propositions can agree in one game state.

An `ambiguous` answer is scored as a set: it is correct when every accepted reading is matched (identically or on probes) by a returned one and no returned reading is different from all of them. A returned set that misses an accepted reading, or adds one that matches none, is not correct; returning several readings for a `mapped` item is a clarification, never a correct answer, so a mapper cannot avoid incorrect acceptance by always asking.

Reported per split and per language, each as a count over the statements:

| Measure | Counts |
| --- | --- |
| Expressible | Items whose expected outcome is `mapped` or `ambiguous` (the language can say them); `unsupported` items with `lacks` name the gaps |
| Correct | The expected outcome, with identical or probe-equivalent propositions (reported separately) |
| Incorrect acceptance | A proposition returned as the meaning when it is different from the accepted one, or when the item is `ambiguous`, `unsupported` or `unresolvedReference`. The failure that matters most |
| Abstention | Declined (`unsupported`) where `mapped` or `ambiguous` was expected. Safe, and a cost |
| Clarification | `ambiguous` returned: the Storyteller is asked to choose. Expected for `ambiguous` items, a cost elsewhere |
| Invalid | An answer that fails validation, or that is not one of the four outcomes at all (not JSON, another shape, refused or cut off by the model); the reason is kept in the detail. A mapper that gets no answer (the service unreachable, no credentials) is not scored: the run stops and says how many statements it scored |

A vocabulary file (`tests/mapping/vocabularies/<name>.yaml`) holds what a mapper may be given and nothing else: `players`, `script`, the display `names` of the script's characters in both languages, and the `facts` and `groups` the Storyteller has declared, each with a `name` and a bilingual `description`. Probe scenarios for it are the files of `tests/mapping/probes/<name>/`, each a scenario of `proposition-language.md` §8.1 over the same players and script.

No target is set before a baseline is measured (`architecture.md` §9 of the baseline specification).

## Review of the evaluation fixtures

A reviewer reads fixtures against the documents they were worked from and says, for each subject the fixtures exercise, whether they demand what the specification demands. The reviewer is neither the implementer of the evaluator or the adapter nor the author of the fixtures reviewed, reads no implementation (`crates/propositions/src`, `crates/game-context/src`, `crates/mapper`, `apps/prop`) and runs nothing: whether the code is right is the fixtures' job, whether the fixtures are right is the reviewer's. The reviewer is a human or the `proposition-reviewer` agent (`.claude/agents/proposition-reviewer.md`), and the record says which.

### The subjects

| Subject | What it covers | Cases that bear on it |
| --- | --- | --- |
| `op.<name>`, one for each operator of §2.1 of `proposition-language.md` | That operator's fields, sort and meaning, and its rows in §5 | Read from the fixtures: every valid case whose tree uses the operator |
| `section.2.2`, `section.2.3`, `section.4`, `section.5.1` to `section.5.7`, `section.6`, `section.7` | Basis; time; validation; each part of evaluation; the result; the rendering | The cases a review cites for it |
| `context.tb` | `integration-contract.md` §7: what the Trouble Brewing context answers and refuses | The cases a review cites for it |

### The record

One file per review under `tests/proposition-reviews/`:

```yaml
id: review.<short-name>
reviewer:
  kind: agent              # agent or human
  name: proposition-reviewer   # the agent, or the person
date: 2026-12-15
documents:                 # what the fixtures were read against
  - { path: specs/phase2/proposition-language.md, fnv: null }
files:                     # every fixture file read in full
  - { path: tests/propositions/seats.yaml, fnv: null }
findings:                  # only cases with something to say; may be empty
  - case: <fixture id>/<case name>
    kind: wrong            # wrong, unsupported, unclear-spec or weak
    note: <the expectation and the passage that disagree>
subjects:
  - subject: op.seatDistance
    verdict: agrees        # agrees, disagrees or insufficient
    cases: [<fixture id>/<case name>, ...]
    note: <what was traced, what is not covered>
```

- A finding is `wrong` when the specification demands something else, `unsupported` when nothing in the documents demands the expectation, `unclear-spec` when the documents do not settle it (a finding against the specification, settled there first), and `weak` when the case is right but does not test what its name says.
- `agrees` means: every case listed was traced to the passage that requires it and nothing the passage requires of the subject in those situations is missing. `disagrees` means some case contradicts the passage; `insufficient` means the cases do not cover the subject's rows in §5. A reviewer lists only cases they traced.
- The reviewer writes `fnv: null`. Before the record is committed, `cargo prop ledger --stamp <record>` replaces each with the FNV-1a 64 digest of the file's bytes as it stands, so that the record names what was read. Whoever stamps does so before changing any file the record names.
- A record is never edited after it is stamped, except to be withdrawn by deleting it. A later review is a new record.

### The status

`cargo prop ledger` prints one line for each subject:

- `UNTESTED`: no valid independent case bears on it. For a section or the context, no review cites a case for it.
- `UNREVIEWED`: independent cases bear on it and no review agrees.
- `VERIFIED`: a review agrees and cites at least one case, every case it cites exists, is independent and passes, and no file or document the review names has changed since it was stamped.
- `STALE`: a review agreed, and a file or document it names has changed since. A changed file is read again, by a new review.
- `DISPUTED`: a review disagrees, or has a `wrong` or `unsupported` finding on a case that bears on the subject. A dispute outranks agreement: it is settled by correcting the fixture or the specification (never the expectation alone, to make the evaluator pass) and reviewing again.

Only a stamped review whose files and documents have not changed since counts for `VERIFIED` or `DISPUTED`; an unstamped one counts for nothing. The build checks that every record is well formed: each subject exists, each case it names exists, it is stamped, and its reviewer kind is `agent` or `human`. The status itself does not gate the build; it says how far the evidence has been checked.

## What gates the build

`cargo test` runs every evaluation fixture and fails on any case that does not meet its expectation or any invariant above. For the recorded games it also checks what the adapter owes whatever the game (`crates/game-context/tests/`): building and using a context leaves the game's log, pending decisions and view as they were, and the log still replays to the same game; the recorded log and the live game give the same context; the context repeats the view's character, alignment and life for every player; and nothing it does not hold comes back as a value. Those checks are the implementer's and verify no particular answer. It also checks that every benchmark item is well formed and that every accepted proposition validates against its vocabulary, and scores the reference phrasebook mapper on the `dev` split. A mapper's score on `heldout` is a measurement, reported by `cargo prop bench`; it does not gate the build.
