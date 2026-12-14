# Phase II integration contract with Phase I

A proposal. Nothing in this file is built, and nothing in Phase I was changed for it. It says what a `SemanticContext` over the real runtime must answer, what the runtime's public surface can answer today, and which concrete additions to Phase I would be needed, so that each can be decided in Phase I's own workflow (a decision, a review) when its turn comes. No addition is asked for now.

The contract is the trait `SemanticContext` (`crates/propositions/src/context.rs`, `proposition-language.md` §8). An adapter implements it for one snapshot of one game. It lives in its own crate, depends on `clocktower-propositions` and on the runtime, and is depended on by neither.

## 1. The rules an adapter keeps

1. **Read-only.** It holds a game by shared reference or a copy of its log. It calls nothing that appends to the log.
2. **One snapshot.** It is built for one state version of one history and answers for that snapshot's branch only. A later act on the game is a later snapshot and a new context.
3. **It says what it does not hold.** A fact it cannot answer is `Unavailable`, never a default. The absence of a recorded event is not a fact.
4. **It does not decide.** A registration that is pending is `Pending` with the options the engine offers; one the engine has not asked is `Unavailable`; one the ability use never concerned is `NotApplicable`. It never answers with the actual value in place of a registration nobody made (D65, D76).
5. **It adds no rule.** Every answer is read from the view, the log or the ruleset's public tables. An adapter that needs to compute a rule outcome is asking for something the ruleset should expose.

## 2. What each question needs, and what exists

| Question | Needs | Phase I today | Gap |
| --- | --- | --- | --- |
| Which snapshot | A history id and the state version | State version exists (D53). `GameConfig` has no history id | **G1** |
| Players and seats | `Player { id, seat, name }` | In `GameConfig` | None |
| The script and each character's type | A public table | The Trouble Brewing table is private to the ruleset | **G2** |
| Which entry is `dawn` N, `dusk` N | To recognise the entry at which a day or a night began | The entries exist as the ruleset's own events in the log | **G3** |
| Whether an entry is on this branch | The active path at this state version | The kernel knows (`active`); the runtime's session does not expose it | **G4** |
| A player's actual character, alignment and life, now | The ground-truth view | `view()` | None for `now` |
| The same at an earlier entry | The state after that entry | Not exposed. It is the fold of the log up to that entry, which replay can produce | **G5** |
| What a player thinks they are | Perceived character, as of what they have been told | The view holds it only when it differs, and a change not yet told is private state | **G6** |
| Whether a player appears alive | Apparent life | Not modelled; only the announcement events exist | **G7** |
| What a player registers as for a determination | Registrations keyed by ability use, with their status | Private, per night, cleared at dusk; no id for an ability use | **G8** |
| Determinations and their labels | A list of the ability uses that asked a registration | None | **G8** |
| External facts and groups | Storyteller input with provenance and a time | Not Phase I's. A store beside the game | **G9** |

## 3. The gaps as concrete requirements

Each is the smallest thing that would close the gap. None is requested in this milestone.

- **G1, a history id.** A stable id for one game's log, set at creation and never reused, so that a result can say which history it is about. Until it exists an adapter derives one outside the kernel (for example from a digest of the config and the first entries) and says that it did.
- **G2, public script metadata.** The script's id and its characters with their types, readable without the ruleset's state. Every script will need it. The owner's choice, 2026-12-14: each ruleset exposes its own table through a small read-only function, starting with Trouble Brewing at stage P2.2; the generic runtime boundary is not widened for it. Travellers and Fabled need the type list to grow first (`proposition-language.md` §2).
- **G3, phase marks.** A ruleset-independent way to say "this entry began day N" or "night N": a small function from a log entry to an optional mark, provided by each ruleset. The adapter must not parse a ruleset's event names.
- **G4, the active path.** Read access from the runtime to which entries are on the active branch at a state version.
- **G5, the view at an entry.** A way to get the ruleset's view after entry S of the active branch, by replaying to S. Where S falls inside a resolution the game never rested in, the adapter answers `Unavailable` unless the ruleset says the view there is meaningful.
- **G6, perceived character as told.** The view to carry what each player has actually been told they are, separate from changes generated and not yet delivered. This is the "information generated and information delivered" distinction of `CLAUDE.md`, which Phase I has scheduled with delivery itself.
- **G7, apparent life.** Whatever Phase I models when a script makes death and apparent death differ. Until then an adapter answers `Unavailable` for apparent life; it does not copy actual life.
- **G8, registrations with an identity.** A stable id per ability use, a label for it, and for each player and aspect whether it was answered (with the value), is pending (with the options), or was not asked. Registrations kept past dusk, or readable from the log, so that an earlier one can still be asked about. One value per player per ability use is assumed; an ability that registers one player differently within one use would need a finer key.
- **G9, an external fact store.** Outside Phase I: named truth values and player groups the Storyteller supplies, each with who supplied it and at which state version. Version 0.1 of the language has no time on a fact (`status.md`).

## 4. Shared types

Phase II defines `CharacterId`, `CharacterType` and `Alignment` for itself. If Phase I later moves a character id or an alignment into `crates/domain` for its own reasons, Phase II should use those; it does not ask for the move. Converting between a ruleset's ids and the language's is the adapter's job and is a plain mapping of names.

A registration that is not a value of one of the language's sorts (a player registering as "not a Minion", say, without registering as a particular type) has no answer in version 0.1: the adapter answers `Unavailable` for the type and the gap is recorded, not approximated.

## 5. Staleness

An evaluation names the snapshot it is about. If its verdict is shown to a Storyteller who then answers an adjudication, the answer is an ordinary Phase I input carrying a state version, and the kernel's own check refuses it if the game has moved on (D53). Phase II adds no second mechanism, and never submits an input itself.

## 6. Order of work

A thin adapter for Trouble Brewing can start with G2 (public script table) and the present view only: `now`, actual character, alignment and life. Everything else it answers `Unavailable` or `NotReached`, which the evaluator already reports honestly. G3 to G5 open history; G6 to G8 follow Phase I's own schedule for delivery and for other scripts. `roadmap.md` places these.
