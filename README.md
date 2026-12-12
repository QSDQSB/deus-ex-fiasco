# deus-ex-fiasco

A deterministic rule engine and semantic reasoning framework for Blood on the Clocktower. Automate what can be formalised, reason about what can be known, and leave human judgement to the Storyteller.

## Status

Skeleton. The kernel, the conformance harness and the working rules are in place and tested against a synthetic ruleset. The official sources for the three base scripts are pinned, in English and Chinese, under `specs/sources/`. No Blood on the Clocktower rule is implemented yet.

## Getting started

Needs a recent stable Rust toolchain with clippy and rustfmt. It is built and tested with Rust 1.97.

```sh
scripts/check                             # format check, clippy, tests
cargo ledger --synthetic                  # what a coverage ledger looks like
cargo play synthetic '{"start": 4}'       # play the synthetic game; answer with {"type": "Decrement", "by": 2}
cargo play tb "$(cat examples/tb-five-players.json)" < examples/tb-five-players-evil-wins.txt
                                          # a scripted Trouble Brewing game, setup to evil's win; drop the < to answer by hand
```

## Where to read

| Document | About |
| --- | --- |
| [CLAUDE.md](CLAUDE.md) | Principles and working rules, for people and coding agents |
| [specs/architecture.md](specs/architecture.md) | The baseline specification |
| [specs/decisions.md](specs/decisions.md) | What has been decided since the baseline |
| [specs/execution-semantics.md](specs/execution-semantics.md) | The kernel contract as built |
| [specs/testing-standard.md](specs/testing-standard.md) | Fixtures, results and what the build accepts as evidence |
| [specs/ruleset-registry/README.md](specs/ruleset-registry/README.md) | How rules and their sources are recorded |
