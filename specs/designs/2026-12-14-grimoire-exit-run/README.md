# The grimoire's exit run, 2026-12-14

Evidence for roadmap stage UI. One whole 8-player Trouble Brewing game was played in the grimoire by clicking (Playwright, Chromium, one page left open throughout): setup, three nights and days, a restart of the grimoire mid-night, an engine stop, an override from the stop, a go back, both languages, and a good win. `run.js` replays it against a running `target/debug/grimoire`. The pull request that added this folder reports what worked, what was fixed and what still blocks the exit.

Seats: 1 Washerwoman, 2 Empath, 3 Fortune Teller, 4 Slayer, 5 Monk, 6 Drunk (thinks Chef), 7 Scarlet Woman, 8 Imp.

| Screenshot | What it shows |
| --- | --- |
| `01-setup.jpg` | The setup sheet with the characters drawn |
| `03-show-minion-info.jpg` | Show to player for the Minion info, offered before "Shown" is confirmed |
| `05-ft-choose.jpg` | Night 1: the Fortune Teller's two choices on the board |
| `08-reloaded-after-restart.jpg` | The grimoire restarted with the page open: the game reloaded from its file, the click not resent |
| `09-engine-stopped.jpg`, `10-engine-stopped-zh.jpg` | The stop at GEN-EXEC-THRESHOLD-CHANGES-MID-DAY, in each language |
| `12-after-override.jpg` | An override from the stop is accepted, and the engine stops again on the same check |
| `13-go-back-dialog.jpg`, `14-after-go-back.jpg` | Go back to before the Slayer's shot; the resting points are listed under the phase they rested in |
| `16-show-you-are-the-imp.jpg` | The Scarlet Woman shown that she is the Imp |
| `19-good-wins-zh.jpg`, `20-log-zh.jpg`, `22-good-wins-en.jpg` | The win and the log, in each language |
| `23-phone.jpg` | The final board on a phone in portrait (390 px wide) |
