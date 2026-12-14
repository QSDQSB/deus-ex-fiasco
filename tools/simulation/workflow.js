export const meta = {
  name: 'tb-12-player-game',
  description: 'Simulate a 12-player Trouble Brewing game in the grimoire: a deterministic driver, an Opus Storyteller once a night, one bare Sonnet agent per seat fed point-in-time info, private whispers; then audit and write a full replay',
  phases: [{ title: '开局' }, { title: '夜晚' }, { title: '白天' }, { title: '复盘' }],
}
const DIR = args.dir
// The checkout whose driver and skills this game uses (improve.js passes its own worktree).
const REPO = args.repo || '/Users/apple/Documents/deus-ex-fiasco'
const ST = `SIM_DIR=${DIR} python3 ${REPO}/tools/simulation/st.py`
// The texts of the skills botc-general, botc-<script> and (optional) social-deduction, pushed into every prompt: players read no files.
const BRIEF = `=== 通用说明 ===\n${args.general}\n=== 本剧本说明 ===\n${args.script}` + (args.deduction ? `\n=== 推理与欺骗的通用方法 ===\n${args.deduction}` : '')
const P = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]
// Players get what a real player has at the table: the rules, the script sheet and this game's counts. No strategy advice:
// a player who understands the abilities and the goal works out the play. The Storyteller keeps the whole BRIEF.
function section(text, from, to) {
  const i = text.indexOf(from), j = text.indexOf(to, i + 1)
  if (i < 0 || j < 0) throw new Error(`player brief: no section from "${from}" to "${to}" in the skill text`)
  return text.slice(i, j).trim()
}
const RULES = section(args.general, '## 1.', '## 3.').split('\n').filter(l => !l.startsWith('- **世界推理的抓手**')).join('\n')
const SHEET = section(args.script, '能力为官方中文原文', '## 2.')
  .replaceAll('| 中文名 | 引擎 id | 能力原文 |', '| 角色 | 能力 |').replaceAll('| --- | --- | --- |', '| --- | --- |').replace(/ \| [a-z]+ \|/g, ' |')

// Output tokens spent per part (budget.spent() counts output tokens), measured around each sequential batch.
const cost = { players: 0, storyteller: 0, runner: 0, review: 0 }
async function part(cat, fn) { const b = budget.spent(); const r = await fn(); cost[cat] += budget.spent() - b; return r }

// What each player knows. Kept in full: the role card, everything told privately, every whisper, today's public record, the notes.
// Earlier days are kept as minutes: engine boilerplate dropped, statements verbatim so claims survive word for word.
const card = {}, told = {}, whisper = {}, notes = {}
P.forEach(p => { card[p] = ''; told[p] = []; whisper[p] = []; notes[p] = '' })
let today = []            // today's public record, the same for everyone
const minutes = []        // one block per earlier day, the same for everyone
const timeline = []
const BOILERPLATE = /所有人闭眼|黎明|开放提名|提名结束|天结束/
function absorb(d, publicToo) {
  if (!d) return
  if (publicToo) (d.public || []).filter(l => !BOILERPLATE.test(l)).forEach(l => today.push(l))
  Object.entries(d.private || {}).forEach(([p, lines]) => lines.forEach(l => {
    if (l.startsWith('[开局]')) card[Number(p)] = l; else told[Number(p)].push(`【说书人私下告诉你】${l}`)
  }))
}
function parse(text, what) {
  // The driver prints one JSON object as its last line; an agent may paste status lines (with their own braces) above it.
  const t = String(text || ''); const i = t.indexOf('{'), j = t.lastIndexOf('}')
  try { return JSON.parse(t.slice(i, j + 1)) } catch (e) {}
  for (const line of t.split('\n').reverse()) { const l = line.trim(); if (l.startsWith('{')) { try { return JSON.parse(l) } catch (e) {} } }
  log(`${what}: could not parse ${t.slice(0, 300)}`); return null
}

// Every player prompt begins with this fixed prefix, identical for all seats and all calls, so it can be cached.
const PREFIX = `=== 规则 ===
${RULES}

=== 剧本：暗流涌动 ===
${SHEET}

=== 本局 ===
12名玩家：镇民7、外来者2、爪牙2、恶魔1（男爵在场时镇民5、外来者4）。
12名玩家按座位号顺时针围成一圈：1-2-3-4-5-6-7-8-9-10-11-12-1。每人与座位号相邻的两人是邻座，12号与1号相邻。

=== 你的处境 ===
你在这局12人《血染钟楼·暗流涌动》中扮演一个座位，下面会告诉你是几号。不要使用任何工具、不要读取任何文件：你知道的一切就是本提示里写的，按时间顺序。
像一个认真的真人玩家那样玩，完全按你的角色和阵营行事：善良玩家要找出并处决恶魔，可以坦白也可以出于策略隐藏身份；邪恶玩家知道队友，要伪装（恶魔可用说书人给的伪装角色）、撒谎、误导、保护恶魔。你得到的信息可能因中毒或醉酒而是假的。私聊的内容别人听不到，但全桌会看到谁和谁私聊了。
每天依次是：私聊（想找谁、找几个人都可以）；回复私聊并轮流公开发言（第N天从N号座位起按座位顺序，每人一次，你能看到在你之前发言的人说了什么）；提名；被提名者辩护；投票。
提名时所有人同时写下：
- nominate：你要提名的玩家号；只有存活玩家能提名，每天每人最多提名一次、每人最多被提名一次；不提名填 null。提名按发言的座位顺序处理，同一名玩家被几人提名时只有第一个提名有效。
- slayerShot：只有当你要在白天公开宣称自己是猎手并对某人开枪时填目标号，否则 null。开枪在提名之前，按座位顺序进行。
- speech：你的提名理由，全桌会看到（不提名可为空）。
有效提名公开后，每名被提名者公开辩护一次。然后所有人看着全部提名、理由和辩护，一次性写下投票意向，由说书人按提名顺序执行：
- voteFor：你存活时，列出的每一名被提名者，你都会在对他投票时举手（与列出的顺序无关）。按提名顺序计票时，若某次投票前已有人即将被处决，说书人会先公布此前每次投票的结果，再逐一问会对这名被提名者举手的人（包括要投死人票的人）是否仍然举手。
- onlyIfVotes：填一个玩家号 P 时，你只在 P 也对同一名被提名者举手时才举手（被提名者仍须在 voteFor 里；想只要 P 举手就跟，就把所有可能的人都写进 voteFor）。管家通常填自己的主人。不需要条件填 null。
- deadVoteOn：你已死亡时，整局只剩一张票；填你要把这张票投给的那一名被提名者，他被提名时你才投；不投或你还活着填 null。死亡时 voteFor 和 onlyIfVotes 不起作用。
每一步都返回 note：更新后的私人笔记（≤400字），写下你真实的判断和计划；下次你只会看到这份笔记，不会看到你之前的思考。`

let table = null  // the driver's public table: alive, dead, whose dead vote is spent
function tableText() {
  if (!table) return '（尚未开始）'
  const used = table.deadVoteSpent.length ? `，其中死人票已用掉的：${table.deadVoteSpent.join('、')}号` : ''
  return `存活${table.alive.length}人：${table.alive.join('、')}号。死亡：${table.dead.length ? table.dead.join('、') + '号' : '无'}${used}。今天处决至少需要${Math.ceil(table.alive.length / 2)}票。`
}
function prompt(p, task) {
  // Public first (the same for every seat at this moment, so cacheable across the round), then what is this seat's alone.
  return `${PREFIX}

=== 之前各天的公开纪要（发言为原文）===
${minutes.join('\n\n') || '（暂无）'}
=== 今天到目前为止的公开记录 ===
${today.join('\n') || '（暂无）'}
=== 当前局面 ===
${tableText()}

=== 你的角色 ===
你是${p}号玩家。${card[p] || '（尚未得知）'}
=== 说书人私下告诉你的、你在夜里做的（全部，按时间）===
${told[p].join('\n') || '（暂无）'}
=== 你的私聊（全部，按时间）===
${whisper[p].join('\n') || '（暂无）'}
=== 你之前留给自己的私人笔记 ===
${notes[p] || '（无）'}

=== 现在 ===
${task}`
}
const pAgent = (p, task, label, schema, ph) => agent(prompt(p, task), { label, phase: ph, schema, model: 'sonnet', agentType: 'botc-player' }).then(x => x && ({ player: p, ...x }))

const MSGS = { type: 'array', items: { type: 'object', properties: { to: { type: 'integer' }, text: { type: 'string' } }, required: ['to', 'text'] } }
const WHISPER = { type: 'object', properties: { whispers: MSGS, note: { type: 'string' } }, required: ['whispers', 'note'] }
const SAY = { type: 'object', properties: { replies: MSGS, statement: { type: 'string' }, note: { type: 'string' } }, required: ['replies', 'statement', 'note'] }
const NUM = { type: ['integer', 'null'] }
const NOMINATE = { type: 'object', properties: { nominate: NUM, slayerShot: NUM, speech: { type: 'string' }, note: { type: 'string' } },
  required: ['nominate', 'slayerShot', 'speech', 'note'] }
const DEFEND = { type: 'object', properties: { defense: { type: 'string' }, note: { type: 'string' } }, required: ['defense', 'note'] }
const VOTE = { type: 'object', properties: {
  voteFor: { type: 'array', items: { type: 'integer' } }, onlyIfVotes: NUM, deadVoteOn: NUM, note: { type: 'string' } },
  required: ['voteFor', 'onlyIfVotes', 'deadVoteOn', 'note'] }
const HAND = { type: 'object', properties: { raise: { type: 'boolean' }, note: { type: 'string' } }, required: ['raise', 'note'] }
const NIGHT = { type: 'object', properties: { choice: { type: 'string' }, note: { type: 'string' } }, required: ['choice', 'note'] }

// The tiny runner: runs one command and hands back its stdout (the Workflow script itself cannot run commands).
const runner = (cmd, label, ph) => agent(`Run exactly this one shell command, once, and reply with its stdout verbatim and nothing else (no code fence, no comment):\n\n${cmd}`,
  { label, phase: ph, model: 'haiku', effort: 'low' })

// The Storyteller: an Opus agent with a notebook, called once a night and whenever the driver stops for judgement.
const ST_BASE = `${BRIEF}

You are the Storyteller of a 12-player Blood on the Clocktower: Trouble Brewing game run in the grimoire (server at 127.0.0.1:7878, already running: never start or stop it, never edit repository files). Players are p1..p12. Setup: ${DIR}/setup.json.
A deterministic driver does the clerical work: \`${ST} night CHOICES\` and \`${ST} day - <<'EOF' … EOF\` answer phase steps, confirmations, the players' own choices and votes, and stop only where a Storyteller is needed. Each prints one JSON object with a status:
- decide: a decision that is yours. It gives decision.id, decision.text, options, answer (the exact answer JSON shape) and grimoire (the true Grimoire, tonight's choices so far). Decide as a fair, experienced Storyteller aiming for a close, fun game: false but credible information for the drunk or poisoned, how the Spy or Recluse registers, the Demon's bluffs, the Fortune Teller's Red Herring, the Mayor's redirect, the new Imp, the Spy's Grimoire (to show a drunk or poisoned Spy a false Grimoire, first run \`${ST} spyfake '<the false Grimoire>'\`, then answer False). Append the choice and why to your notebook ${DIR}/st-notes.md (read it first, so you stay consistent), then run \`${ST} answer ID 'JSON'\` (each value copied from options exactly as written there: a string such as "True" stays a string) and run the same driver command again.
- reask: the engine refused a player's choice (or none was given). Do nothing else; return.
- stopped: the engine stopped. Do not work around it; return, and say what it said in the summary.
- tally / day / night / over: the stretch is done.
A player's choice comes only from that player; never invent or change one. Avoid \`${ST} branch\`: what a player has been told cannot be unsaid.`
const ST_OUT = { type: 'object', properties: { last: { type: 'string' }, delivery: { type: 'string' }, summary: { type: 'string' } }, required: ['last', 'delivery', 'summary'] }
const publicRecord = () => `Public minutes of earlier days:\n${minutes.join('\n\n') || '(none)'}\nToday so far:\n${today.join('\n') || '(none)'}`
async function stAgent(task, label, ph) {
  const r = await part('storyteller', () => agent(`${ST_BASE}\n\n${publicRecord()}\n\nNow: ${task}`, { label, phase: ph, schema: ST_OUT, model: 'opus' }))
  if (r) timeline.push({ who: 'ST', when: label, summary: r.summary })
  return r && { result: parse(r.last, label), delivery: r.delivery ? parse(r.delivery, `${label} delivery`) : null }
}

const askNight = (a, night, extra) => pAgent(a.player, `第${night}夜，说书人唤醒你，对你说：「${a.ask}」${extra || ''}
返回 choice（用玩家号表达，比如 "3" 或 "3,7"）和 note（更新后的私人笔记，≤400字）。`, `${a.player}号·第${night}夜`, NIGHT, '夜晚')
  .then(x => x && ({ ...x, ask: a.ask, nums: (String(x.choice).match(/\d+/g) || []).map(Number) }))
function noteNight(x, night, again) {
  notes[x.player] = x.note
  told[x.player].push(`【你在第${night}夜的行动】说书人问「${x.ask}」，你${again ? '重新' : ''}选择了 ${x.choice}`)
}

phase('开局')
let r = parse(await part('runner', () => runner(`${ST} asks`, '开局·唤醒名单', '开局')), 'asks')
if (r) { absorb(r.delivery, true); table = r.table || table }
let night = r ? r.night : 0, day = 0, end = r && night ? 'night' : 'stopped', winner = ''
if (r && !night) log(`开局：asks 没有给出第1夜（night=${r.night}）`)
while (r && night && night < 20) {
  // Night: the players' choices first, all at once, then one Storyteller call for the whole night.
  phase('夜晚')
  const ans = (await part('players', () => parallel(r.asks.map(a => () => askNight(a, night))))).filter(Boolean)
  const choices = {}
  ans.forEach(x => { noteNight(x, night); choices[x.player] = x.nums })
  timeline.push({ who: 'players', when: `第${night}夜`, answers: ans.map(x => ({ player: x.player, ask: x.ask, choice: x.choice, note: x.note })) })
  let n = null
  for (let tries = 0; tries < 4; tries++) {
    n = await stAgent(`night ${night}. The players' choices tonight, keyed by seat (theirs, never change them): ${JSON.stringify(choices)}.
Run \`${ST} night '${JSON.stringify(choices)}'\` and answer every decide stop as above${night === 1 ? ' (tonight this includes the setup steps: the Demon\'s bluffs and any Red Herring)' : ''}, until the status is day, over, reask or stopped. If it is day or over, run \`${ST} deliver\` exactly once as your very last command.
Return: last = the final night command's stdout, verbatim; delivery = the deliver command's stdout, verbatim ('' if you did not run it); summary (<=120 words: what you decided tonight and why).`, `说书人·第${night}夜`, '夜晚')
    const res = n && n.result
    if (!res || res.status !== 'reask') break
    const x = await part('players', () => askNight({ player: res.player, ask: res.ask }, night, `\n（你刚才的选择无效：${res.reason}。请重新选择。）`))
    if (!x) break
    noteNight(x, night, true); choices[x.player] = x.nums
  }
  const res = n && n.result
  if (!res) { end = 'stopped'; log(`第${night}夜：说书人没有返回可读的结果`); break }
  absorb(n.delivery, true); table = res.table || table
  if (res.status !== 'day') { end = res.status; winner = JSON.stringify(res.winner || ''); log(`第${night}夜结束于 ${res.status} ${winner}`); break }

  // Day: whispers, replies and statements, then intents; the driver resolves the votes.
  day = night
  phase('白天')
  const w = (await part('players', () => parallel(P.map(p => () => pAgent(p, `第${day}天白天开始了。先是私聊时间：你可以私下找任意多名玩家，对每人说一段话（≤100字），用来交换信息、试探、结盟、撒谎或隐藏身份；也可以不私聊。返回 whispers（[{to, text}]）和 note。`, `${p}号·第${day}天私聊`, WHISPER, '白天'))))).filter(Boolean)
  w.forEach(x => { notes[x.player] = x.note })
  const pairs = new Set()
  w.forEach(x => (x.whispers || []).forEach(m => { if (P.includes(m.to) && m.to !== x.player) {
    whisper[m.to].push(`[第${day}天] ${x.player}号悄悄对你说：「${m.text}」`); whisper[x.player].push(`[第${day}天] 你悄悄对${m.to}号说：「${m.text}」`)
    pairs.add([x.player, m.to].sort((a, b) => a - b).join('号和') + '号') } }))
  const pairText = pairs.size ? `私下交谈过的：${[...pairs].join('，')}` : '今天没有人私聊'
  today.push(pairText)
  // Statements in turn, in the seat order st.py uses for today's nominations: each speaker hears everyone before them.
  const order = P.map((_, i) => (day - 1 + i) % P.length + 1)
  const s = [], said = []
  for (const p of order) {
    const x = await part('players', () => pAgent(p, `第${day}天：私聊时间结束，轮到你了。你可以回复私聊过你的人（每条≤100字），然后在全桌公开发言一次（≤150字：可以声明角色和信息、质疑或回应别人、提出处决方向；死亡玩家也可以发言）。返回 replies（[{to, text}]）、statement 和 note。`, `${p}号·第${day}天发言`, SAY, '白天'))
    if (!x) continue
    s.push(x); notes[p] = x.note; (x.replies || []).forEach(m => { if (P.includes(m.to) && m.to !== p) {
      whisper[m.to].push(`[第${day}天] ${p}号回复你：「${m.text}」`); whisper[p].push(`[第${day}天] 你回复${m.to}号：「${m.text}」`) } })
    if (x.statement) { const l = `${p}号发言：「${x.statement}」`; said.push(l); today.push(l) }
  }
  // Nominations, then each nominee's defence, then the votes, as at a real table (one nominee defends before the hands go up).
  const nm = (await part('players', () => parallel(P.map(p => () => pAgent(p, `第${day}天：所有人都发完言了。进入提名：按开头“你的处境”里的说明返回 nominate、slayerShot、speech、note。`, `${p}号·第${day}天提名`, NOMINATE, '白天'))))).filter(Boolean)
  nm.forEach(x => { notes[x.player] = x.note })
  // The nominations st.py will make, in its order: a living nominator, a nominee not yet nominated today.
  const byP = Object.fromEntries(nm.map(x => [x.player, x])), noms = [], taken = new Set()
  order.forEach(k => { const t = byP[k] && byP[k].nominate
    if (P.includes(t) && (table ? table.alive : P).includes(k) && !taken.has(t)) { taken.add(t); noms.push(byP[k]) } })
  const pleas = noms.map(x => `${x.player}号提名${x.nominate}号` + (x.speech ? `：「${x.speech}」` : ''))
  pleas.forEach(l => today.push(l))
  const df = noms.length ? (await part('players', () => parallel(noms.map(x => () => pAgent(x.nominate, `第${day}天：${x.player}号提名了你。投票前你可以公开为自己辩护一次（≤100字）。返回 defense 和 note。`, `${x.nominate}号·第${day}天辩护`, DEFEND, '白天'))))).filter(Boolean) : []
  df.forEach(x => { notes[x.player] = x.note; if (x.defense) { const l = `${x.player}号辩护：「${x.defense}」`; pleas.push(l); today.push(l) } })
  const v = noms.length ? (await part('players', () => parallel(P.map(p => () => pAgent(p, `第${day}天：提名和辩护结束，今天的提名依次是：${noms.map(x => `${x.player}号提名${x.nominate}号`).join('，')}。按开头“你的处境”里的说明返回 voteFor、onlyIfVotes、deadVoteOn、note。`, `${p}号·第${day}天投票`, VOTE, '白天'))))).filter(Boolean) : []
  v.forEach(x => { notes[x.player] = x.note })
  const intents = {}
  nm.forEach(x => { intents[x.player] = { nominate: x.nominate, slayerShot: x.slayerShot, voteFor: [], onlyIfVotes: null, deadVoteOn: null } })
  v.forEach(x => { intents[x.player] = { ...intents[x.player], voteFor: x.voteFor || [], onlyIfVotes: x.onlyIfVotes, deadVoteOn: x.deadVoteOn } })
  timeline.push({ who: 'players', when: `第${day}天`, whispers: w.map(x => ({ player: x.player, whispers: x.whispers })), statements: s.map(x => ({ player: x.player, replies: x.replies, statement: x.statement, note: x.note })),
    votes: Object.entries(intents).map(([p, it]) => ({ player: Number(p), ...it, speech: (byP[p] || {}).speech, defense: (df.find(x => x.player === Number(p)) || {}).defense, note: notes[p] })) })
  const cmd = () => `${ST} day - <<'EOF'\n${JSON.stringify(intents)}\nEOF`
  let dayCmd = cmd()
  let d = parse(await part('runner', () => runner(dayCmd, `第${day}天·结算`, '白天')), `day ${day}`)
  for (let tries = 0; d && (d.status === 'decide' || d.status === 'tally') && tries < 12; tries++) {
    if (d.status === 'tally') {
      // Votes are taken one nominee at a time with hands raised in public: before this one, those who would raise a hand see the earlier votes.
      const t = d, hs = (await part('players', () => parallel(t.ask.map(p => () => pAgent(p, `第${day}天投票进行中。今天到目前为止的提名和投票：\n${t.minutes.join('\n')}\n目前${t.block.player}号以${t.block.votes}票即将被处决。现在对${t.nominee}号投票，按你的投票意向你会对他举手${(table ? table.alive : P).includes(p) ? '' : '（用掉你的死人票）'}。你举手吗？返回 raise（true 举手，false 不举手）和 note。`, `${p}号·第${day}天对${t.nominee}号举手`, HAND, '白天'))))).filter(Boolean)
      hs.forEach(x => { notes[x.player] = x.note; const it = intents[x.player]
        if (!x.raise) { it.voteFor = (it.voteFor || []).filter(n => n !== t.nominee); if (it.deadVoteOn === t.nominee) it.deadVoteOn = null } })
      timeline.push({ who: 'players', when: `第${day}天对${t.nominee}号举手`, hands: hs.map(x => ({ player: x.player, raise: x.raise, note: x.note })) })
      dayCmd = cmd()
      d = parse(await part('runner', () => runner(dayCmd, `第${day}天·结算`, '白天')), `day ${day}`)
      continue
    }
    const x = await stAgent(`the day is being resolved by this command:\n${dayCmd}\nIt stopped at a decision that is yours: ${JSON.stringify(d)}.
Answer it as above, then run that same command again (exactly as given), and repeat until the status is not decide. Return: last = the final day command's stdout, verbatim; delivery = ''; summary (<=80 words).`, `说书人·第${day}天`, '白天')
    d = x && x.result
  }
  timeline.push({ who: 'driver', when: `第${day}天`, log: d && d.log })
  // Close the day: its minutes keep the engine's record plus every statement verbatim; tomorrow starts a fresh public record.
  const eng = (d && d.minutes) || [], k = eng.findIndex(l => !l.startsWith('宣布：'))
  const dawn = k < 0 ? eng : eng.slice(0, k), rest = k < 0 ? [] : eng.slice(k)
  minutes.push([`【第${day}天】`, ...dawn, pairText, ...said, ...pleas, ...rest].join('\n'))
  today = []
  if (!d || d.status !== 'night') { end = d ? d.status : 'stopped'; winner = d ? JSON.stringify(d.winner || '') : ''; if (d) absorb(d.delivery, false); log(`第${day}天结束于 ${end} ${winner}`); break }
  absorb(d.delivery, false); table = d.table || table  // the day's public events are already in the minutes
  r = d; night = d.night
}
log(`游戏结束：${end} ${winner}，共 ${day} 天`)
if (!timeline.length) {  // nobody played: nothing to audit or replay
  Object.entries(cost).forEach(([k, n]) => log(`output tokens · ${k}: ${n}`))
  return { reached: end, winner, days: day, cost, audit: `the game never reached night 1; asks returned ${JSON.stringify(r && { night: r.night, asks: r.asks })}`, replay: '', timeline }
}

phase('复盘')
const [audit, replay] = await part('review', () => parallel([
  () => agent(`You are an independent rules auditor for a just-finished 12-player Blood on the Clocktower: Trouble Brewing game run by the Clocktower engine (repository ${REPO}). Read the whole game: \`curl -s 127.0.0.1:7878/api/state\` (log with every decision, input, event and cited rule ids; view; told), \`${ST} grimoire\`, \`${ST} minutes\`, the Storyteller's notebook ${DIR}/st-notes.md, and the players' day intents in this timeline: ${JSON.stringify(timeline.filter(t => t.votes || t.hands || t.who === 'driver').map(t => ({ when: t.when, hands: t.hands, votes: t.votes && t.votes.map(x => ({ player: x.player, nominate: x.nominate, voteFor: x.voteFor, onlyIfVotes: x.onlyIfVotes, deadVoteOn: x.deadVoteOn, slayerShot: x.slayerShot })), driverLog: t.log })))}. Check every mechanical outcome against the pinned rules (specs/sources/, specs/ruleset-registry/rules/, specs/decisions.md): deaths, executions and vote counts, the information each player received (true unless drunk/poisoned or a registration applied), Spy registrations, the Butler, Virgin, Mayor, Soldier, Slayer, poisoning windows, the win. The votes were resolved by tools/simulation/st.py from the intents (a living player votes if the nominee is in voteFor, and with onlyIfVotes P only if P votes too; a dead player votes only on deadVoteOn; only players the engine lets vote; a player asked mid-vote (hands) who answered raise=false does not vote on that nominee): check each recorded vote matches the intents, and that no rule the engine cannot see was broken (a Butler voting without the Master). Classify each finding WRONG (cite the passage), QUESTIONABLE or COSMETIC, and say whether the fault is the engine, the grimoire app, the driver, or the Storyteller agent. Edit nothing. Return a concise Chinese report.`, { label: '规则审计', phase: '复盘', model: 'opus' }),
  () => agent(`为刚结束的一局12人《血染钟楼·暗流涌动》写一份完整复盘（中文 Markdown），写入 ${DIR}/replay.md，然后返回一段≤150字的摘要。
材料：魔典真相 \`${ST} grimoire\` 和 ${DIR}/setup.json；完整引擎记录 \`curl -s 127.0.0.1:7878/api/state\`（log 里每个决定、输入、事件及引用的规则；view.told 是每位玩家被私下告知的信息）；每天的公开纪要 \`${ST} minutes\`；说书人笔记 ${DIR}/st-notes.md；以及下面的流程记录（含每天的私聊、发言、提名投票意向、夜间选择和每位玩家的私人笔记）。
结构：1) 角色分配（真实角色、酒鬼以为的角色、阵营、座位图）；2) 逐夜逐日：说书人的选择和原因；每位玩家被告知了什么、真相是什么（中毒/醉酒/间谍登记造成的假信息要标出）；私聊（谁对谁说了什么，谁在撒谎）、发言要点、提名、投票、处决和死亡；3) 每位玩家的视角弧线：他们相信什么、怎么推理、哪里对哪里错，邪恶方如何伪装（用他们的笔记）；4) 胜负的关键转折点；5) 对引擎和魔典本身的观察（任何拒绝、停止、覆盖、回退）；6) 保真度检查（这局模拟像不像真人对局，逐条回答并举出处）：邪恶方有没有私下协作？间谍有没有把魔典信息传给恶魔？一共说了多少次谎、其中多少被识破？善良玩家有没有在多个可能的世界之间推理？有没有人根据他不可能知道的信息行动（对照他当时被告知的内容）？尽量完整，宁长勿漏，但不要编造材料里没有的东西。
流程记录：${JSON.stringify(timeline)}`, { label: '写复盘', phase: '复盘', model: 'opus' }),
]))
Object.entries(cost).forEach(([k, n]) => log(`output tokens · ${k}: ${n}`))
return { reached: end, winner, days: day, cost, audit, replay, timeline }
