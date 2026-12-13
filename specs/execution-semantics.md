# Execution semantics

This describes the kernel in `crates/engine` as it is built. It implements the protocol of `architecture.md` §5 and §7 and nothing about Blood on the Clocktower. The shape is provisional until the vertical slice (M1) has tested it against real characters.

## The game is a value

A `Game<R>` is immutable data for ruleset `R`: the config, the setup, the log, the ruleset's state and the pending decisions. Its fields are private, and every transition returns a new `Game` and leaves the old one usable.

The log is the single ordered timeline. It holds five kinds of entry, numbered 0, 1, 2, … in the order they were made, and is only ever appended to:

| Entry | Meaning |
| --- | --- |
| `event` | A committed mechanical fact, with the rule ids that justify it and the entry that caused it |
| `decision` | A point where the engine stopped for a human |
| `input` | An accepted human input, answering one decision |
| `branch` | The Storyteller went back to an earlier point and continued from there (D40) |
| `override` | The Storyteller changed the actual state by a manual override (D38) |

Each entry has a parent: a branch's parent is the entry it returns to, any other entry's parent is the entry before it. The **active branch** is the path from the last entry back to the first. Every other entry is **left**: kept, never rewritten, and still a point that can be returned to. `Game::active` lists the active branch.

The state version is the length of the log, so every accepted act, a branch included, makes inputs prepared earlier stale. Rejected inputs and refused branches are not logged. Config, setup and log are all that need storing: state and pending decisions are rebuilt from them.

## What a ruleset provides

A ruleset is a marker type implementing `Ruleset` (`crates/engine/src/ruleset.rs`). It defines its own vocabulary as types: `Setup`, `State`, `Event`, `Prompt` (what a decision asks, including the legal answers), `Answer`, `Outcome`, `Change` (what a manual override may change) and `View`. Its functions take no `self`, so a ruleset has no state of its own.

| Function | Role |
| --- | --- |
| `init(config, setup)` | Check setup legality and give the state before any event |
| `apply(&mut state, event)` | The only place state changes |
| `step(&state)` | What happens next when nothing is pending |
| `answer(&state, decision, answer)` | The events a legal answer causes, or why the answer is not legal |
| `manual_override(&state, status, change)` | The drafted events that carry out a manual override (the changes cite no rule, their consequences cite theirs), or why it cannot be applied where the game stands |
| `view(&state)` | The Storyteller's ground-truth snapshot, read by fixtures and interfaces |

`step` returns one of four things: `Commit` some events, `Suspend` on one or more decisions, `Terminal` with an outcome, or `Unsupported` with a message.

Because only `apply` can change state, the state is always the fold of the events on the active branch, and the pending decisions are the decisions on the active branch that no input on it answers. `Game::rebuild` reconstructs a game from its log alone, with the same fold that a branch uses. `replay` re-executes the recorded acts (`Act`: every input, branch and override, in log order) from the initial state; `Game::acts` reads them from the log. These are the two different checks of `architecture.md` §7, and the harness runs both on every fixture.

## One transition

`game.advance(input)`:

1. If there is an input, check it. It must quote the current state version (`STALE_INPUT`), name a pending decision (`UNKNOWN_DECISION`), and be accepted by the ruleset's `answer` (`INVALID_INPUT`). A rejected input returns an equal game with `accepted: false`.
2. Log the input, remove the decision it answers, and commit the events from `answer`, each caused by the input.
3. While nothing is pending, call `step` and act on it. Stop when a decision is issued (`SUSPENDED`), the game ends (`TERMINAL`), or the engine cannot continue (`BLOCKED`).

`BLOCKED` has two causes. `UNSUPPORTED` means the ruleset reported a situation no rule covers. `STEP_LIMIT` means automatic resolution did not settle within the limit, which is how a dependency cycle shows up. In both cases the events already committed stay committed, and nothing is invented to get past the stop.

## Branching (D40, D53)

`game.branch(Branch { state_version, to })`:

1. Check it. It must quote the current state version (`STALE_INPUT`), and `to` must be a point where the game rested: an entry followed in the log by an input, a branch or an override. Anything else is `INVALID_INPUT`: an entry that does not exist, the entry the game rests at now, or a point inside an automatic resolution (between an input and its events, inside a batch of events, between two decisions issued together), whose state the game never waited in. A refused branch applies nothing.
2. Append the `branch` entry. State and pending decisions are the fold of the new active branch, which ends at `to`.
3. Resolve as `advance` does. From a resting point this appends nothing: the game is again suspended, terminal or blocked as it was there. A point where the game stopped at `STEP_LIMIT` is the exception: resolving again appends another run of events, as `advance` does.

A wrong entry is repaired by branching to the point before it and entering the right one; an undo is a branch to the point before the last input. A left branch, the entries after the target, can be returned to by branching to its last entry, which was followed by the branch that left it. A branch entry is itself a resting point. A decision left behind cannot be answered (`UNKNOWN_DECISION`): decision ids are log positions and never repeat.

Still open, as D40 says: what the engine does about information already told to players on a branch that was left. Delivered information is not modelled yet, and a branch is the Storyteller's explicit act, so the engine neither warns nor guesses.

## Manual override (D35, D37, D38, D54, D93)

`game.manual_override(ManualOverride { state_version, reason, replaces, change })`, at any point: suspended, blocked or ended.

1. Check it. It must quote the current state version (`STALE_INPUT`), give a reason that is not blank (`INVALID_INPUT`), and name in `replaces` only rules that an event or a decision on the active branch cites (`INVALID_INPUT`): an outcome it replaced exists only where a rule was cited (D38). The ruleset's `manual_override` turns `change` into drafted events, given where the game stands (`status`), so that a change D35 allows only past a gap can be refused elsewhere; its refusal is `INVALID_INPUT`, and so is a change that yields no draft citing no rule (no change itself). A refused override applies nothing.
2. Append the `override` entry and withdraw every pending decision: it was asked of the state before the change, and its legal answers may no longer hold. A withdrawn decision cannot be answered (`UNKNOWN_DECISION`).
3. Commit the events, each caused by the override entry. A draft that cites no rule is one of the changes themselves, and cites the override; a draft that cites rules is what those rules require of the changed state, committed as for any other cause (D93: an override death is a real death, and the Scarlet Woman, a win or an ability ending follow under their own rules). They change the actual state, through `apply`, like any event.
4. Resolve as `advance` does: `step` asks again from the changed state.

`change` is in the ruleset's own words, so a recorded override means the same thing when replayed (D37). `replaces` names the rules whose outcome the override replaced (D38), recorded in the `override` entry. The kernel does not read the registry, so it cannot check that a rule is registered; it checks that the game cited it, and the harness refuses any cited rule that is not registered, so in a fixture both hold. An override that changes nothing is refused, so a "skip the step" past a gap (D35) must be a change that commits an event. Because an override withdraws whatever was pending, `step` must be right from any state, including one reached when only some of the decisions it asked together were answered.

An override is a human act: the entry before it is a resting point, so a branch can return to before it (an undo) or to after it.

## What the kernel enforces

- An event must cite at least one rule or be caused by a manual override (D38), and a cause must be an earlier entry on the active branch.
- A step must commit at least one event or suspend on at least one decision.
- Breaking either is a `RULESET_FAULT`: the transition applies nothing and reports the defect. The kernel does not panic, because it may be running beside a live game.
- A game can only be created for the ruleset id and version its config names.

Determinism is structural. The core crates are `no_std`, and clippy forbids the types that could hide state (`crates/*/clippy.toml`).

## The runtime boundary

`crates/runtime` puts one JSON-speaking interface over any ruleset: a `Playable` starts games and a `Session` advances one, taking and returning JSON. The CLI and the harness use only this, and a later user interface would too. `Session::audit` checks, for the game as it stands, that the history survives a JSON round trip, that state and pending decisions equal those rebuilt from the log, and that replaying the accepted inputs reproduces the history.

## Not designed yet

- **What overrides leave for later.** The ledger's count of overrides per rule (D35, D38) is not built; fixtures cannot yet express a branch. Trouble Brewing's `Change` covers the statuses of D37 (character, alignment, life, poisoned, protected); D35's closed set past a gap beyond those, and the free edit, are not written yet.
- **Player views and observations.** Decisions carry a visibility field, but nothing filters by recipient, and delivered information is not yet modelled apart from the `DeliveryConfirmation` decision kind.
- **Player state, abilities and effects.** `architecture.md` §4 lists them. Their types are to come out of the vertical slice.
- **Randomness.** No ruleset needs it yet. If one does, the outcome must be a recorded input or come from seeded state held in the game.
