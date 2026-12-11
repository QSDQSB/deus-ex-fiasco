# Testing standard

How rules are evidenced, and what the build accepts as evidence. It implements `architecture.md` §11. The working rules for authors are in `tests/CLAUDE.md`.

## Three things that must agree

| Thing    | Where                     | Says                                                |
| -------- | ------------------------- | --------------------------------------------------- |
| Registry | `specs/ruleset-registry/` | What each rule requires, its source, and its status |
| Fixtures | `tests/fixtures/`         | Concrete cases with the outcomes the source demands |
| Code     | `packages/rulesets/`      | What actually happens                               |

`pnpm test` runs every fixture and fails if the three disagree. `pnpm ledger` prints the result as a table.

## Fixtures

One YAML file per case, anywhere under `tests/fixtures/`. The schema is `packages/harness/src/schema.ts`; the files in `packages/harness/synthetic/fixtures/` are worked examples.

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
        - { type: Decremented, payload: { by: 1, to: 3 }, rules: [SYN-AUTO] }
      pending:
        - { kind: StorytellerDecision, rule: SYN-CHOICE, constraints: { by: [1, 2] } }
      view: { counter: 3 }
  - input: # every later step sends one input
      decision: { rule: SYN-CHOICE } # must select exactly one pending decision
      kind: StorytellerDecision
      payload: { by: 2 }
    expect:
      status: TERMINAL
      outcome: { finished: true }
      events:
        - { type: Decremented, payload: { by: 2, to: 1 }, rules: [SYN-CHOICE] }
        - { type: Decremented, payload: { by: 1, to: 0 }, rules: [SYN-AUTO] }
      pending: []
```

An accepted step must list all of its `events` and all decisions `pending` afterwards, in order. A rejected step is written `expect: { accepted: false, diagnostics: [INVALID_INPUT] }` and may expect nothing else, because it changes nothing. If setup itself must be refused, the first step expects the rejection.

Expected values are matched as deep subsets. An object matches when every key it lists matches, so unlisted keys are ignored. A list must have the same length and match item by item. Anything else must be equal. `outcome` is compared exactly.

To write a case about a stale or unknown input, an input may set `stateVersion` explicitly, or give a literal `decisionId` instead of `decision`.

## What the runner checks without being asked

On every step of every fixture:

- A rejected input returns the same game, unchanged.
- Log sequence numbers are 0, 1, 2, ….
- The history is plain JSON.
- State and pending decisions equal those rebuilt from the log alone.
- Every rule id cited by an event or decision is in the registry.

And at the end, replaying the accepted inputs reproduces the same history.

## Results

| Result        | Meaning                                                              |
| ------------- | -------------------------------------------------------------------- |
| `PASS`        | Every expectation and every invariant held                           |
| `FAIL`        | An expectation or invariant did not hold                             |
| `UNSUPPORTED` | The engine stopped with `UNSUPPORTED`, or the ruleset does not exist |
| `UNTESTED`    | The rule has no fixture                                              |

A rule's evidence on the ledger is the worst result among its fixtures. `UNSUPPORTED` and `UNTESTED` are never counted as passes.

## What each status claims

| Status                   | Claim                                        | The build fails if                                                 |
| ------------------------ | -------------------------------------------- | ------------------------------------------------------------------ |
| `UNIMPLEMENTED`          | Registered from a source; no code yet        | (nothing: fixtures may already exist and will not pass)            |
| `IMPLEMENTED_UNVERIFIED` | Code exists                                  | No implementation file is named, or a gating fixture does not pass |
| `VERIFIED_AGAINST_CASES` | Code exists and independent cases confirm it | As above, or no independent gating fixture passes                  |
| `UNRESOLVED_RULING`      | The sources do not settle the behaviour      | The entry does not say what is unresolved                          |

A fixture is _gating_ once every rule it is evidence for claims an implementation. Before that it documents expected behaviour, runs, and is reported, but does not fail the build. This is what lets fixtures be written before the code.

The build also fails on a malformed registry or fixture file, a duplicate id, a fixture citing an unregistered rule or a rule of another ruleset, a rule citing a source that is not pinned, and any rule registered while `sources.yaml` pins no ruleset version.

The ledger prints notes that do not fail the build: an `IMPLEMENTED_UNVERIFIED` rule with passing independent evidence is ready to be reviewed for promotion, and an `UNIMPLEMENTED` rule whose fixtures all pass probably has a stale status.

## Independence

`independent: true` is a statement by the author that the expectations were derived from the source without reading the implementation or running the engine. The build cannot check that; it can only refuse to treat anything else as verification. Promotion to `VERIFIED_AGAINST_CASES` is therefore a reviewed change by someone who has compared the fixtures with the source.

## Other tests

Fixtures cover rule behaviour. Ordinary unit tests sit beside the code in `packages/*/test/` and cover the kernel and the harness itself. The harness is tested against a synthetic ruleset, including tests that each of its checks does fail when it should.
