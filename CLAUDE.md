# Clocktower

Clocktower is a deterministic rule engine that assists the human Storyteller of an in-person Blood on the Clocktower game. It executes the mechanical rules, validates what the Storyteller enters, and advances the game until a human is needed again. It is not an autonomous Storyteller, and no LLM ever decides a mechanical outcome.

`specs/architecture.md` is the baseline specification. Read it before changing anything structural. This file is about how to work here and why.

## The idea everything else follows from

The engine runs beside a live game, with real people at a table. If it is confidently wrong (a death that should not have happened, true information where the rules required false), the game is damaged, and what was said aloud cannot be unsaid. If it stops and says "I cannot resolve this, you decide", the Storyteller loses a few seconds.

A silent wrong answer costs far more than an explicit stop. So whenever something is uncertain, the right behaviour for the code, and for you while writing it, is to stop and surface the gap. Producing something plausible is the failure this project exists to avoid.

## Principles

### Stop instead of guessing

A situation that no rule covers ends in an `UNSUPPORTED` diagnostic and a stopped engine. Do not write fallbacks, "reasonable default" branches, or catch-alls that keep the game moving. An unimplemented rule is an honest gap that shows on the ledger. A guessed one is a defect nobody knows about.

This is why lint forbids `default` on a switch over a union: a new case must break the build, not get absorbed.

### The official rules are the authority, and your memory of them is not a source

You know a great deal about this game from training. Some of it is outdated, some is community custom, some is wrong, and from the inside you cannot tell which. Rule behaviour enters this repository only through a registry entry that cites a source pinned in `specs/ruleset-registry/sources.yaml`. If you cannot point to the passage, you do not know the rule.

Where the sources are silent or contradict each other, record the rule as `UNRESOLVED_RULING` and have the engine ask the Storyteller. Where a local ruling is adopted, record it as a house rule. Never present an invented ordering or interpretation as official.

This applies to counts and lists as much as to behaviour: how many characters a script has and what the night order is are facts to read from the pinned source, not to recall.

### The Storyteller decides, the engine executes

Where the rules give the Storyteller a choice, the engine exposes the legal options and waits. It never chooses for them, even when one option looks obviously best. Where a rule depends on meaning or behaviour the engine cannot observe (whether a public statement was true, whether a player's behaviour broke a constraint), a human supplies that judgement as an adjudication and the engine applies the mechanical consequences.

An adjudication supplies a missing premise. It is not permission to skip the other mechanical constraints that apply.

### The engine knows only what it was told

The game happens offline. The absence of a recorded event is not evidence that it did not happen. Information the engine proposed is not information a player received until delivery is confirmed. Undo can repair software state, but it cannot take back what a player has already heard, so history is appended to and corrected, never rewritten.

### Determinism

The same config, the same recorded inputs and the same ruleset version must always produce the same history. `packages/domain`, `packages/engine` and `packages/rulesets` therefore use no clocks, no ambient randomness, no I/O and no environment; lint enforces this. State changes only by committing events, so state is always the fold of the event log and can be rebuilt from the log alone. If a rule ever needs randomness, the outcome is a recorded input or comes from seeded state that is part of the game.

### Order is explicit

Resolution order comes from the official night order and from local priorities that are written down and cite a rule. Semantics must never depend on handler registration order, file order or object key order. If effects depend on each other in a cycle that the rules do not resolve, suspend and surface it. Do not invent a fixed point, and do not build a general conflict solver to avoid writing an explicit exception.

### Every outcome is traceable

Each committed event cites the rule ids that justify it and the entry that caused it. The kernel refuses events that cite no rule, and the harness refuses rule ids that are not registered. If you cannot name the rule behind an outcome, you have no basis for committing it.

### Keep different things different

These pairs look interchangeable in simple cases and are not. Most subtle bugs in this domain come from merging one of them.

- Actual character, perceived character, and how a player registers in a given context.
- Character identity, owning an ability, the ability working, and the ability being scheduled to act.
- Actual alignment, the character's default alignment, and registered alignment.
- Actually dead and apparently dead.
- An attempted kill, an actual death, an execution, and the public announcement.
- Information generated and information delivered.
- An ability malfunctioning and an ability being removed.

If a shortcut works only because two of these happen to coincide in the case at hand, it is wrong.

### Grow from tested cases

Shared primitives are extracted from characters that are already implemented and tested, not designed ahead of them. Do not build a universal ability language; ordinary handlers plus explicit exceptions are fine. The same restraint applies across phases: the core never imports an LLM, a network client or a UI, and later phases (propositions, mapper, advisor) consume read-only interfaces of the core without becoming dependencies of it.

## Evidence

A rule's status in the registry is a claim about evidence, and the build checks the claim.

- Expected outcomes come from the sources, written without looking at the implementation. A case made by running the engine and copying what it printed is a regression case; mark it `independent: false`. It never verifies a rule.
- When a fixture and the implementation disagree, go back to the source to find out which is wrong. Never edit an expectation to turn a test green, and never weaken, skip or delete a failing fixture.
- One reader who writes both the rule and its test from the same misreading produces a passing test of the wrong behaviour. Fixtures should come from a different author than the implementation: a human, or the `fixture-author` agent, which cannot run the engine. Promoting a rule to `VERIFIED_AGAINST_CASES` is a human-reviewed change, not something to do to your own implementation.
- `UNSUPPORTED` and `UNTESTED` are not passes. A passing test is evidence, not proof.

`specs/testing-standard.md` has the fixture format and the exact policy.

## Layout

| Path                     | Holds                                                                            | May import     |
| ------------------------ | -------------------------------------------------------------------------------- | -------------- |
| `packages/domain`        | Records that cross boundaries: inputs, events, decisions, diagnostics            | nothing        |
| `packages/engine`        | The kernel: advance, suspend, validate, rebuild, replay                          | domain         |
| `packages/rulesets`      | Rule implementations, one directory per script                                   | domain, engine |
| `packages/harness`       | Fixture runner, registry checks, ledger, and a synthetic ruleset that tests them | domain, engine |
| `apps/cli`               | Thin driver over the runtime API; no game logic                                  | anything       |
| `specs/ruleset-registry` | Pinned sources and the rule entries                                              |                |
| `tests/fixtures`         | Machine-readable cases for the real rulesets                                     |                |

Lint enforces the import column. `specs/execution-semantics.md` describes the kernel contract.

The synthetic ruleset in `packages/harness/synthetic` is a made-up counting game. It is the smallest complete example of a ruleset, its registry and its fixtures, and it lets the kernel and harness be tested without claiming anything about the real rules. Do not use it as a source for how Blood on the Clocktower works.

## Commands

```sh
pnpm install     # once per fresh checkout
pnpm check       # typecheck, lint and test: run before every commit
pnpm test        # tests only; `pnpm test <pattern>` for one file
pnpm ledger      # coverage ledger: each rule with its status and evidence
pnpm cli play <ruleset> '<setup json>'   # play a game from the terminal
pnpm format      # apply formatting
```

## Working on rules

Read `packages/rulesets/CLAUDE.md` before adding or changing a rule, and `tests/CLAUDE.md` before writing a fixture. In short: pinned source, then registry entry, then fixtures from the source, then the implementation, then an honest status.

`pnpm ledger` shows what is registered and how well it is evidenced; `specs/ruleset-registry/sources.yaml` shows what is pinned. Until the sources are pinned (milestone M0 in the specification), no Blood on the Clocktower rule may be registered or implemented, and the build refuses a registry without a pinned version.

## When you are unsure

- About a rule: find the passage in a pinned source. If it does not settle the question, record `UNRESOLVED_RULING` and say so. Do not settle it from memory or by what is easiest to implement.
- About the design: the specification lists open decisions in §15, and the kernel's shape is provisional until the vertical slice (M1) has tested it. Raise the question with the user instead of deciding by convenience.
- If the specification, this file and the code disagree, say so. Do not quietly follow whichever is most convenient.
