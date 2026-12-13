# Simulated games: how a milestone's status is reviewed

A milestone's status is reviewed by default with a whole game played in the grimoire. One Storyteller agent (Opus) runs the game through the app. Each player is its own agent (Sonnet). Then an independent rules audit reads the log, and a full replay (完整复盘) is written.

This is a review tool, not a source. Nothing here is a rule. The engine and the pinned sources remain the authority, and the briefs only orient the agents. The briefs are the project skills under `.claude/skills/`: `botc-general`, `botc-<script>` (now `botc-trouble-brewing`) and `social-deduction`.

| File | What it is |
| --- | --- |
| `.claude/skills/botc-general/` | The general brief, for any script: `SKILL.md` (game flow, true and false information, strategy for each kind of agent, the simulation's discipline) and `community.md` (community tips, labelled as advice) |
| `.claude/skills/botc-trouble-brewing/` | The Trouble Brewing brief: `SKILL.md` (characters, setup counts, common situations) and `characters.md` (tips for each character), drawn from the pinned sources |
| `.claude/skills/social-deduction/` | Game-agnostic basics: `SKILL.md` (deception, reading information) and `rounds.md` (counting rounds, 轮次, for any number of kills a night) |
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
4. Run the Workflow tool with `scriptPath: tools/simulation/workflow.js` and `args: {dir: <run dir>, general, script, deduction}`, where the three texts come from the skill files (players read no files, so the workflow pushes these texts into every prompt). This prints them as JSON:

   ```sh
   python3 -c 'import json; r=lambda f: open(".claude/skills/"+f).read(); print(json.dumps({"general": r("botc-general/SKILL.md") + r("botc-general/community.md"), "script": r("botc-trouble-brewing/SKILL.md") + r("botc-trouble-brewing/characters.md"), "deduction": r("social-deduction/SKILL.md") + r("social-deduction/rounds.md")}, ensure_ascii=False))'
   ```

5. The replay is written to `<run dir>/replay.md`. The audit comes back in the workflow's result.
