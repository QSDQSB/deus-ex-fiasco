# Clocktower

Clocktower is a deterministic rule engine that assists the human Storyteller of an in-person Blood on the Clocktower game. It executes the mechanical rules, validates what the Storyteller enters, and advances the game until a human is needed again. It is not an autonomous Storyteller, and no LLM ever decides a mechanical outcome.

`specs/architecture.md` is the baseline specification, kept as written. `specs/decisions.md` lists what has been decided since and is current where the two differ. Read both before changing anything structural, and do not reopen a recorded decision without the user. This file is about how to work here and why.

## The idea everything else follows from

The engine runs beside a live game, with real people at a table. If it is confidently wrong (a death that should not have happened, true information where the rules required false), the game is damaged, and what was said aloud cannot be unsaid. If it stops and says "I cannot resolve this, you decide", the Storyteller loses a few seconds.

A silent wrong answer costs far more than an explicit stop. So whenever something is uncertain, the right behaviour for the code, and for you while writing it, is to stop and surface the gap. Producing something plausible is the failure this project exists to avoid.

## Principles

### Stop instead of guessing

A situation that no rule covers ends in `Step::Unsupported` and a stopped engine. Do not write fallbacks, "reasonable default" branches, or catch-alls that keep the game moving. An unimplemented rule is an honest gap that shows on the ledger. A guessed one is a defect nobody knows about.

This is why the core crates deny `_ =>` arms when matching an enum, and deny `todo!`, `unimplemented!`, `unwrap` and `panic!`: a new case must break the build, and an unfinished branch must say so to the Storyteller instead of crashing or pretending.

### The official rules are the authority, and your memory of them is not a source

You know a great deal about this game from training. Some of it is outdated, some is community custom, some is wrong, and from the inside you cannot tell which. Rule behaviour enters this repository only through a registry entry that cites a source pinned in `specs/ruleset-registry/sources.yaml`. If you cannot point to the passage, you do not know the rule.

Where the sources are silent or contradict each other, record the rule as `UNRESOLVED_RULING` and have the engine ask the Storyteller. Where a local ruling is adopted, record it as a house rule. Never present an invented ordering or interpretation as official.

The rules are pinned in English and in Chinese, and the two texts should agree. Where only the Chinese text speaks, the rule cites the English inferred from that passage under `specs/sources/en-inferred/`, always together with the Chinese passage itself; inferred English is labelled as such and is never official text. If both speak and differ, that is a conflict: record it, have the engine ask, and raise it with the user at once. Do not follow whichever reading seems more plausible.

This applies to counts and lists as much as to behaviour: how many characters a script has and what the night order is are facts to read from the pinned source, not to recall.

### The Storyteller decides, the engine executes

Where the rules give the Storyteller a choice, the engine exposes the legal options and waits. It never chooses for them, even when one option looks obviously best, and even when only one option is legal: a forced choice is still a pending decision that the Storyteller confirms.

The one narrowing is Yes But Don't (YBD, D104, `specs/yes-but-dont.md`): a choice the rules allow but that spoils the game is a recorded house rule, and the engine treats it as impossible. A session adds one only under D104's two tests.

Where a rule depends on meaning or behaviour the engine cannot observe (whether a public statement was true, whether a player's behaviour broke a constraint), a human supplies that judgement as an adjudication and the engine applies the mechanical consequences. An adjudication supplies a missing premise. It is not permission to skip the other mechanical constraints that apply.

### The engine knows only what it was told

The game happens offline. The absence of a recorded event is not evidence that it did not happen. Information the engine proposed is not information a player received until delivery is confirmed. Undo can repair software state, but it cannot take back what a player has already heard, so history is appended to and corrected, never rewritten.

### Determinism

The same config, the same recorded inputs and the same ruleset version must always produce the same history. The core crates are `no_std`, so clocks, files, the network, the environment and randomly ordered hash maps do not exist there, and clippy forbids the interior-mutability and atomic types that could still hide state. A ruleset is a set of functions with no `self`, and only `apply` receives the state mutably, so state is always the fold of the event log and can be rebuilt from the log alone. If a rule ever needs randomness, the outcome is a recorded input or comes from seeded state that is part of the game.

Do not weaken these guards to get something to compile. If the core seems to need `std`, the code belongs outside the core.

### Order is explicit

Resolution order comes from the official night order and from local priorities that are written down and cite a rule. Semantics must never depend on registration order, module order or map iteration order. If effects depend on each other in a cycle that the rules do not resolve, suspend and surface it. Do not invent a fixed point, and do not build a general conflict solver to avoid writing an explicit exception.

### Every outcome is traceable

Each committed event cites the rule ids that justify it and the entry that caused it. The kernel refuses events that cite no rule, and the harness refuses rule ids that are not registered. If you cannot name the rule behind an outcome, you have no basis for committing it.

### Keep different things different

These look interchangeable in simple cases and are not. Most subtle bugs in this domain come from merging them. Give each its own type.

- Actual character, perceived character, and how a player registers in a given context.
- Character identity, owning an ability, the ability working, and the ability being scheduled to act.
- Actual alignment, the character's default alignment, and registered alignment.
- Actually dead and apparently dead.
- An attempted kill, an actual death, an execution, and the public announcement.
- Information generated and information delivered.
- An ability malfunctioning and an ability being removed.

If a shortcut works only because two of these happen to coincide in the case at hand, it is wrong.

### Grow from tested cases

Shared primitives are extracted from characters that are already implemented and tested, not designed ahead of them. Do not build a universal ability language; ordinary functions plus explicit exceptions are fine. The same restraint applies across phases: the core never depends on an LLM, a network client or a UI, and later phases (propositions, mapper, advisor) consume read-only interfaces of the core without becoming dependencies of it.

## Evidence

A rule's status in the registry is a claim about evidence, and the build checks the claim.

- Expected outcomes come from the sources, written without looking at the implementation. A case made by running the engine and copying what it printed is a regression case; mark it `independent: false`. It never verifies a rule.
- When a fixture and the implementation disagree, go back to the source to find out which is wrong. Never edit an expectation to turn a test green, and never weaken, skip or delete a failing fixture.
- One reader who writes both the rule and its test from the same misreading produces a passing test of the wrong behaviour. So three roles stay separate: whoever implements a rule does not write its independent fixtures and does not promote it. Fixtures come from a human or the `fixture-author` agent. Promotion to `VERIFIED_AGAINST_CASES` is done by a human or the `rule-reviewer` agent, and the entry records which.
- `UNSUPPORTED` and `UNTESTED` are not passes. A passing test is evidence, not proof.

`specs/testing-standard.md` has the fixture format and the exact policy.

## Layout

| Path | Holds | May depend on |
| --- | --- | --- |
| `crates/domain` | Records that cross boundaries: inputs, events, decisions, diagnostics | nothing |
| `crates/engine` | The kernel and the `Ruleset` trait: advance, suspend, rebuild, replay | domain |
| `crates/runtime` | The JSON boundary over any ruleset, for a CLI, UI or harness | domain, engine |
| `crates/rulesets` | Rule implementations, one module per script | domain, engine, runtime |
| `crates/synthetic` | A made-up counting game that tests the kernel and harness | domain, engine |
| `crates/harness` | Fixture runner, registry checks, ledger | domain, runtime |
| `apps/cli` | Thin driver over the runtime; no game logic | anything |
| `apps/pin` | Fetches the sources in the pin plan and writes `sources.yaml` | anything |
| `specs/ruleset-registry` | The pin plan, the pinned sources and the rule entries | |
| `specs/sources` | The committed text of every pinned source, never edited; `en-inferred/` holds the English this repository inferred from Chinese passages | |
| `tests/fixtures` | Machine-readable cases for the real rulesets | |

The first five are the core and are `no_std`. The harness never depends on `rulesets`; rulesets are handed to it. `specs/execution-semantics.md` describes the kernel contract.

`crates/synthetic` is the smallest complete example of a ruleset, its registry and its fixtures. It says nothing about Blood on the Clocktower; do not use it as a source for the real rules.

Phase II (propositions about a game and their deterministic evaluation, D-proc-phase2-parallel-track) is a separate track: `crates/propositions` (`no_std`, depends on domain only), `crates/mapper`, `crates/game-context` (the read-only context over a real game; depends on propositions, runtime and rulesets) and `apps/prop`, specified in `specs/phase2/` with evidence in `tests/propositions/` and `tests/mapping/`. No crate in the table above depends on them, and they read a game only through a read-only context. Read `specs/phase2/architecture.md` before working there.

## Commands

```sh
scripts/check              # format check, clippy and tests: run before every commit
cargo test --workspace     # tests only
cargo lint                 # clippy with warnings as errors
cargo fmt --all            # apply formatting
cargo ledger               # coverage ledger: each rule with its status and evidence
cargo next                 # the ready work, by role, read from the repository (--json, --lang zh)
cargo dashboard            # write the project dashboard to target/dashboard/index.html
cargo play <ruleset> '<setup json>'   # play a game from the terminal
cargo prop fixtures     # Phase II: run the proposition fixtures (also eval, check, bench)
cargo pin                  # fetch every source in the pin plan again (network; the owner decides)
cargo pin inferred         # check the inferred English against the pinned Chinese text and record it (offline)
```

## Branches and worktrees

Work that exists only in a local worktree is lost when the worktree goes, and finished worktrees pile up (74 had by 2026-12-13). So:

- Every session works on its own `claude/<short-name>` branch, pushes it and opens a pull request before it ends; a brief for a child session says so. Nothing is left only on this machine.
- A session that merges a helper's (`isolation: "worktree"`) branch into its own then removes that helper's worktree and branch: `git worktree remove <path>` and `git branch -d <branch>`, both from the Agent tool result. `-d` refuses an unmerged branch; never force it.
- A child session's own worktree goes when the session is archived, which the app does once its pull request merges ("Auto-archive after PR merge or close"). The coordinating session, which merges (D69), archives a worker it merged for if that is off.

## Decisions across parallel sessions

A new decision gets a named id (`D-rule-…`, `D-arch-…`, `D-proc-…`), never the next number, so parallel branches cannot collide; D1 to D108 keep theirs. A decision that changes an earlier one says `Supersedes:` or `Refines:` it, and a rule decision lists the rules it changes; the build checks the ids, the links and the verified rules they touch, and `cargo next` lists the fixtures a supersession left stale. Several coordinating sessions are allowed but take independent work and send each other a short note of what they take (D-proc-several-coordinators); before landing, each merges `origin/main` and reads the decisions that arrived: a clean Git merge says nothing about whether two rulings agree. The format is in the header of `specs/decisions.md`.

## Working on rules

A session starts with `/next` (`.claude/commands/next.md`): it lists the ready work, asks the owner what is open, and runs helpers by role.

Read `crates/rulesets/CLAUDE.md` before adding or changing a rule, and `tests/CLAUDE.md` before writing a fixture. In short: pinned source, then registry entry, then the vocabulary, then fixtures from the source, then the implementation, then an honest status, then review by someone else.

`cargo ledger` shows what is registered and how well it is evidenced; `specs/ruleset-registry/sources.yaml` shows what is pinned, and `specs/sources/` holds the pinned text. A rule may rest only on that text. If a rule needs a page that is not pinned, stop and ask: adding to the pin plan, or moving a pin, is the user's decision.

## When you are unsure

- About a rule: find the passage in a pinned source. If it does not settle the question, record `UNRESOLVED_RULING` and say so. Do not settle it from memory or by what is easiest to implement.
- About the design: check `specs/decisions.md` first. The specification lists what is still open in §15, and the kernel's shape is provisional until the vertical slice (M1) has tested it. Raise an open question with the user instead of deciding by convenience, and record the answer in the decisions file.
- If the specification, this file and the code disagree, say so. Do not quietly follow whichever is most convenient.
