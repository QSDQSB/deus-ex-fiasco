# Phase II integration contract with Phase I

It says what a `SemanticContext` over the real runtime must answer, what the runtime's public surface can answer today, and which concrete additions to Phase I would be needed, so that each can be decided in Phase I's own workflow (a decision, a review) when its turn comes.

Sections 1 to 6 are a proposal. One part of it is built: the context over a Trouble Brewing game, the present only (§7, stage P2.2), and with it the one addition to Phase I it needed, G2 for Trouble Brewing (D-arch-tb-script-table). Nothing else in Phase I was changed, and no other addition is asked for now.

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
| The script and each character's type | A public table | Trouble Brewing's is public since P2.2: `tb::characters()` (D-arch-tb-script-table). Other scripts have none yet | **G2**, closed for Trouble Brewing |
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

## 7. The Trouble Brewing context, present only

Built at stage P2.2: `crates/game-context`, type `TbContext`. This section is its contract; a fixture about a recorded game is worked from this section, the language's specification and the recording, and from nothing else.

**How it is built.** From a game's config, its setup, and the ruleset's view at one state version. Two constructors give it those: one takes a recorded game (config, setup and log, as the Grimoire saves them), replays the log into a private copy of the game, reads that copy and drops it; the other reads a game in progress through a shared reference. Neither appends to a history or answers a decision. Both give the same context for the same history. The context keeps a copy of what it read and no handle on the game: when the game moves on, it is an earlier snapshot.

**When it is refused.** No context is built, and the reasons are given in both languages, when: the config's ruleset is not Trouble Brewing; the log is empty (there is no entry for the present to be the moment after); a player id is not of the form the language can name (`proposition-language.md` §2); the config lists a player or a seat twice; the config and the view do not have the same players; a player's character is not one of the script's Townsfolk, Outsiders, Minions or Demons; or, for a recorded game, the ruleset does not rebuild the log.

**What it answers.**

| Question | Answer |
| --- | --- |
| Snapshot | The state version is the length of the log (D53). The history id is derived here, since the engine gives none (G1): `derived.` and sixteen hexadecimal digits, a digest of the config and the setup. Two games with the same players and setup share it |
| Players | The config's players, with their seats |
| Script | Id `tb`; the characters of `tb::characters()` whose type is Townsfolk, Outsider, Minion or Demon, each with that type. The script's Travellers are not in the vocabulary, so a proposition naming one is refused with `UNKNOWN_CHARACTER` |
| Determinations | None. A proposition on basis `registered` names a determination the vocabulary does not have and is refused with `UNKNOWN_DETERMINATION`; it is never evaluated |
| `now` | The moment after the last entry of the log: entry `stateVersion - 1` |
| `entry` S | S equal to `stateVersion - 1` is the present. S at or above `stateVersion` has not been reached. Any earlier S is history the context does not hold |
| `dawn` N, `dusk` N | History the context does not hold, for every N, including a day or night that has not begun: it does not place the present among days and nights |
| Actual character, actual alignment, actual life at the present | What the view shows for that player: the character and alignment they have now, which is not always the one the setup gave them, and whether they are alive |
| Those three at any other moment | Not held |
| Perceived character | Not held (G6). The view's own note of what a player thinks they are is not read |
| Apparent life | Not held (G7), and not copied from actual life |
| A fact or a group by name | None supplied (G9) |

"Not held" is the context answering `Unavailable`, which the evaluator reports as `UNKNOWN` with `MISSING_FACT` for a fact about a player and `HISTORY_UNAVAILABLE` for a moment. The moment is resolved first (`proposition-language.md` §5.2), so a lookup at an earlier entry, a `dawn` or a `dusk` gives `HISTORY_UNAVAILABLE` alone, whatever fact it asked for, and the fact is not asked; an entry not reached is `UNDEFINED` with `MOMENT_NOT_REACHED`; a fact or group not supplied is `UNKNOWN` with `MISSING_EXTERNAL_FACT` or `MISSING_GROUP` (`proposition-language.md` §5, §6). None of these is ever answered with a value.

`typeOf` on basis `actual` at the present is the script's type of the actual character (`proposition-language.md` §5.3).

**What it adds to no rule.** Every answer above is copied from the config, the view or the ruleset's table. The context computes nothing a rule decides.
