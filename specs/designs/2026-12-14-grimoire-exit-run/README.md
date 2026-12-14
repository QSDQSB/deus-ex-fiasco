# The grimoire's exit run, 2026-12-14

Evidence for roadmap stage UI. One whole 8-player Trouble Brewing game is played in the grimoire by clicking, with Playwright and Chromium, keeping one page open throughout. The run covers:

- setup and four nights and days;
- a restart of the grimoire mid-night;
- a mid-day death after a vote, which no longer stops the engine (D-rule-threshold-counted-at-tally, #121);
- an engine stop forced by an override, and a second override past it;
- a go back;
- both languages;
- a good win.

`run.js` replays it against a running `target/debug/grimoire`. Pull request #120 reports what worked, what was fixed and what was found.

Seats: 1 Washerwoman, 2 Empath, 3 Fortune Teller, 4 Slayer, 5 Monk, 6 Drunk (thinks Chef), 7 Scarlet Woman, 8 Imp.

**The forced gap.** I found no engine stop that a normal game of Trouble Brewing reaches with the current engine. Reading each remaining `Step::Unsupported` site in `crates/rulesets/src/tb.rs`, each one needs a state that only an override, a malformed record or an impossible table size creates. So the run forces one:

1. On day 2, an override makes the Drunk (Player 6) a second Imp.
2. On night 3, the engine stops at TB-IMP-CHOICE ("A second alive Imp at night is not implemented. Storyteller, decide.").
3. The Storyteller rules that one Imp acts tonight: the Imp who has already chosen keeps the role, and the other goes back to what they were. A second override records the ruling, and the game goes on.

| Screenshot | What it shows |
| --- | --- |
| `01-setup.jpg` | The setup sheet with the characters drawn |
| `03-show-minion-info.jpg` | Show to player for the Minion info, offered before "Shown" is confirmed |
| `05-ft-choose.jpg` | Night 1: the Fortune Teller's two choices on the board |
| `08-reloaded-after-restart.jpg` | The grimoire was restarted with the page open: the game reloaded from its file, and the click was not resent |
| `09-mid-day-death-no-stop.jpg` | Day 2: the Slayer killed the Imp after a vote, the Scarlet Woman became the Imp, and the day goes on |
| `10-override-dialog.jpg`, `11-show-change.jpg` | The override that makes a second Imp, and Show to player for the changed character |
| `12-go-back-dialog.jpg` | Go back, with the resting points under the phase they rested in |
| `14-engine-stopped.jpg`, `15-engine-stopped-zh.jpg` | The stop at TB-IMP-CHOICE, in each language |
| `16-after-override.jpg` | Past the gap: the ruling's override is accepted and the night goes on |
| `17-day-zh.jpg` | The next day, in Chinese |
| `19-good-wins-zh.jpg`, `20-log-zh.jpg`, `22-good-wins-en.jpg` | The win and the log, in each language |
| `23-phone.jpg` | The final board on a phone in portrait (390 px wide) |
