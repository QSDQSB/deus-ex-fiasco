# The Storyteller grimoire (Trouble Brewing)

Design, 2026-12-13. The owner brought the Storyteller interface (roadmap stage `UI`, D41) forward, ahead of the M2 character batches, for Trouble Brewing only. The layout was chosen from a throwaway replay mockup of a simulated 12-player game (`target/replay/`, not committed).

## Intent

The owner runs in-person Trouble Brewing games. Today the engine is driven by typing JSON into `cargo play`, which is too slow and too error-prone at a table where players are waiting. The grimoire is a screen the owner uses during a live game: it shows the actual state of every player, asks each decision the engine needs, takes the answer by a click, and keeps a record that cannot be lost.

Success: the owner runs a whole real Trouble Brewing game from the grimoire without touching a terminal after starting it, and without the engine ever being bypassed.

## Goals

- Run one live Trouble Brewing game on the owner's laptop, from setup to a win, entirely by clicking.
- Show the actual state at a glance: who is what, alignment, alive or dead, every status, and what each player has been told.
- Answer every engine decision on screen, offering only what the engine offers.
- Never lose a game: every accepted answer is on disk at once, and a restarted grimoire resumes exactly where it was.
- English and Chinese for every text (D31), switchable at any time.

## Non-goals (for now)

- A public screen for players, a vote timer, phones and tablets.
- Scripts other than Trouble Brewing (the code should not assume Trouble Brewing beyond what the engine reports, but nothing is built for other scripts).
- Several games at once, networked play, accounts.
- Any game logic in the interface.

## Anti-goals (a failure even if it works)

- The interface decides, filters or infers a mechanical outcome. Every option comes from a pending decision; every state shown comes from the engine. If the interface and the engine could disagree, the design is wrong.
- A note or a drag silently changes the game. Only an answer, a "go back", or an explicit override with a reason changes it.
- Anything shown to the owner here is published: the character icons may appear only on pages the owner alone sees (D49). The grimoire is served on `127.0.0.1` only.
- A crash loses answers already given at the table.

## Constraints

- The core crates stay `no_std` and gain no dependency on the interface (CLAUDE.md, architecture §2). The interface talks to the engine only through `crates/runtime` (`Playable`, `Session`), as `cargo play` does.
- No new dependency for what the standard library does in a few lines; the page is plain HTML, CSS and JavaScript with no build step.
- Look: the dashboard's design language (D39): near-black ground, brass accent, Playfair Display titles, Barlow interface text. The clock emblem is the logo. Redesigned 2026-12-13 at the owner's request for an immersive Gothic atmosphere (the owner chose "moonlit square" over a clock-face dial): the square sits in a night sky with a moon, drifting fog and a silhouette of roofs and a clocktower, all CSS and inline SVG; on a day phase the sky turns a dim dusk and the moon a low sun. Tokens are parchment discs, each with a brass seat-number plaque. The palette stays dim for a dark room, and brass is still the one accent. Nothing is copied from clocktower.online or the publisher beyond the character icons of D49; the town-square arrangement (a circle of tokens with reminders) is the genre's common layout. Second pass (2026-12-14), after the owner compared it with a reference app and asked for its principles rather than its look: the board fills the window over an original painted ink-wash town (`web/town.svg`, a darker night variant by filter and lit windows from `web/town-lights.svg`); tokens are printed-looking parchment with an original ornamental rim (`web/token-rim.svg`) and the name in a brush script, black with a white halo; tools float as a header card (top left), side tabs (Log, Menu) and a foldable decision card (bottom right). Cool ground, warm tokens; one colour per meaning: blue first night, red other nights, grey not now, purple reminders, magenta whose turn it is, brass the one accent for actions.
- Every text the grimoire shows exists in English and Chinese in one catalogue, keyed by id; a missing language fails the build (D31).

## Approaches considered

- **A. A local program serves the page (chosen by the owner).** A new `apps/grimoire` binary, run as `cargo grimoire`, holds one engine session, serves the page on `127.0.0.1`, and writes the game to disk after every accepted act. Least new machinery; the only option where a crash cannot lose a game.
- B. The engine compiled to WebAssembly, run inside the page. No program alongside, but needs a WebAssembly toolchain not installed here, saves to browser storage (easier to lose), and is harder to debug when the engine stops.
- C. A packaged desktop app (Tauri or similar). Most app-like, but a large framework and build pipeline for a tool one person runs. Dropped.

## The design

### Screen

```
┌ logo  Clocktower · Night 2 ─────────────────────────── [Go back] [Override] [中文] ┐
│                                                     │ Now                          │
│            (1)        (2)[Poisoner·中毒]             │ Player 4 (Imp) kills…        │
│   (12)[Monk·Safe] ◄───────────────── (4)            │ (choose on the circle)       │
│                 Night 2 · 11 alive · 6 to execute   │ [Confirm]                    │
│   (11)                                (5)           │ ─ Log ─────────────────────  │
│            (9)[Drunk·thinks Ravenkeeper]            │ Monk protects 12 …           │
└─────────────────────────────────────────────────────┴──────────────────────────────┘
```

- **Town square.** One token per seat, clockwise in seat order, sized to fill a circle or an oval (Menu, Layout; a phone gets a tall oval): the character icon (D49), a faint alignment halo, the seat plaque below (and name, once set), the character name in the current language. Each token carries a blue badge with its place in the first night's order and a red one for the other nights, numbered among the characters in play from the places the engine's view gives (`first_night`, `other_nights`, as the character the player wakes as); a badge is grey when it does not apply now (the player is dead, or that night order is not tonight's). At night the seat whose turn the pending decision is gets a magenta ring and moonlight, the others step back a little, and the decision card shows tonight's order as a strip (done, current, ahead). Dead players: a black ribbon over the token; an unspent dead vote is a ballot-box mark by the plaque. The centre shows the player on the block and the winner. The header card shows the script, the characters in play by type, alive / players, how many can vote (the living, plus the dead whose vote token is unspent; shown only when the view lists every player's statuses) and votes needed to execute. Below 700 px wide the header, the board and the decision stack and the page scrolls.
- **Now (right, top).** The pending decision, in words from the catalogue, with what kind of act it is (Storyteller decides, a player acts, confirm it was shown, phase). When several decisions are pending, they are listed and one is chosen.
- **Log (right, below).** What each answer caused, newest first, in words, each event with its rule ids in small type (every outcome is traceable). Left branches (after a "go back") are visible, marked as left. Every entry belongs to one of three channels (owner), each with its own mark and colour, and the log can show all of them or any one:
  - **Public info 公开信息**: what the whole table saw or heard: announcements at dawn (a death, nobody died), nominations, votes and their count, executions and their announcement, a public Slayer shot and its result, the win.
  - **Player-received info 玩家所获信息**: what one player was told or shown, naming that player: the Washerwoman's, Librarian's, Investigator's, Chef's, Empath's, Fortune Teller's, Undertaker's and Ravenkeeper's information, Minion and Demon info and bluffs, the Spy's Grimoire, being told one is now the Imp. Shown with the recipient's token, and filterable per player ("everything player 7 has been told"). False information given to a drunk or poisoned player appears here as what they were told; the actual channel shows why it was false.
  - **Actual info 实际信息**: the ground truth only the Storyteller knows: real deaths, poisoning and its end, protection, night choices, registrations of the Spy and Recluse, drunkenness, a change of character or alignment, the Red Herring.

  The channel of each event type is recorded in the catalogue next to its wording; a test fails the build if an engine event type has no channel. This keeps apart what CLAUDE.md requires kept apart: information generated versus delivered, actually dead versus announced. Where one engine event carries more than one channel (an execution is public, the death it causes actual), the catalogue says so per event, never by the page guessing.
- **Language switch** changes every text at once, including character names.

### Answering

- Each prompt is answered by the control that fits its option list, and only offered options are clickable; the engine still validates every answer and its refusal is shown in both languages.
  - Player options: the offered tokens are highlighted on the circle; clicking selects (two for the Fortune Teller), then Confirm.
  - Numbers, yes/no, alignments, characters, and structured information (Washerwoman, Librarian, Investigator: marked player plus wrong player plus character): buttons and pickers in the Now panel.
  - Votes: the tokens of players who may vote are highlighted; the owner clicks the raised hands, then Confirm. A dead voter's token use is shown.
  - Phase steps and delivery confirmations: one button ("Close eyes", "Shown", "Open nominations", "Close nominations").
  - Nominations come from the NominationsOpen decision's own nominator and nominee lists.
  - A Slayer shot has no prompt of its own (`SlayerAnswer::SlayerShot`; D77, D81: anyone may claim one at any time of day, answering whichever day decision is pending). During a day the page always offers a "Claim a Slayer shot" act (shooter, target: any players) and sends it as the answer to the pending decision; the engine accepts or refuses it, and a refusal is shown with its reason. The page holds no rule about when a shot is allowed.
- The interface holds no rule of its own: what a prompt offers is exactly what it shows. For prompts whose shape is not yet known to the interface, it shows the prompt and a raw JSON answer box as a fallback, so the engine is never blocked by the interface.

### Arrows for targeted abilities (owner; replaced by reminder tokens, D103)

*Superseded by D103:* the owner found the lines uninformative, so the page draws no arrows. Each committed choice of the phase is a reminder token on its target, carrying the actor's character icon (Attacked, Chosen, Shot at, Nominated; the nominator shows Has nominated). A choice whose effect already shows as a status caused by the same player (Poisoned, Safe, Master) is not repeated. Information given is placed where a Storyteller would place it: for one-of-two information (Washerwoman, Librarian, Investigator) the shown character's reminder goes on the marked player and Wrong on the other, both with the informer's icon; the Demon's bluffs are three character tokens on the Demon; a number or yes / no is a large value on the recipient's token. Reminders fan out on the side of the seat facing the centre; brass rings mark the actual state, blue rings information given, grey rings choices, and dashed rings the owner's notes. When the square is too small for captions, the discs stand alone and their words show on hover.

The original call: when a player's ability targets players (Poisoner, Monk, Imp, Fortune Teller's two, Slayer, Ravenkeeper, Butler's master) or a nomination is made, an animated arrow is drawn from the actor's token to each target. While choosing, hovering a highlighted token previews the arrow; on Confirm it animates fully. A night's arrows stay faintly visible until dawn, a day's until dusk, so the owner can see who acted on whom. Arrows are drawn from the committed events (the chooser and target fields), never from the interface's own idea of who acted.

### Status tokens 状态 (owner)

Small round tokens beside a player, each carrying the icon of the character whose ability or rule caused it and a short label:

- **Engine tokens**, placed and cleared only from the engine's report: Poisoned (the Poisoner's icon; for another script, the causing character's), Safe (Monk), Red Herring (Fortune Teller), Thinks-they-are (Drunk, with the believed Townsfolk), Master (Butler), Ability spent (Slayer, Virgin), On the block, the dead vote, and information given (the informer's icon with what was shown, e.g. Empath "1", Fortune Teller "Yes: 2, 10"; kept on the night it was given).
- **The owner's notes**, shown as tokens too: the owner picks a character icon and types a short label and drops it on a player; notes have a dashed ring and a pencil mark so they never look like engine tokens, can be moved or removed at any time, are ignored by the engine, and are saved in the game file.

**Where the board's state comes from.** The phase, the alive count, the votes needed (half the alive players, rounded up, as `VoteTallied.needed` already computes) and who is on the block with how many votes are part of the engine's view, not computed by the page. Information tokens come from a history of delivered information that the state keeps for the view.

**Where engine tokens come from.** Today the engine's ground-truth view (`View`, `crates/rulesets/src/tb/vocabulary/common.rs`) carries each player's character, perceived character, alignment, life and poisoner only; it lacks the Monk's protection, the Red Herring, the Butler's master, spent abilities, the dead vote and information given. The grimoire must not rebuild these by re-reading events in JavaScript, which would duplicate rules and can drift. Instead the ruleset's view gains a list of statuses per player, each with a kind, the player and character that caused it, and its detail, derived from the state the engine already keeps. This is a change to the Trouble Brewing vocabulary and the ruleset; it is mechanical (no new rule) and is tested like any other view field. `Ruleset::view` receives only the state, so the state gains what the view needs (the phase, the delivered-information history, the vote threshold and the block); these are mechanical additions, not new rules. The arrows and the log channels are drawn from committed events, which the page receives in each report; that is reading the record, not re-deriving state.

### Setup

Players are numbered by default: a game of N players has seats 1 to N, named "1" to "N" (owner). Names can be added or changed later from the seat's menu; a name is display only (the player id never changes). The setup screen:

1. Choose the number of players (5 to 15, per the setup rules the engine enforces).
2. Give each seat a character from the Trouble Brewing list (the owner draws physical tokens from the bag and types in what was drawn), and the Drunk the Townsfolk they think they are.
3. Start. The engine checks the setup (type counts, D75; duplicates, D85; the script, D84; the Baron's change) and refuses an illegal one with its reason in both languages. Setup questions the engine asks itself (the Red Herring) then come as ordinary decisions.

### Mistakes and overrides

- **Go back** (D40, D53): returns to the previous point where the game rested; the owner re-answers from there. The branch left behind stays in the log, marked as left, and in the file. A list lets the owner go back further, to any earlier resting point.
- **When the engine stops.** The engine still stops (`Step::Unsupported`) in situations no rule covers (about 20 sites in `crates/rulesets/src/tb.rs`). The page shows the stop prominently with its reason in both languages. D35 (the owner) says that past a gap the Storyteller continues with overrides; so the override must work before the first live game.
- **Override** (D35, D37, D38, D54): an explicit change to the actual state with a required reason, shown in the log (actual channel) as the owner's. Trouble Brewing has no override vocabulary yet (`pub enum Change {}` in `crates/rulesets/src/tb.rs`; D54 assigned it to M1b and it was not built). Building it is part of this work: the vocabulary of D37 (a player's character, alignment, life or death, and reminders: poisoned, protected, and the like), with its registry entry and tests, turning each change into events that cite the override. The page's Override dialog offers exactly those changes.

### Saving and resuming

- One file per game under `games/` in the repository folder (ignored by git; the icons and contents are private, D6, D49), named by start time: the game config, the setup, the full engine log (`Session::log`), and the owner's notes and names.
- Written after every accepted act (answer, go back, override, note change), by writing a temporary file and renaming it over the old one, so a crash mid-write cannot corrupt the game.
- On start, `cargo grimoire` offers to resume the most recent unfinished game or start a new one. Resuming rebuilds the session from the saved log. The runtime has no entry point for this today (`Playable::create` only); it gains one that calls the kernel's existing `Game::rebuild` (`crates/engine/src/kernel.rs`), followed by `Session::audit`; a file that fails to rebuild or audit is refused with the reason, never patched.

### Program shape

- `apps/grimoire`: a small HTTP server on the standard library (`std::net::TcpListener`), bound to `127.0.0.1` on a fixed port, opening the browser at start. Endpoints: the page and its assets (including `assets/icons/`), the current report and view, submit an answer, go back, notes and names, list and load saved games.
- The page: static HTML, CSS and JavaScript in `apps/grimoire/web/`, served from disk; no framework, no build step.
- The catalogue: `apps/grimoire/web/strings.yaml` (or one file per language section) holding, for every prompt type, event type, status kind, control and message, an English and a Chinese text with placeholders; a test fails the build on a missing language or an engine prompt or event type with no entry. Character names come from the pinned sources (English from `script-tool/roles.json`, Chinese from the zh-wiki page link), not typed by hand.

## Decided by the owner

- Bring the interface forward for Trouble Brewing now.
- Layout: town square left, current decision and log right (from the replay mockup).
- Approach A: a local program serves the page.
- Animated arrows for targeted abilities (replaced by reminder tokens, D103).
- Status tokens 状态, with the icon of the causing character.
- Engine tokens and the owner's notes, kept separate; notes shown as tokens.
- Players numbered by default; names later.
- The log separates public info, player-received info and actual info.

## Calls made in this design (the owner may change any)

- Notes have a dashed ring and pencil mark; they are saved but never sent to the engine.
- Go back to any earlier resting point; Override disabled until Trouble Brewing has an override vocabulary.
- Statuses come from an extended engine view, not from the page re-reading events.
- One file per game under `games/`, written atomically after every act; resume offered at start.
- Fixed local port; served on `127.0.0.1` only.
- A raw-JSON fallback for any prompt the page does not yet know how to draw.
- Out of scope: public screen, timer, phones, other scripts.
- The override vocabulary is built in this work, not deferred (D35 requires it past a gap).
- The Slayer shot is an always-available day act the engine validates.
- False information is not flagged as false: the actual channel shows the poisoning or drunkenness beside what was told. A computed "true answer" (which, with the Spy or Recluse, depends on registration choices) is later work.
- The view gains the phase, votes needed, the block and delivered-information history.

## Left to the builder

- The exact port, file naming, and JSON shapes of the endpoints.
- Visual details within D39: sizes, the arrow's curve and animation, token placement around a seat.
- The order of building (a sensible order: resume entry point and saving; server and static page showing the view; answering controls; status tokens with the view change; arrows; notes and names; Chinese catalogue complete).
- How the page polls or is pushed the new report after an act (one request per act returning the new report is enough).
