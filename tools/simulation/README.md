# Simulated games: how a milestone's status is reviewed

A milestone's status is reviewed by default with a whole game played in the grimoire. One Storyteller agent (Opus) runs the game through the app. Each player is its own agent (Sonnet). Then an independent rules audit reads the log, and a full replay (完整复盘) is written.

## Two kinds of simulation

1. **The LLM game** (this directory): agents play the characters, a Storyteller agent runs the grimoire, stage by stage, and an audit and a replay follow. Slow, and close to a real table.
2. **The deterministic random game**, `cargo randsim --seed S --games G [--players N] [--verbose]` (`apps/randsim`): no LLM; a seeded setup and near-random legal answers to every decision, through the same runtime boundary. Runs instantly, so many seeds can stress the engine. It prints one line per game and a summary of wins, engine stops and refused answers, each with an example seed; `--seed S --games 1 --verbose` prints that game's log to reproduce a stop. Its answers are in `apps/randsim/src/policy.rs`, one function per prompt, to be refined.

Either way, the engine is the authority, and a stop is a finding about the engine, not something the simulator works around.

## The LLM game

This is a review tool, not a source. Nothing here is a rule. The engine and the pinned sources remain the authority, and the briefs only orient the agents.

Each seat is a bare player agent (Sonnet); a deterministic driver in `st.py` does every clerical step; an Opus Storyteller is called once a night, and otherwise only when the driver stops for judgement. The briefs are the project skills under `.claude/skills/`: `botc-general`, `botc-<script>` (now `botc-trouble-brewing`) and `social-deduction`.

| File | What it is |
| --- | --- |
| `.claude/skills/botc-general/SKILL.md` | The general brief, for any script: rule details that are easy to get wrong, how information is distorted, non-obvious tactics, and the simulation's discipline |
| `.claude/skills/botc-trouble-brewing/` | The Trouble Brewing brief: `SKILL.md` (characters, setup counts, typical situations) and `characters.md` (Storyteller rulings and non-obvious notes per character), drawn from the pinned sources |
| `.claude/skills/social-deduction/SKILL.md` | Game-agnostic vocabulary, non-obvious techniques, and counting rounds (轮次) for any number of kills a night |
| `st.py` | The Storyteller's helper over the grimoire API (`status`, `answer`, `override`, `branch`, `grimoire`, `deliver`) and the deterministic driver (`asks`, `night`, `day`, `minutes`, `deal`, `selftest`) |
| `workflow.js` | The Workflow script that plays the game and then writes the audit and the replay |
| `improve.js` | The Workflow script that improves the simulation on its own: play, diagnose, verify, fix, play again |
| `.claude/agents/botc-player.md` | The player agent: Sonnet, one harmless tool (TodoWrite), told to use none |

## Discipline

- **Point-in-time.** Players run no commands and read no files. Each player's prompt holds only what it has been told up to that moment: the public record plus its private information. The orchestrator takes these from the engine with `st.py deliver`, so no player can look ahead.
- **Private talk.** Each day begins with whispers, to as many players as each wants, and replies. The table sees who talked with whom, but not what was said. Players lie, tell the truth or hide their identity as their character would.
- **The Storyteller never invents a player's choice.** What a player has been told cannot be taken back, so the Storyteller avoids Go back once information has been delivered.
- **Claims verbatim.** Every whisper, statement, nomination reason and defence is kept word for word. A player's prompt keeps in full what it was told privately, every whisper it sent or received, today's public record and its own notes; earlier days come as minutes (deaths, executions, nominations with the exact voters, every statement verbatim), with engine boilerplate dropped.

## How a game runs

Every player prompt begins with the same fixed prefix, so it can be cached: what a real player has at the table (the rules and the script sheet, cut from the skill texts, and this game's counts), the seat map, the rules of the simulation and the vote fields. Players get no strategy advice: a player who understands the abilities and the goal works out the play. Then the public part (minutes of earlier days, today's public record and the table: who is alive, who is dead, whose dead vote is spent; the same for every seat at that moment, so a whole round shares the prefix up to there); then the role card, the private history (what the player was told, its own choices, its whispers, its notes) and the task.

- **Night.** A runner agent (Haiku, low effort) runs `st.py asks`: it answers clerical steps up to the first decision that is not clerical, delivers what is new, and lists who is woken to choose, from the view, with the ask in Chinese (the Drunk is asked as the character they think they are; the Monk and the Imp not on night 1; a living Ravenkeeper is asked in advance whom they would choose if they die tonight). All asked players answer in parallel. Then one Opus Storyteller call runs `st.py night CHOICES`, answers each `decide` stop with its judgement and its notebook (`st-notes.md`), runs it again until `day` or `over`, then runs `st.py deliver` once and returns both outputs verbatim. A `reask` (the engine refused a choice) goes back to that player, and the Storyteller is called again with the new choice. Night 1's setup steps (bluffs, Red Herring) are `decide` stops like any other; the Red Herring comes before night 1 begins, so `asks` treats the Setup phase as night 1 and the same Storyteller call answers it. A game in which no player ever acted ends `stopped` with no review.
- **Day.** Whispers (all seats in parallel); replies and a public statement, one seat at a time in the day's nomination order (from seat N on day N), each speaker seeing the statements before theirs; nominations and Slayer shots (in parallel), from which the workflow works out the valid nominations in st.py's order and makes them public with their reasons; one defence call per nominee; then, if anyone was nominated, the votes (in parallel), cast after hearing every nomination and defence. A runner runs `st.py day - <<'EOF' INTENTS EOF`, which resolves the day: Slayer shots in seat order, then nominations in seat order starting from a seat that rotates with the day, each nomination's voters taken from the intents (only players in the engine's `may_vote`), then dusk, `asks` for the coming night, and the day's minutes. If it stops at a `decide`, the Storyteller answers and runs the same command again (it remembers what it already tried today in `day_state.json`). Before a vote while someone is about to die, it stops once at `tally`, as hands go up in public one nominee at a time at a real table: each player whose intents would raise a hand on that nominee sees the day's votes so far and answers whether they still raise it, and the command runs again with those answers in the intents.
- **Intents.** `{nominate, slayerShot}` from the nomination call and `{voteFor, onlyIfVotes, deadVoteOn}` from the vote call. A living player votes if the nominee is in `voteFor`, whatever the order of the list; with `onlyIfVotes: P` only if P also votes on that nominee (resolved to the least fixed point, so a cycle of conditions raises no hand; this is how a Butler plays); a dead player votes only on the one nominee in `deadVoteOn`. `st.py selftest` checks this.
- **Every driver command prints one JSON object** with a `status`: `decide` (the decision, its options, the answer shape and the true Grimoire), `reask`, `tally`, `day`, `night`, `over`, or `stopped` when the engine stops; a stop is reported, never worked around.
- **The Spy's Grimoire.** What the Spy is shown is the Grimoire a real Spy sees: character tokens and reminder tokens (statuses, and the tokens an information ability left, such as the Investigator's Minion and Wrong), not the Storyteller's record of tonight's choices.
- **Cost.** The workflow logs the output tokens (`budget.spent()`) of each part (players, Storyteller, runner, review) and returns them as `cost`.

## Running one

1. Start the grimoire with `cargo grimoire`.
2. Make a run directory outside the repository and write `setup.json` in it (`SIM_DIR=<run dir> python3 tools/simulation/st.py deal SEED` deals a random legal one), e.g. `{"characters": {"p1": "librarian", …}, "drunk": [{"player": "p5", "townsfolk": "empath"}]}`.
3. Run `SIM_DIR=<run dir> python3 tools/simulation/st.py new`.
4. Run the Workflow tool with `scriptPath: tools/simulation/workflow.js` and `args: {dir: <run dir>, general, script, deduction}`, where the three texts come from the skill files. The Storyteller gets all three; players get only the rules and the script sheet cut from them. This prints them as JSON:

   ```sh
   python3 -c 'import json; r=lambda f: open(".claude/skills/"+f).read(); print(json.dumps({"general": r("botc-general/SKILL.md"), "script": r("botc-trouble-brewing/SKILL.md") + r("botc-trouble-brewing/characters.md"), "deduction": r("social-deduction/SKILL.md")}, ensure_ascii=False))'
   ```

5. Check the first player call's transcript (`~/.claude/projects/<project>/<session>/subagents/workflows/<run>/agent-*.jsonl`, the one whose `.meta.json` says `botc-player`): its first message must not contain `CLAUDE.md` or `MEMORY.md`. `.claude/agents/botc-player.md` sets `omitClaudeMd: true` so that players see only the game; the setting is read when the session starts. A git status block may still be there: nothing turns it off for one agent only.
6. The replay is written to `<run dir>/replay.md`, with a fidelity check (did evil coordinate privately, did the Spy pass the Grimoire to the Demon, lies told and caught, reasoning across worlds, anyone acting on information they could not have had). The audit and the cost per part come back in the workflow's result.

## Improving the simulation automatically

`improve.js` runs the loop that reviewing a game by hand follows. Each round:

1. **Prepare.** Deal a new setup (`st.py deal` with seed + round), start the grimoire if it is not running, start the game.
2. **Play.** Run `workflow.js` from the same checkout, so the round plays with every fix committed so far.
3. **Diagnose.** Three critics, one per lens (the evil team, the good team, the simulation itself: structure, prompt, Storyteller, engine), read the replay, the Grimoire, the engine record, the code that builds the player prompts, and what the players said, chose and noted. Each reports up to five plays a strong human would not make, with the evidence, the cause (prompt, structure, skill, model or engine) and a general fix.
4. **Verify.** Two skeptics try to refute each finding: one asks whether a strong human might play the same way, the other whether the cause and fix are right and general. A finding survives only if neither refutes it.
5. **Fix.** One agent applies the surviving prompt, structure and skill fixes, checks `st.py selftest` and that both scripts parse, and commits on the branch. Engine and model findings are reported, never fixed here.

The loop stops after `rounds` rounds, or as soon as a round has nothing to fix. Then it pushes the branch and opens a pull request that lists every round's changes and the findings it did not fix.

The rules every finding and fix must follow are in the script (`PRINCIPLES`):
- Judge against strong human play.
- Players get no strategy advice and no ready-made deductions.
- Fixes are general.
- Skills are not a rule source.
- Only the simulation's own files and the three skills may change; never the engine, specs, tests, `CLAUDE.md` or the agent definitions.

To run it:

1. Start a new session: agent definitions are read when a session starts.
2. Make a worktree on a branch of its own, e.g. `git worktree add ../sim-improve -b claude/sim-improve origin/main`.
3. Run the Workflow tool with `scriptPath: <worktree>/tools/simulation/improve.js` and `args: {repo: <worktree>, branch: claude/sim-improve, runs: <a directory outside the repository>, rounds: 3, seed: 1}`.

Each round is a whole game plus about ten review agents, so three rounds cost about three games and a half.
