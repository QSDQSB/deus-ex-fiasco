# Execution semantics

This describes the kernel in `crates/engine` as it is built. It implements the protocol of `architecture.md` §5 and §7 and nothing about Blood on the Clocktower. The shape is provisional until the vertical slice (M1) has tested it against real characters.

## The game is a value

A `Game<R>` is immutable data for ruleset `R`: the config, the setup, the log, the ruleset's state and the pending decisions. Its fields are private, and every transition returns a new `Game` and leaves the old one usable.

The log is the single ordered timeline. It holds three kinds of entry, numbered 0, 1, 2, …:

| Entry | Meaning |
| --- | --- |
| `event` | A committed mechanical fact, with the rule ids that justify it and the entry that caused it |
| `decision` | A point where the engine stopped for a human |
| `input` | An accepted human input, answering one decision |

The state version is the length of the log. Rejected inputs are not logged. Config, setup and log are all that need storing: state and pending decisions are rebuilt from them.

## What a ruleset provides

A ruleset is a marker type implementing `Ruleset` (`crates/engine/src/ruleset.rs`). It defines its own vocabulary as types: `Setup`, `State`, `Event`, `Prompt` (what a decision asks, including the legal answers), `Answer`, `Outcome` and `View`. Its functions take no `self`, so a ruleset has no state of its own.

| Function | Role |
| --- | --- |
| `init(config, setup)` | Check setup legality and give the state before any event |
| `apply(&mut state, event)` | The only place state changes |
| `step(&state)` | What happens next when nothing is pending |
| `answer(&state, decision, answer)` | The events a legal answer causes, or why the answer is not legal |
| `view(&state)` | The Storyteller's ground-truth snapshot, read by fixtures and interfaces |

`step` returns one of four things: `Commit` some events, `Suspend` on one or more decisions, `Terminal` with an outcome, or `Unsupported` with a message.

Because only `apply` can change state, the state is always the fold of the events, and the pending decisions are the logged decisions that no later input answers. `Game::rebuild` reconstructs a game from its log alone. `replay` re-executes recorded inputs from the initial state. These are the two different checks of `architecture.md` §7, and the harness runs both on every fixture.

## One transition

`game.advance(input)`:

1. If there is an input, check it. It must quote the current state version (`STALE_INPUT`), name a pending decision (`UNKNOWN_DECISION`), and be accepted by the ruleset's `answer` (`INVALID_INPUT`). A rejected input returns an equal game with `accepted: false`.
2. Log the input, remove the decision it answers, and commit the events from `answer`, each caused by the input.
3. While nothing is pending, call `step` and act on it. Stop when a decision is issued (`SUSPENDED`), the game ends (`TERMINAL`), or the engine cannot continue (`BLOCKED`).

`BLOCKED` has two causes. `UNSUPPORTED` means the ruleset reported a situation no rule covers. `STEP_LIMIT` means automatic resolution did not settle within the limit, which is how a dependency cycle shows up. In both cases the events already committed stay committed, and nothing is invented to get past the stop.

## What the kernel enforces

- An event must cite at least one rule, and a cause must be an earlier log entry.
- A step must commit at least one event or suspend on at least one decision.
- Breaking either is a `RULESET_FAULT`: the transition applies nothing and reports the defect. The kernel does not panic, because it may be running beside a live game.
- A game can only be created for the ruleset id and version its config names.

Determinism is structural. The core crates are `no_std`, and clippy forbids the types that could hide state (`crates/*/clippy.toml`).

## The runtime boundary

`crates/runtime` puts one JSON-speaking interface over any ruleset: a `Playable` starts games and a `Session` advances one, taking and returning JSON. The CLI and the harness use only this, and a later user interface would too. `Session::audit` checks, for the game as it stands, that the history survives a JSON round trip, that state and pending decisions equal those rebuilt from the log, and that replaying the accepted inputs reproduces the history.

## Not designed yet

- **Corrections and overrides.** There is no input for them, so a `BLOCKED` game has no way forward. Designing this is the first item of M1, alongside the first real characters.
- **Forking.** A fork is a replay of a prefix of the inputs; there is no function for it yet.
- **Player views and observations.** Decisions carry a visibility field, but nothing filters by recipient, and delivered information is not yet modelled apart from the `DeliveryConfirmation` decision kind.
- **Player state, abilities and effects.** `architecture.md` §4 lists them. Their types are to come out of the vertical slice.
- **Randomness.** No ruleset needs it yet. If one does, the outcome must be a recorded input or come from seeded state held in the game.
