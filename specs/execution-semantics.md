# Execution semantics

This describes the kernel in `packages/engine` as it is built. It implements the protocol of `architecture.md` §5 and §7 and nothing about Blood on the Clocktower. The shape is provisional until the vertical slice (M1) has tested it against real characters.

## The game is a value

A `Game` is immutable data: the config, the setup, the log, the ruleset's state and the pending decisions. Every transition returns a new `Game` and leaves the old one usable. The ruleset is passed to each call and is not part of the value, so a game can be serialised at any suspension.

The log is the single ordered timeline. It holds three kinds of entry, numbered 0, 1, 2, …:

| Entry      | Meaning                                                                                     |
| ---------- | ------------------------------------------------------------------------------------------- |
| `event`    | A committed mechanical fact, with the rule ids that justify it and the entry that caused it |
| `decision` | A point where the engine stopped for a human                                                |
| `input`    | An accepted human input, answering one decision                                             |

The state version is the length of the log. Rejected inputs are not logged.

## What a ruleset provides

A `Ruleset` is a set of pure functions (`packages/engine/src/ruleset.ts`):

| Function                           | Role                                                                     |
| ---------------------------------- | ------------------------------------------------------------------------ |
| `init(config, setup)`              | Check setup legality and give the state before any event                 |
| `apply(state, event)`              | The only place state changes                                             |
| `step(state)`                      | What happens next when nothing is pending                                |
| `validate(state, decision, input)` | Why an input is not a legal answer                                       |
| `resolve(state, decision, input)`  | The events a legal answer causes                                         |
| `view(state)`                      | The Storyteller's ground-truth snapshot, read by fixtures and interfaces |

`step` returns one of four things: `commit` some events, `suspend` on one or more decisions, `terminal` with an outcome, or `unsupported` with a diagnostic.

Because state changes only through `apply`, the state is always the fold of the events, and the pending decisions are the logged decisions that no later input answers. `rebuild` reconstructs a game from its log alone. `replay` re-executes recorded inputs from the initial state. These are the two different checks of `architecture.md` §7, and the harness runs both on every fixture.

## One transition

`advance(ruleset, game, input?)`:

1. If there is an input, check it. It must quote the current state version (`STALE_INPUT`), name a pending decision (`UNKNOWN_DECISION`), be of the kind that decision takes, and pass the ruleset's `validate` (`INVALID_INPUT`). A rejected input returns the same game with `accepted: false`.
2. Log the input, remove the decision it answers, and commit the events from `resolve`, each caused by the input.
3. While nothing is pending, call `step` and act on it. Stop when a decision is issued (`SUSPENDED`), the game ends (`TERMINAL`), or the engine cannot continue (`BLOCKED`).

`BLOCKED` has two causes. `UNSUPPORTED` means the ruleset reported a situation no rule covers. `STEP_LIMIT` means automatic resolution did not settle within the limit, which is how a dependency cycle shows up. In both cases the events already committed stay committed, and nothing is invented to get past the stop.

## What the kernel enforces

- An event must cite at least one rule. One that cites none is a `RulesetFault`, which throws: it is a defect in the ruleset, not a game situation.
- A cause must be an earlier log entry.
- State and history are deeply frozen. In-place mutation throws.
- A game can only be advanced by the ruleset id and version that created it.

Every function a ruleset provides must be deterministic. Lint keeps clocks, randomness, I/O and the environment out of `domain`, `engine` and `rulesets`.

## Not designed yet

- **Corrections and overrides.** The input kind exists and is refused with `UNSUPPORTED`. Until the correction policy of `architecture.md` §15 is settled, a `BLOCKED` game has no way forward.
- **Forking.** A fork is a replay of a prefix of the inputs; there is no function for it yet.
- **Player views and observations.** Decisions carry a visibility field, but nothing filters by recipient, and delivered information is not yet modelled apart from the `DeliveryConfirmation` input kind.
- **Player state, abilities and effects.** `architecture.md` §4 lists them. Their records are to come out of the vertical slice.
- **Randomness.** No ruleset needs it yet. If one does, the outcome must be a recorded input or come from seeded state held in the game.
