# deus-ex-fiasco

A deterministic rule engine and semantic reasoning framework for Blood on the Clocktower. Automate what can be formalised, reason about what can be known, and leave human judgement to the Storyteller.

## Status

Skeleton. The kernel, the conformance harness and the working rules are in place and tested against a synthetic ruleset. No Blood on the Clocktower rule is implemented: that starts once the official sources are pinned.

## Getting started

Needs Node 22.18 or later and pnpm.

```sh
pnpm install
pnpm check                                  # typecheck, lint, test
pnpm ledger --synthetic                     # what a coverage ledger looks like
pnpm cli play synthetic '{"start": 4}'      # play the synthetic game; answer with {"by": 2}
```

## Where to read

| Document                                                             | About                                                      |
| -------------------------------------------------------------------- | ---------------------------------------------------------- |
| [CLAUDE.md](CLAUDE.md)                                               | Principles and working rules, for people and coding agents |
| [specs/architecture.md](specs/architecture.md)                       | The baseline specification                                 |
| [specs/execution-semantics.md](specs/execution-semantics.md)         | The kernel contract as built                               |
| [specs/testing-standard.md](specs/testing-standard.md)               | Fixtures, results and what the build accepts as evidence   |
| [specs/ruleset-registry/README.md](specs/ruleset-registry/README.md) | How rules and their sources are recorded                   |
