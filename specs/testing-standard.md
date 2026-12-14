# Testing standard

How rules are evidenced, and what the build accepts as evidence. It implements `architecture.md` §11. The working rules for authors are in `tests/CLAUDE.md`.

## Three things that must agree

| Thing | Where | Says |
| --- | --- | --- |
| Registry | `specs/ruleset-registry/` | What each rule requires, its source, and its status |
| Fixtures | `tests/fixtures/` | Concrete cases with the outcomes the source demands |
| Code | `crates/rulesets/` | What actually happens |

`cargo test` runs every fixture and fails if the three disagree. `cargo ledger` prints the result as a table.

## Fixtures

One YAML file per case, anywhere under `tests/fixtures/`. The schema is `crates/harness/src/schema.rs`; the files in `crates/synthetic/fixtures/` are worked examples. Unknown keys are refused, so a misspelt key is an error and not an ignored expectation.

```yaml
id: synthetic.run-down-and-choose # unique, lower case
title: The counter runs down, stops for a choice, and the game ends at zero
ruleset: synthetic
rules: [SYN-AUTO, SYN-CHOICE, SYN-END] # the registry rules this is evidence for
provenance:
  independent: true # derived from the source without consulting the implementation
  basis: Worked by hand from rules 1, 2 and 4, starting at 4.
assumptions: [] # anything the source does not state
players: []
setup: { start: 4 } # passed to the ruleset as is
steps:
  - expect: # the first step is the opening advance and takes no input
      status: SUSPENDED
      events:
        - { event: { type: Decremented, by: 1, to: 3 }, rules: [SYN-AUTO] }
      pending:
        - kind: StorytellerDecision
          rule: SYN-CHOICE
          prompt: { type: ChooseDecrement, options: [1, 2] }
      view: { counter: 3 }
  - input: # every later step sends one input
      decision: { rule: SYN-CHOICE } # must select exactly one pending decision
      answer: { type: Decrement, by: 2 }
    expect:
      status: TERMINAL
      outcome: { finished: true }
      events:
        - { event: { type: Decremented, by: 2, to: 1 }, rules: [SYN-CHOICE] }
        - { event: { type: Decremented, by: 1, to: 0 }, rules: [SYN-AUTO] }
      pending: []
```

Events, prompts, answers and views are written as the ruleset's own types serialise to JSON. Each script keeps those types, with no logic, in one file per character under `vocabulary/`, its shared types in `vocabulary/common.rs`, all re-exported by the script's `vocabulary.rs` (D46). These files are the one part of a ruleset a fixture author may read.

An accepted step must list all of its `events` and all decisions `pending` afterwards, in order. A rejected step is written `expect: { accepted: false, diagnostics: [INVALID_INPUT] }` and may expect nothing else, because it changes nothing. If setup itself must be refused, the first step expects the rejection.

Expected values are matched as deep subsets. An object matches when every key it lists matches, so unlisted keys are ignored. A list must have the same length and match item by item. Anything else must be equal. `outcome` is compared exactly.

A step may expect the engine to stop at a gap: `expect: { status: BLOCKED, stop: { rule: RULE-ID }, events, pending }` (D-arch-storyteller-rulings-recorded). The runner then checks the stop like any outcome instead of reporting the fixture `UNSUPPORTED`; a stop at another rule, or none, is still `UNSUPPORTED` or a failure. A fixture may not cite a rule it expects a stop on: a stop is never evidence for its rule.

To write a case about a stale or unknown input, an input may set `stateVersion` explicitly, or give a literal `decisionId` instead of `decision`.

A later step may make a manual override (D38, D54, D93) in place of an input: `override: { reason, replaces: [RULE-ID, ...], change, stateVersion }`, where `change` is in the ruleset's own words, `replaces` is optional and may name only rules an event or decision of the game has cited (the engine refuses others, D38), and `stateVersion` is optional, for a stale override. Its events are listed like any step's: the changes themselves cite no rule (`rules: []`) and are caused by the override entry; what the rules then require cites those rules.

## What the runner checks without being asked

On every step of every fixture:

- A rejected input leaves the history, the pending decisions and the view unchanged.
- Every rule id cited by an event or decision is in the registry.
- The history survives being stored as JSON and read back.
- State and pending decisions equal those rebuilt from the log alone.
- Replaying the accepted inputs reproduces the same history.

A `RULESET_FAULT` from the kernel fails the fixture.

## Results

| Result | Meaning |
| --- | --- |
| `PASS` | Every expectation and every invariant held |
| `FAIL` | An expectation or invariant did not hold |
| `UNSUPPORTED` | The engine stopped with `UNSUPPORTED`, or the ruleset does not exist |
| `UNTESTED` | The rule has no fixture |

A rule's evidence on the ledger is the worst result among its fixtures. `UNSUPPORTED` and `UNTESTED` are never counted as passes.

## What each status claims

| Status | Claim | The build fails if |
| --- | --- | --- |
| `UNIMPLEMENTED` | Registered from a source; no code yet | (nothing: fixtures may already exist and will not pass) |
| `IMPLEMENTED_UNVERIFIED` | Code exists | No implementation file is named, or a gating fixture does not pass |
| `VERIFIED_AGAINST_CASES` | Code exists, independent cases confirm it, and someone else has reviewed them | As above, or no independent gating fixture passes, or no review is recorded |
| `UNRESOLVED_RULING` | The sources do not settle the behaviour | The entry does not say what is unresolved |

A fixture is _gating_ once every rule it is evidence for claims an implementation. Before that it documents expected behaviour, runs, and is reported, but does not fail the build. This is what lets fixtures be written before the code.

The build also fails on a malformed registry or fixture file, a duplicate id, a fixture citing an unregistered rule or a rule of another ruleset, a rule citing a source that is not pinned, that is only guidance or a cross-check copy, or that is in the wrong language, a rule citing inferred English without the Chinese passage it was inferred from, an inferred source that names no official Chinese source, a pinned source whose committed text no longer matches its recorded hash, a review recorded on a rule that is not verified, and any rule registered while `sources.yaml` pins no ruleset version.

The decisions are checked as well (`specs/decisions.md`, D-proc-stable-decision-ids): the build fails on a decision id defined twice, a reference anywhere in the specs, registry, fixtures or instructions that names no decision, a supersession that does not point to an earlier decision, and a `VERIFIED_AGAINST_CASES` rule that a decision lists in its `Rules:` while its review does not name that decision. Such a rule goes back to `IMPLEMENTED_UNVERIFIED` in the change that records the decision.

A fixture that names a superseded decision and not the one that supersedes it is _stale_. That does not fail the build, so the decision can land first; `cargo next` lists it for a fixture author to re-derive, and holds back implementing and reviewing its rules until then. The order is always: the decision is recorded and reviewed, the affected rules and fixtures are found, a fixture author re-derives the expectations from the decision and the source, and only then is the implementation changed and checked against them. Nobody edits an expectation to follow the code.

A rule marked `outOfReach` (D-proc-out-of-reach-rules, `specs/ruleset-registry/README.md`) is one its ruleset cannot reach. The build fails if such a rule claims an implementation, if any fixture cites it, if its `because` or `closedBy` is empty, if a rule in `closedBy` is unregistered, unimplemented or itself out of reach, if a `refused` mark names no witness, or if a witness is not an independent, gating, passing fixture of the ruleset. The mark is not evidence: the rule's evidence stays `UNTESTED`, and the ledger counts the marks apart. `cargo next` gives such a rule no fixture, implementer or reviewer work and lists it as information, and `cargo next --bar <stages>` counts it, with an `UNRESOLVED_RULING` rule, as meeting the prototype bar of the M1c exit.

The ledger prints notes that do not fail the build: an `IMPLEMENTED_UNVERIFIED` rule with passing independent evidence is ready for review, and an `UNIMPLEMENTED` rule whose fixtures all pass probably has a stale status.

## Independence and review

`independent: true` is a statement by the author that the expectations were derived from the source without reading the implementation or running the engine. The build cannot check that; it can only refuse to treat anything else as verification.

Promotion to `VERIFIED_AGAINST_CASES` is therefore a separate act by someone who neither implemented the rule nor wrote its fixtures: a human, or the `rule-reviewer` agent. The reviewer compares each fixture's expectations with the cited source and checks that the fixtures cover what the entry requires, permits and forbids. The entry then records the review:

```yaml
status: VERIFIED_AGAINST_CASES
review:
  by: agent # or human
  reviewer: rule-reviewer
  basis: What was compared with what, and anything left unchecked.
```

The ledger shows who reviewed each verified rule. For a release, a human additionally reviews every rule that involves an interaction between characters, every unresolved ruling and house rule, and a sample of the rest (`specs/decisions.md`, D13).

## Other tests

Fixtures cover rule behaviour. Ordinary tests sit in each crate's `tests/` directory and cover the kernel and the harness itself. The harness is tested against the synthetic ruleset, including tests that each of its checks does fail when it should.
