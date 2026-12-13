export const meta = {
  name: 'tb-sim-improve',
  description: 'Improve the simulated Trouble Brewing game on its own: play a game, find plays a strong human would not make, trace each to the prompt, the simulation structure, a skill, the model or the engine, verify, apply the general fixes, and play again',
  phases: [{ title: '准备' }, { title: '对局' }, { title: '诊断' }, { title: '核验' }, { title: '修改' }, { title: '收尾' }],
}
// args: {repo, branch, runs, rounds?, seed?}: repo is a checkout of its own on branch (a worktree), runs a directory outside it
// for the run directories. Each round deals a new setup (seed + round), plays it with workflow.js from repo, and commits
// its fixes on branch, so the next round plays with them. README: "Improving the simulation automatically".
const REPO = args.repo, BRANCH = args.branch, RUNS = args.runs, ROUNDS = args.rounds || 3, SEED = args.seed || 1
if (!REPO || !BRANCH || !RUNS) throw new Error('improve.js needs args {repo, branch, runs} (tools/simulation/README.md)')
const ST = dir => `SIM_DIR=${dir} python3 ${REPO}/tools/simulation/st.py`
const EVIL = new Set(['poisoner', 'spy', 'scarletwoman', 'baron', 'imp'])

const cost = { prep: 0, game: 0, critics: 0, verify: 0, fix: 0 }
async function part(cat, fn) { const b = budget.spent(); const r = await fn(); cost[cat] += budget.spent() - b; return r }

const PRINCIPLES = `Principles (the owner's; they decide what counts as a finding and what a fix may be):
1. Judge every play against how a strong, experienced human would play it. Never explain a weak play away. Where you can, support the judgement with the pinned strategy pages in ${REPO}/specs/sources/en-wiki/<character>.wiki and zh-wiki.
2. Players get only what a real player has at the table: the rules, the script sheet, the counts, the public table, what they were told, their whispers and their notes. Never add strategy advice or tips to the player prompt, and never write out a deduction a player could make from the abilities and their goal: an agent that understands the abilities and its goal must work it out. A player's weak play is fixed by making the prompt clearer, better ordered or more complete in what a real player would know (something a real table shows that the simulation does not), or by changing the simulation's structure where it differs from a real table.
3. A fix is general: it holds for other characters, scripts and games. A fix aimed at the one case seen is overfitting and is rejected.
4. The skills (.claude/skills/botc-general, botc-trouble-brewing, social-deduction) reach only the Storyteller and the reviewers. Fix skill text only where it is wrong or misled them. They are not a rule source: rules come only from the pinned texts in specs/sources. Never invent a rule, an ordering or an interpretation.
5. Files a fix may change: tools/simulation/workflow.js, tools/simulation/st.py, tools/simulation/README.md, .claude/skills/botc-general/SKILL.md, .claude/skills/botc-trouble-brewing/SKILL.md, .claude/skills/botc-trouble-brewing/characters.md, .claude/skills/social-deduction/SKILL.md. Nothing else: not the engine (crates/, apps/), specs/, tests/, CLAUDE.md or .claude/agents/.
6. The engine stopping, refusing a legal input or producing a wrong outcome is an "engine" finding: report it with its evidence, never fix it here. A weakness of the model itself that no prompt or structure change would help is a "model" finding: report it, no fix.
7. Every game costs a lot. A change that makes each game much more expensive needs a strong reason.`

const FINDINGS = { type: 'object', properties: { findings: { type: 'array', items: { type: 'object', properties: {
  title: { type: 'string' }, seat: { type: ['integer', 'null'] }, when: { type: 'string' },
  play: { type: 'string' }, strong: { type: 'string' }, evidence: { type: 'string' },
  cause: { type: 'string', enum: ['prompt', 'structure', 'skill', 'model', 'engine'] },
  fix: { type: 'string' }, files: { type: 'array', items: { type: 'string' } }, general: { type: 'string' } },
  required: ['title', 'seat', 'when', 'play', 'strong', 'evidence', 'cause', 'fix', 'files', 'general'] } } }, required: ['findings'] }
const VERDICT = { type: 'object', properties: { refuted: { type: 'boolean' }, reason: { type: 'string' } }, required: ['refuted', 'reason'] }
const FIXED = { type: 'object', properties: {
  applied: { type: 'array', items: { type: 'string' } },
  skipped: { type: 'array', items: { type: 'object', properties: { title: { type: 'string' }, why: { type: 'string' } }, required: ['title', 'why'] } },
  commit: { type: 'string' } }, required: ['applied', 'skipped', 'commit'] }
const PREP = { type: 'object', properties: { ok: { type: 'boolean' }, error: { type: 'string' }, setup: { type: 'string' }, texts: { type: 'string' } },
  required: ['ok', 'error', 'setup', 'texts'] }

// One lens's share of the timeline: what the given seats did and wrote (with their reasoning), plus the Storyteller's summaries.
function slice(timeline, seats) {
  const mine = xs => (xs || []).filter(x => !seats || seats.has(x.player))
  return timeline.map(t => t.who !== 'players' ? t : ({ ...t, answers: t.answers && mine(t.answers), whispers: t.whispers && mine(t.whispers),
    statements: t.statements && mine(t.statements), votes: t.votes && mine(t.votes) }))
}
const LENSES = [
  { key: 'evil', ask: 'the evil team: bluffs and how they were shared, coordination, night choices, use of what any of them knew (the Spy\'s Grimoire, the bluffs), votes and nominations, protecting the Demon' },
  { key: 'good', ask: 'the good team: claims and counter-claims, counting claims against the public counts, reasoning across possible worlds (drunk, poisoned, registering, the Drunk who believes they are a Townsfolk), sharing information, votes, nominations and ability use' },
  { key: 'table', ask: 'the simulation itself: anything the simulation forces or hides that a real table would not (structure, timing, what players can see, the prompt\'s content and order), the Storyteller\'s decisions (balance, credible false information), and the engine\'s behaviour' },
]

const rounds = [], engine = [], unresolved = []
let lastFixed = []
for (let round = 1; round <= ROUNDS; round++) {
  const dir = `${RUNS}/round${round}`, seed = SEED + round - 1
  phase('准备')
  const prep = await part('prep', () => agent(`Prepare round ${round} of a simulated game. Run these in order and stop at the first failure:
1. \`mkdir -p ${dir} && ${ST(dir)} deal ${seed}\` (writes ${dir}/setup.json and prints it).
2. If \`curl -s -m 2 127.0.0.1:7878/api/strings\` fails, start the grimoire server in the background with \`cd ${REPO} && nohup cargo grimoire > ${RUNS}/grimoire.log 2>&1 &\`, then poll that curl every 5 seconds for up to 10 minutes until it answers. If it never answers, fail with the end of ${RUNS}/grimoire.log.
3. \`${ST(dir)} new\`.
4. \`cd ${REPO} && python3 -c 'import json; r=lambda f: open(".claude/skills/"+f).read(); print(json.dumps({"general": r("botc-general/SKILL.md"), "script": r("botc-trouble-brewing/SKILL.md") + r("botc-trouble-brewing/characters.md"), "deduction": r("social-deduction/SKILL.md")}, ensure_ascii=False))'\`
Return ok, error ('' if none), setup = the stdout of step 1 verbatim, texts = the stdout of step 4 verbatim (copy it exactly, character for character).`,
    { label: `第${round}轮·准备`, phase: '准备', schema: PREP, model: 'sonnet', effort: 'low' }))
  let texts = null, setup = null
  if (prep) try { texts = JSON.parse(prep.texts); setup = JSON.parse(prep.setup) } catch (e) {}
  if (!prep || !prep.ok || !texts || !setup) { log(`第${round}轮：准备失败：${prep ? prep.error || '输出无法解析' : '无结果'}`); rounds.push({ round, seed, error: prep ? prep.error || 'unparsable' : 'no result' }); break }

  phase('对局')
  let game = null
  try { game = await part('game', () => workflow({ scriptPath: `${REPO}/tools/simulation/workflow.js` }, { dir, repo: REPO, ...texts })) }
  catch (e) { log(`第${round}轮：对局 workflow 出错：${e.message}`); rounds.push({ round, seed, error: String(e.message) }); break }
  log(`第${round}轮：${game.reached} ${game.winner}，共 ${game.days} 天`)
  if (game.reached === 'stopped') engine.push({ round, what: 'the game stopped', audit: game.audit })

  phase('诊断')
  const evil = new Set(Object.entries(setup.characters).filter(([, c]) => EVIL.has(c)).map(([p]) => Number(p.slice(1))))
  const good = new Set(Object.keys(setup.characters).map(p => Number(p.slice(1))).filter(p => !evil.has(p)))
  const seatsOf = { evil, good, table: null }
  const again = lastFixed.length ? `\nLast round these were fixed: ${JSON.stringify(lastFixed)}. If one still happens, report it again with a title starting "recurs:".` : ''
  const found = (await part('critics', () => parallel(LENSES.map(l => () => agent(`You review one finished simulated game of Blood on the Clocktower: Trouble Brewing (12 players), played by one agent per seat, to find what makes the simulation play worse than a table of strong humans, and why.
Your lens: ${l.ask}.

${PRINCIPLES}

Material: the replay ${dir}/replay.md; the true Grimoire \`${ST(dir)} grimoire\`; the engine record \`curl -s 127.0.0.1:7878/api/state\`; the Storyteller's notebook ${dir}/st-notes.md; the code that builds every player prompt ${REPO}/tools/simulation/workflow.js (to see exactly what players were given) and the driver ${REPO}/tools/simulation/st.py; and below, the timeline for your lens: each player's reasoning (written before each answer), whispers, statements, votes and notes.
Report at most 5 findings, most damaging first; nothing that a strong human might well have done too. For each: the play, what a strong player would do and why, the evidence (quote the reasoning or notes), the cause (prompt, structure, skill, model, engine), a concrete general fix (what to change, in which allowed file) and why it is general. Write title, play, strong, evidence, fix and general in Chinese.${again}

Timeline: ${JSON.stringify(slice(game.timeline || [], seatsOf[l.key]))}`,
    { label: `第${round}轮·诊断·${l.key}`, phase: '诊断', schema: FINDINGS })))))
    .filter(Boolean).flatMap(r => r.findings || [])
  log(`第${round}轮：诊断出 ${found.length} 条`)

  phase('核验')
  const judged = await part('verify', () => parallel(found.map(f => () => parallel([0, 1].map(k => () => agent(`Try to refute this finding about a simulated Blood on the Clocktower: Trouble Brewing game. Refute it (refuted=true) if any of these holds: a strong, experienced human might well have played the same way; the evidence is misread or does not show what is claimed (check it in ${dir}/replay.md, \`${ST(dir)} grimoire\` or \`curl -s 127.0.0.1:7878/api/state\`); the cause is wrong; or the fix breaks a principle below (aimed at this one case, gives players strategy advice or a ready-made deduction, invents a rule, or touches a file it may not). ${k === 0 ? 'Focus on whether the play really falls short of strong human play.' : 'Focus on whether the cause and the fix are right and general.'} If uncertain, refute.

${PRINCIPLES}

Finding: ${JSON.stringify(f)}
Give the reason in one or two sentences, in Chinese.`, { label: `第${round}轮·核验·${f.title.slice(0, 16)}`, phase: '核验', schema: VERDICT })))
    .then(vs => ({ f, vs: vs.filter(Boolean) })))))
  const confirmed = judged.filter(j => j.vs.length === 2 && j.vs.every(v => !v.refuted)).map(j => j.f)
  log(`第${round}轮：核验后保留 ${confirmed.length} 条`)
  confirmed.filter(f => f.cause === 'engine').forEach(f => engine.push({ round, ...f }))
  confirmed.filter(f => f.cause === 'model').forEach(f => unresolved.push({ round, ...f }))
  const fixable = confirmed.filter(f => !['engine', 'model'].includes(f.cause))

  phase('修改')
  let fixed = { applied: [], skipped: [], commit: '' }
  if (fixable.length) fixed = (await part('fix', () => agent(`You apply verified fixes to the game simulation, in the checkout ${REPO} (branch ${BRANCH}). Work only there.
${PRINCIPLES}

1. \`cd ${REPO} && git status --porcelain\` must be empty apart from untracked files; if not, apply nothing and say so.
2. Apply the findings below. Merge findings that need the same change; keep each change as small as it can be while doing the whole job; keep the code's existing style. Skip a finding (with why) if, once you read the code, its fix would break a principle or is not needed.
3. Check: \`python3 tools/simulation/st.py selftest\` prints ok, and \`T=$(mktemp) && { echo '(async()=>{'; sed 's/^export const meta/const meta/' tools/simulation/workflow.js; echo '})'; } > $T && node --check $T\` passes (likewise for tools/simulation/improve.js). If a check fails and you cannot fix it, \`git checkout -- .\` and apply nothing.
4. Commit only the files you changed, with a message whose first line is "Simulation (auto, round ${round}): <what changed>", a body saying which finding each change answers and why it is general, and the last line "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>". Do not push.
Return applied (finding titles), skipped ({title, why}) and commit (the new commit's sha, '' if none).

Findings: ${JSON.stringify(fixable)}`, { label: `第${round}轮·修改`, phase: '修改', schema: FIXED }))) || fixed
  log(`第${round}轮：改了 ${fixed.applied.length} 条，跳过 ${fixed.skipped.length} 条 ${fixed.commit}`)
  rounds.push({ round, seed, reached: game.reached, winner: game.winner, days: game.days, found: found.length, confirmed: confirmed.map(f => ({ title: f.title, cause: f.cause })), applied: fixed.applied, skipped: fixed.skipped, commit: fixed.commit })
  lastFixed = fixable.filter(f => fixed.applied.includes(f.title)).map(f => ({ title: f.title, play: f.play, fix: f.fix }))
  if (!fixed.commit) { log(`第${round}轮没有可改的，停止`); break }
}

phase('收尾')
const pr = await agent(`In ${REPO} (branch ${BRANCH}): \`git push -u origin ${BRANCH}\`. If \`gh pr list --head ${BRANCH} --json url -q '.[0].url'\` prints nothing, open a pull request against main with \`gh pr create --base main --head ${BRANCH} --title 'Simulation: automatic improvement rounds' --body-file -\`. The body, in English: one paragraph saying these changes came from automatic improvement rounds (play, diagnose, verify, fix), then for each round its seed, result and the changes made, then the engine findings and the model findings that were reported, not fixed. End the body with the line "🤖 Generated with [Claude Code](https://claude.com/claude-code)". Return the pull request's URL only.

Rounds: ${JSON.stringify(rounds)}
Engine findings: ${JSON.stringify(engine)}
Model findings: ${JSON.stringify(unresolved)}`, { label: '推送与 PR', phase: '收尾', model: 'sonnet', effort: 'low' })
Object.entries(cost).forEach(([k, n]) => log(`output tokens · ${k}: ${n}`))
return { rounds, engine, unresolved, pr, cost }
