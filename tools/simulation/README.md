# Simulated games: how a milestone's status is reviewed

A milestone's status is reviewed by default with a whole game played in the grimoire. One Storyteller agent (Opus) runs the game through the app. Each player is its own agent (Sonnet). Then an independent rules audit reads the log, and a full replay (完整复盘) is written.

## Two kinds of simulation

1. **The LLM game** (this directory): agents play the characters, a Storyteller agent runs the grimoire, stage by stage, and an audit and a replay follow. Slow, and close to a real table.
2. **The deterministic random game**, `cargo randsim --seed S --games G [--players N] [--verbose]` (`apps/randsim`): no LLM; a seeded setup and near-random legal answers to every decision, through the same runtime boundary. Runs instantly, so many seeds can stress the engine. It prints one line per game and a summary of wins, engine stops and refused answers, each with an example seed; `--seed S --games 1 --verbose` prints that game's log to reproduce a stop. Its answers are in `apps/randsim/src/policy.rs`, one function per prompt, to be refined.

Either way, the engine is the authority, and a stop is a finding about the engine, not something the simulator works around.

## The LLM game

This is a review tool, not a source. Nothing here is a rule. The engine and the pinned sources remain the authority, and the briefs only orient the agents. The briefs are the project skills under `.claude/skills/`: `botc-general`, `botc-<script>` (now `botc-trouble-brewing`) and `social-deduction`.

| File | What it is |
| --- | --- |
| `.claude/skills/botc-general/SKILL.md` | The general brief, for any script: rule details that are easy to get wrong, how information is distorted, non-obvious tactics, and the simulation's discipline |
| `.claude/skills/botc-trouble-brewing/` | The Trouble Brewing brief: `SKILL.md` (characters, setup counts, typical situations) and `characters.md` (Storyteller rulings and non-obvious notes per character), drawn from the pinned sources |
| `.claude/skills/social-deduction/SKILL.md` | Game-agnostic vocabulary, non-obvious techniques, and counting rounds (轮次) for any number of kills a night |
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
   python3 -c 'import json; r=lambda f: open(".claude/skills/"+f).read(); print(json.dumps({"general": r("botc-general/SKILL.md"), "script": r("botc-trouble-brewing/SKILL.md") + r("botc-trouble-brewing/characters.md"), "deduction": r("social-deduction/SKILL.md")}, ensure_ascii=False))'
   ```

5. The replay is written to `<run dir>/replay.md`. The audit comes back in the workflow's result.
