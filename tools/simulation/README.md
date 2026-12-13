# Simulated games: how a milestone's status is reviewed

A milestone's status is reviewed by default with a whole game played in the grimoire. One Storyteller agent (Opus) runs the game through the app. Each player is its own agent (Sonnet). Then an independent rules audit reads the log, and a full replay (完整复盘) is written.

This is a review tool, not a source. Nothing here is a rule. The engine and the pinned sources remain the authority, and the briefs only orient the agents.

| File | What it is |
| --- | --- |
| `general.md` | The general brief, for any script: game flow, true and false information, strategy for each kind of agent, and the simulation's discipline |
| `trouble-brewing.md` | The Trouble Brewing brief: the characters, setup counts, and tips for each character, drawn from the pinned sources |
| `st.py` | The Storyteller's helper over the grimoire API (`status`, `answer`, `override`, `branch`, `grimoire`, `deliver`) |
| `workflow.js` | The Workflow script that plays the game and then writes the audit and the replay |

## Discipline

- **Point-in-time.** Players run no commands and read no files. Each player's prompt holds only what it has been told up to that moment: the public record plus its private information. The orchestrator takes these from the engine with `st.py deliver`, so no player can look ahead.
- **Private talk.** Each day begins with whispers, at most two per player, and replies. The table sees who talked with whom, but not what was said. Players lie, tell the truth or hide their identity as their character would.
- **The Storyteller never invents a player's choice.** What a player has been told cannot be taken back, so the Storyteller avoids Go back once information has been delivered.

## Running one

1. Start the grimoire with `cargo grimoire`.
2. Make a run directory outside the repository and write `setup.json` in it, e.g. `{"characters": {"p1": "librarian", …}, "drunk": [{"player": "p5", "townsfolk": "empath"}]}`.
3. Run `SIM_DIR=<run dir> python3 tools/simulation/st.py new`.
4. Run the Workflow tool with `scriptPath: tools/simulation/workflow.js` and `args: {dir: <run dir>, general: <general.md text>, script: <the script's brief text>}`.
5. The replay is written to `<run dir>/replay.md`. The audit comes back in the workflow's result.
