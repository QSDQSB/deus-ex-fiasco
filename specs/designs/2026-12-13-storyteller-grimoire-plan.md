# Storyteller grimoire Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A local `cargo grimoire` that runs one live Trouble Brewing game in the browser, from setup to a win, by clicking.

**Architecture:** Two tracks that run in parallel in separate sessions and meet at a JSON contract. Track E (engine) adds what the page needs to the runtime and the Trouble Brewing ruleset: a restore entry point, a richer view, and the override vocabulary. Track G (grimoire) adds `apps/grimoire`: a standard-library HTTP server holding one `Session`, a static page, and a bilingual catalogue.

**Tech Stack:** Rust 2024 workspace (`no_std` core crates; `serde_json`, `serde-saphyr` already in the workspace), plain HTML/CSS/JavaScript with no build step.

**Spec:** `specs/designs/2026-12-13-storyteller-grimoire.md` (D92). Read it, `CLAUDE.md` and, for Track E, `crates/rulesets/CLAUDE.md` before starting.

## Global Constraints

- Core crates (`crates/*`) stay `no_std`; no `_ =>` arms, `unwrap`, `panic!`, `todo!`; `scripts/check` passes before every commit.
- No new crate dependency. The server uses `std::net::TcpListener`; YAML through `serde-saphyr`, JSON through `serde_json`.
- The server binds `127.0.0.1` only (D49: icons are for the owner's pages only). Default port 7878.
- Every text the page shows is in the catalogue in English and Chinese (D31); the build fails on a missing language.
- The page decides nothing mechanical: options come from pending decisions, state from the engine's view.
- Saved games live in `games/` at the repository root, which is git-ignored.
- Players default to ids `p1`..`pN` with names `"1"`..`"N"`; display names live only in the save file.
- Look: the dashboard's tokens (D39): ground `#131313`, ink `#e6e3dc`, line `#343436`, brass `#c9a86a`; Playfair Display titles, Barlow interface.
- Track E follows the rule process for anything that is a rule (registry entry, fixtures by the `fixture-author` agent, never self-promoted). Track E's PRs are merged by the coordinator; Track G's likewise.

## Review Focus

- Browser reloaded or closed mid-game: the page reloads the full state from `GET /api/state`, losing nothing (Task G2 test).
- The grimoire process killed between an answer and the save: the file on disk is either the old or the new game, never truncated (Task G5 test: write is temp file plus rename).
- An answer sent against a stale state version (two tabs open, or a double click): refused by the engine, page refreshes and shows the refusal (Task G3 test).
- A saved file edited by hand or from an older engine version: restore refuses it with the reason; the file is not modified (Task E1 and G5 tests).
- The engine stops (`Blocked`/Unsupported) with no pending decision: the page shows the stop and its reason prominently, and Go back and Override remain available (Task G3 test).

---

## Track E: engine support (one session, tasks in order)

### Task E1: Restore a session from its log

**Files:**
- Modify: `crates/runtime/src/lib.rs`
- Test: `crates/rulesets/tests/restore.rs` (the runtime cannot depend on the Trouble Brewing ruleset, so the test lives beside it)

**Interfaces:**
- Produces: `Playable::restore(&self, config: GameConfig, setup: Value, log: Value) -> Result<Box<dyn Session>, Vec<Diagnostic>>`, implemented with the kernel's `Game::rebuild` (`crates/engine/src/kernel.rs`), then the session's own `audit()`, so a history whose events the recorded inputs would not reproduce is refused too. `log` is exactly what `Session::log()` returned.

- [ ] **Step 1: Write the failing tests** `restored_game_equals_the_original` (play the five-player example of `examples/` through `create` + `advance`; `restore` from its `log()`; assert equal `view()`, `pending()`, `state_version()`, and `audit()` empty) and `a_tampered_log_is_refused` (change one entry's sequence number; `restore` returns `Err`).
- [ ] **Step 2:** Run `cargo test -p clocktower-runtime restore`; expect both to fail to compile (no `restore`).
- [ ] **Step 3:** Implement `restore` on the trait and for `Typed<R>`.
- [ ] **Step 4:** Run the tests; expect PASS. Run `scripts/check`.
- [ ] **Step 5:** Commit; open a PR early so Track G can use it.

### Task E2: The view carries the board

**Files:**
- Modify: `crates/rulesets/src/tb/vocabulary/common.rs` (`View`, `PlayerView`), `crates/rulesets/src/tb/state.rs`, `crates/rulesets/src/tb.rs` (`view`)
- Test: `crates/rulesets/tests/tb_view.rs`

**Interfaces (the JSON Track G reads; field names are the contract):**
- `View` gains `phase: Phase` (`{"Setup":null}` style is fine; serialised as `{"kind":"Night","number":2}` / `{"kind":"Day","number":1}` / `{"kind":"Setup"}`), `alive: u8`, `votes_needed: u8` (half the alive players rounded up, as `VoteTallied.needed`), `block: Option<{ player, votes }>`, `told: Vec<Told>`.
- `PlayerView` gains `statuses: Vec<Status>`, `Status { kind: StatusKind, by: Option<PlayerId>, character: CharacterId }` where `character` is the causing character (the Poisoner for Poisoned) and `StatusKind` is one of `Poisoned, Protected, RedHerring, Master, AbilitySpent, DeadVoteUsed`; `thinks` keeps the Drunk's belief.
- `Told { recipient: PlayerId, character: CharacterId, phase: Phase, event: <the delivered event's JSON> }`, appended when an information event is delivered (Washerwoman, Librarian, Investigator, Chef, Empath, Fortune Teller, Undertaker, Ravenkeeper, Minion info, Demon info, Spy's Grimoire, told new Demon).
- These are mechanical (no new rule); they cite nothing and change no outcome. Existing fixtures match views as subsets, so they keep passing.
- As built (JSON unchanged from the above): the Rust types are `PhaseView`, `PlayerStatus`, `StatusKind`, `Block`, `Told` (to avoid the kernel's `Status` and the state's `Phase`); `alive`, `votes_needed` and `Block.votes` are `u32`, like `VoteTallied`. `block` is shown by day only and stays on the executed player until dusk. Minion and Demon info give one `Told` per recipient with the recipient's own character; `ScarletWomanShownDemon` gives the new Demon's character; a Drunk's information names the Townsfolk ability it came from (`chef`), not `drunk`.

- [ ] **Step 1: Write failing tests** in `tb_view.rs`, driving the five-player example: after night 1 the poisoned player's `statuses` contains `{kind: Poisoned, by: p4, character: poisoner}`; `phase` is `Night 1` before dawn and `Day 1` after `NominationsOpened`; after a vote on day 2, `block` is the nominee with its votes and `votes_needed` is 2 with 4 alive... (use the example's real numbers); `told` holds the Chef's and Empath's information after night 1 with the recipient.
- [ ] **Step 2:** Run; expect failures.
- [ ] **Step 3:** Add the state the view needs (phase, delivered-information history; protection, Red Herring, master and spent abilities already live in state) and fill the view.
- [ ] **Step 4:** Run the tests and `scripts/check`; expect PASS, all fixtures still passing.
- [ ] **Step 5:** Commit; PR.

### Task E3: The Trouble Brewing override vocabulary (D35, D37, D38, D54)

**Files:**
- Modify: `crates/rulesets/src/tb.rs` (`pub enum Change`, the ruleset's override handling), vocabulary file for overrides (`crates/rulesets/src/tb/vocabulary/override.rs`, re-exported)
- Registry: `specs/ruleset-registry/rules/general/` entry for the override vocabulary (house-rule style, citing D35, D37, D38, D54), status `UNIMPLEMENTED` first
- Fixtures: by the `fixture-author` agent, from the entry and vocabulary only

**Interfaces:**
- `Change` variants (D37's closed set): `SetCharacter { player, character }`, `SetAlignment { player, alignment }`, `SetLife { player, life }`, `SetPoisoned { player, poisoned: bool }`, `SetProtected { player, protected: bool }`. Each becomes the existing events that express it (e.g. `Died`), citing the override entry, as D54 describes. A character outside the script is refused (D84).
- Track G's Override dialog offers exactly these variants; the dialog reads the variant list from a static list in the catalogue keyed by these names.
- As built (D93): the vocabulary is `crates/rulesets/src/tb/vocabulary/overrides.rs` (`override` is a Rust keyword); the rules are GEN-OVERRIDE-ACT and GEN-OVERRIDE-SET-* in `rules/general/storyteller-authority-and-general-principles.yaml` (the tracker accepts only existing topic files). JSON: `{"type":"SetCharacter","player","character","thinks"?}` (`thinks` exactly for the Drunk), `{"type":"SetAlignment","player","alignment":"Good"|"Evil"}`, `{"type":"SetLife","player","life":"Alive"|"Dead"}`, `{"type":"SetPoisoned","player","poisoned"}`, `{"type":"SetProtected","player","protected"}`. An override death is `Died` with its consequences (D93); a character or alignment change is followed by a `ShowChange` delivery decision (answer `{"type":"ChangeShown"}`). `PlayerStatus.character` is now optional: `by` and `character` are `null` for a status set by override. The kernel's `Ruleset::manual_override` returns drafts; fixtures gain an `override` step (`specs/testing-standard.md`).

- [ ] **Step 1:** Write the registry entry and the vocabulary (no logic), per `crates/rulesets/CLAUDE.md` steps 2–3.
- [ ] **Step 2:** Have the `fixture-author` agent write independent fixtures: each variant applied mid-game, its events, the state after, a stale state version refused, an off-script character refused.
- [ ] **Step 3:** Implement; run `scripts/check`; fixtures pass.
- [ ] **Step 4:** Set the entry to `IMPLEMENTED_UNVERIFIED`; commit; PR. Promotion is for a reviewer, not this session.

---

## Track G: the grimoire app (one session, tasks in order)

### Task G1: Server and saving

**Files:**
- Create: `apps/grimoire/Cargo.toml`, `apps/grimoire/src/main.rs` (startup, routing), `apps/grimoire/src/http.rs` (request parsing, responses), `apps/grimoire/src/store.rs` (game files)
- Modify: root `Cargo.toml` (`members` adds `apps/grimoire`), `.cargo/config.toml` (`grimoire = "run --quiet --package clocktower-grimoire --"`), `.gitignore` (`games/`)
- Test: unit tests in `store.rs` and `http.rs`

**Interfaces:**
- Endpoints (JSON in and out):
  - `GET /` and `GET /web/*` static files from `apps/grimoire/web/`; `GET /icons/<id>.webp` from `assets/icons/`.
  - `GET /api/state` → `{ game: string|null, report: Report|null, view, pending, log, notes, names, characters }` (`characters`: every TB character with `en`, `zh`, `team`, `ability_en`, `ability_zh`, read from `specs/sources/script-tool/roles.json` and the zh-wiki page's `link=` name and 角色能力 line).
  - `POST /api/new` `{ players: N, characters: { "p1": "washerwoman", ... }, drunk: [{ player, townsfolk }] }` → state, or the engine's diagnostics.
  - `POST /api/answer` `{ decision, stateVersion, answer }`, `POST /api/branch` `{ stateVersion, to }`, `POST /api/override` `{ stateVersion, reason, replaces: [], change }` → `{ report, ...state }`.
  - `POST /api/notes` `{ notes: [{ id, player, icon, label }] }`, `POST /api/names` `{ "p1": "Ann", ... }`.
  - `GET /api/games` → saved games, newest first; `POST /api/resume` `{ file }`.
- Game file `games/<YYYYMMDD-HHMMSS>.json`: `{ config, setup, log, notes, names }`, written after every accepted act and every notes or names change.

- [ ] **Step 1: Failing tests:** `save_is_atomic` (write via temp file then rename; a leftover temp file never replaces a good file), `request_line_and_json_body_parse`, `unknown_path_is_404`, `bind_address_is_loopback`.
- [ ] **Step 2:** Run `cargo test -p clocktower-grimoire`; expect FAIL.
- [ ] **Step 3:** Implement. Resume uses `Playable::restore` (Task E1); until E1 is merged, keep `resume` returning a clear "not available yet" error and wire it when it lands (merge `origin/main`).
- [ ] **Step 4:** Tests and `scripts/check` pass; `cargo grimoire` prints the URL and opens the browser (`open` on macOS).
- [ ] **Step 5:** Commit.

### Task G2: Catalogue and town square

**Files:**
- Create: `apps/grimoire/web/index.html`, `web/app.js`, `web/board.js` (circle, tokens, statuses, arrows), `web/style.css`, `apps/grimoire/strings.yaml`
- Test: `apps/grimoire/tests/catalogue.rs`

**Interfaces:**
- `strings.yaml`: `prompts.<Type>`, `events.<Type>`, `statuses.<Kind>`, `ui.<key>`, each `{ en, zh }` with `{placeholders}`; every `events.<Type>` also has `channel: public | told | actual` (or a list when one event carries two, e.g. `Executed: [public]`, `Died: [actual]`). Served as JSON at `GET /api/strings`.
- The page renders from `/api/state` only, re-fetching after each act.

- [ ] **Step 1: Failing tests** in `catalogue.rs`: `every_entry_has_en_and_zh`, `every_event_type_has_a_channel`, `every_tb_prompt_and_event_type_has_an_entry` (enumerate the variant names from the `#[serde(tag = "type")]` enums in `crates/rulesets/src/tb/vocabulary/*.rs` by reading the source files).
- [ ] **Step 2:** Run; expect FAIL.
- [ ] **Step 3:** Write the catalogue and the board: the layout of the replay mockup (seat circle, icon, alignment ring, number and name, character name in the current language, shroud and dead-vote token, centre phase / alive / votes needed / block), status tokens with the causing character's icon, language switch.
- [ ] **Step 4:** Tests pass; open the page in the browser with a new 12-player game and compare with the mockup in `target/replay/` (if present) for layout.
- [ ] **Step 5:** Commit.

### Task G3: Answering, stops and the log

**Files:**
- Create: `web/answer.js` (controls per prompt type), `web/log.js` (channels)
- Test: `apps/grimoire/tests/play.rs` (drives the HTTP API in-process)

**Interfaces:**
- One control per prompt type, chosen from the prompt's `type`; unknown types get a raw-JSON answer box. Player options highlight seats; numbers, yes/no, alignments and characters are buttons; structured information is a marked-player + wrong-player + character picker; votes are seat toggles. During a day, a "Claim a Slayer shot" act sends `{ "type": "SlayerShot", player, target }` as the answer to the pending decision.
- Log: newest first, each event in the catalogue's words with its rule ids, a channel mark, filters All / Public / Told (per recipient) / Actual; left branches shown as left.

- [ ] **Step 1: Failing tests** in `play.rs`: `the_example_game_plays_to_a_win_over_http` (replay `examples/tb-five-players-evil-wins.txt` answers through `POST /api/answer`, ending with an outcome), `a_stale_answer_is_refused_and_state_unchanged`, `a_blocked_engine_reports_its_stop_and_go_back_still_works`.
- [ ] **Step 2:** Run; expect FAIL.
- [ ] **Step 3:** Implement the controls, the stop banner, the log.
- [ ] **Step 4:** Tests pass; in the browser, play the five-player example by clicking to its win.
- [ ] **Step 5:** Commit.

### Task G4: Arrows, notes, names, go back, override, resume

**Files:**
- Modify: `web/board.js`, `web/app.js`; create `web/notes.js`
- Test: extend `apps/grimoire/tests/play.rs`

**Interfaces:**
- Arrows from committed events' chooser and target fields (`PoisonerChose`, `MonkChose`, `ImpAttacked`, `FortuneTellerChose` ×2, `SlayerChose`, `SlayerClaimWithoutAbility`, `Nominated`, Ravenkeeper and Butler choices); animated on arrival, faint until the phase ends; hover preview while choosing.
- Notes: dashed ring and pencil mark, icon and label chosen by the owner, draggable between seats, saved via `POST /api/notes`.
- Go back: lists earlier resting points; `POST /api/branch`.
- Override: dialog with a required reason offering the `Change` variants of Task E3; disabled with an explanation until E3 is merged.
- Resume: on start, offer the newest unfinished game (`GET /api/games`, `POST /api/resume`).

- [ ] **Step 1: Failing tests:** `notes_survive_a_restart` (save, restore, notes equal), `go_back_then_reanswer_keeps_the_left_branch_in_the_log`, `resume_rebuilds_the_same_state` (after E1).
- [ ] **Step 2:** Run; expect FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Tests and `scripts/check` pass; in the browser: play a night, go back one step, re-answer, add a note, restart `cargo grimoire`, resume, see the same board and note.
- [ ] **Step 5:** Commit; PR.

## After both tracks

The coordinator merges, then runs a full 12-player game in the grimoire (the simulated game's answers can be replayed through `POST /api/answer`) and has an independent reviewer check the screens and log channels against the design.
