# Survey of community projects

Made on 2026-12-11 under `decisions.md` D9. Code and documents were read, never built or run. **Nothing here is a source for a rule.** It records how other projects model the game, which of their ideas are worth borrowing, and edge cases to look up in the pinned text. Each edge case is a question; its answer comes from `specs/sources/` or it is `UNRESOLVED_RULING`.

The reading was done by four subagents, one per group of projects. Their claims cite files in each project at the commit read; they were not checked line by line, and a project can be misread.

## Projects read

| Project | Language, licence | Last commit | What it is | Worth reading for |
| --- | --- | --- | --- | --- |
| [csansoon/grimorium](https://github.com/csansoon/grimorium) | TypeScript; "MIT" in the README only, no licence file | 2026-09-15 | Storyteller app, Trouble Brewing, logic tied to React components | Per-query registration: `perceive(target, observer, context)` |
| [pnkfelix/botc-asp](https://github.com/pnkfelix/botc-asp) | Answer Set Programming; MIT or Apache-2.0 | 2026-03-12 | Consistency checker over all three scripts: finds every world that fits what was observed | Predicates for each distinction; `unsat_` tests for impossible outcomes |
| botcsta.vercel.app | Unknown; no public source found | | Storyteller assistant; minified bundle only | Little |
| [Olalall/botc-ai-storyteller-public](https://github.com/Olalall/botc-ai-storyteller-public) | Node.js; MIT | 2026-07-21 | Storyteller server; an LLM only drafts wording and is off by default | The candidate and override boundary (below) |
| [Persona-na/clocktower-storyteller](https://github.com/Persona-na/clocktower-storyteller) | Node.js; no licence, so all rights reserved | 2026-12-11 | Human-in-the-loop tool with legal-option lists and adjudications | Undo that appends `action_undone`; optimistic revision check |
| [Donald147852/AI-BotC](https://github.com/Donald147852/AI-BotC) (`botc-automod`) | Python; MIT in the subfolder only | 2026-12-04 | Automatic or human-overridden Storyteller, three scripts | Staged delivery of information; negative-control tests |
| [dwarkeshsp/clocktower](https://github.com/dwarkeshsp/clocktower) | Python; MIT | 2026-12-11 | LLM-against-LLM evaluation with a scripted Storyteller | Registration returns the set of legal answers |
| [olarozenfeld/botc](https://github.com/olarozenfeld/botc) | C++; Apache-2.0 | 2025-04-06 | SAT solver over one player's view of a game | Constraints true in every world, for the later proposition phase |
| [bra1n/townsquare](https://github.com/bra1n/townsquare) | Vue; GPL-3.0 | 2023-11-06 | The online grimoire; enforces no rules | Nothing for the engine |

Also seen and not read: kevinnie2003/botc-storyteller (CC BY-NC, a token tracker), Hidden-Identity-Games/blood-on-the-clocktower (token tracker), lilserf/bot-on-the-clocktower (Discord bot) and a few LLM-agent projects.

None of these projects is adopted. Licence matters only if code is ever copied, and none will be.

## Ideas worth borrowing

1. **Overrides stay inside the legal shape** (botc-ai-storyteller, `modules/mvp/NightCandidateOverride.js`). The engine proposes a candidate outcome. The Storyteller may accept it, change only fields on an allowlist, which are validated again, or confirm it as "record only" with a mandatory reason. The kind of result, its recipient and the kind of state change are locked, so an override can never become an arbitrary state patch. This is the closest model for our corrections input (D5).
2. **Undo appends, it does not erase** (Persona-na, `public/app.js`). Undo restores the state but keeps the events and appends `action_undone`. It also rejects a save made against a stale revision, as our `STALE_INPUT` does.
3. **Generated and delivered information are separate** (AI-BotC: `_review`, `edit_pending`, `send_pending`). Messages are staged and only count once sent, which matches our delivery confirmation.
4. **Registration is answered per query** (grimorium `perceive`, AI-BotC `reg()` keyed by time, asker, ability and target; dwarkeshsp returns a set). When a query touches a player who might register otherwise, the engine asks. All of them store the answer as state or draw it at random; for us it is a Storyteller decision in the log.
5. **A working ability and an impaired one are two branches of each information rule** (botc-asp). When the ability works, the information is constrained; when it does not, the Storyteller's legal range is stated. A drunk Empath's legal answers are then a prompt, not a guess.
6. **Impossible outcomes as tests** (botc-asp `unsat_` files, AI-BotC negative controls). A fixture that asserts an outcome is refused is cheap and catches loosened guards.

## Patterns to avoid

- **Silent defaults.** grimorium falls back to `townsfolk` for a missing role and allows a nomination whose nominator is missing; equal-priority handlers run in array order. botc-ai-storyteller applies the Virgin and Scarlet Woman effects in day-flow code without asking anyone.
- **State surgery as the correction mechanism.** grimorium's effect editor and townsquare's `update` change state with no record that the engine's result was overridden or why.
- **History rewritten.** grimorium edits the last snapshot in place; dwarkeshsp truncates its event log when restoring a checkpoint; Hidden-Identity-Games's undo ring pushes several snapshots for one user action.
- **One flag for every malfunction.** Most projects reduce drunk and poisoned to one boolean, with no source or end. Several fix the Scarlet Woman's new character as the Imp, whatever the Demon was.
- **Random choices standing in for the Storyteller** (AI-BotC's misregistration rate, dwarkeshsp's sampled information).

## Edge cases to check against the pinned text

For the first M1 slice (D14). Each is a question; some are already answered in `language-differences.md` or the inferred English, and will be cited from there when the rules are registered.

**Poisoner**
- When does the poison end: at dusk, at the end of the day, or also when the Poisoner dies or leaves play? (Compare finding poisoner.2.)
- Does a drunk or poisoned Poisoner's choice poison anyone? (poisoner.1)
- Is a former Poisoner still woken after a change of character?
- Must the Poisoner be alive to choose on later nights?
- Can two sources poison one player, and does one ending clear the other?

**Empath**
- Are only living neighbours counted, skipping the dead in both directions?
- Does a neighbour killed earlier the same night count as dead?
- What is the legal range of numbers for a drunk or poisoned Empath?
- Does an Empath killed that night still learn anything?
- With very few players alive, can both neighbours be the same player?

**Drunk**
- Must the Drunk's believed Townsfolk be one not in play?
- Does the Drunk wake at the believed character's place in the night order?
- Does the believed character's passive effect apply?
- What does an information ability that sees the Drunk report: the Drunk, or the believed character?

**Spy**
- Is registration chosen per query, per ability, per night or per game?
- Does a poisoned or drunk Spy still register falsely?
- Does the "&" in the ability line mean good and a Townsfolk or Outsider together, or any of the three? (spy.2)
- Does it apply to the Virgin's check of the nominator?

**Recluse**
- May it register as evil, a Minion or a Demon to every ability, including a Slayer's shot and the Virgin?
- Does a poisoned or drunk Recluse still register falsely?
- Does it register falsely even when dead?
- Can a Recluse become the Demon by any means?

**Virgin**
- Is the ability spent on the first nomination even if it does not trigger, for example when the nominator is not a Townsfolk or the Virgin is poisoned?
- Is the nominator's death an execution, and does it end the day's nominations?
- Does a Drunk, who believes themself a Townsfolk, trigger it?
- Does a Spy registering as a Townsfolk trigger it, and who decides?
- Is the ability restored if the Virgin is revived?

**Scarlet Woman**
- Is the count of five taken before or after the Demon's death, and do Travellers count?
- Does it trigger on any Demon death, or only on execution? Does an Imp killing themself trigger it?
- Does a poisoned or drunk Scarlet Woman trigger it?
- Does she become the dead Demon's character?
- Does a Scarlet Woman who becomes the Demon at night act as the Demon that same night?
