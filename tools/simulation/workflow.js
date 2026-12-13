export const meta = {
  name: 'tb-12-player-game',
  description: 'Simulate a 12-player Trouble Brewing game in the grimoire: an Opus Storyteller, one Sonnet agent per player fed point-in-time info, private whispers; then audit and write a full replay',
  phases: [{ title: '开局' }, { title: '夜晚' }, { title: '白天' }, { title: '复盘' }],
}
const DIR = args.dir
const ST = `SIM_DIR=${DIR} python3 /Users/apple/Documents/deus-ex-fiasco/tools/simulation/st.py`
// The texts of the skills botc-general, botc-<script> and (optional) social-deduction, pushed into every prompt: players read no files.
const BRIEF = `=== 通用说明 ===\n${args.general}\n=== 本剧本说明 ===\n${args.script}` + (args.deduction ? `\n=== 推理与欺骗的通用方法 ===\n${args.deduction}` : '')
const P = [1,2,3,4,5,6,7,8,9,10,11,12]
const know = {}; const notes = {}; P.forEach(p => { know[p] = []; notes[p] = '' })
const timeline = []
const tell = (p, line) => know[p].push(line)
const tellAll = line => P.forEach(p => tell(p, line))

function deliver(r, when) {
  let d = null
  try { d = JSON.parse(r.delivery) } catch (e) { log(`delivery parse failed at ${when}`); return }
  ;(d.public || []).forEach(l => tellAll(`【公开】${l}`))
  Object.entries(d.private || {}).forEach(([p, lines]) => lines.forEach(l => tell(Number(p), `【说书人私下告诉你】${l}`)))
  timeline.push({ when, delivered: d })
}

const STR = { type: 'object', properties: {
  summary: { type: 'string' },
  asks: { type: 'array', items: { type: 'object', properties: { player: { type: 'integer' }, ask: { type: 'string' } }, required: ['player', 'ask'] } },
  reached: { type: 'string', enum: ['night', 'day', 'over', 'stopped'] },
  winner: { type: 'string' }, delivery: { type: 'string' } }, required: ['summary', 'asks', 'reached', 'winner', 'delivery'] }
const MSGS = { type: 'array', items: { type: 'object', properties: { to: { type: 'integer' }, text: { type: 'string' } }, required: ['to', 'text'] } }
const WHISPER = { type: 'object', properties: { whispers: MSGS, note: { type: 'string' } }, required: ['whispers', 'note'] }
const SAY = { type: 'object', properties: { replies: MSGS, statement: { type: 'string' }, note: { type: 'string' } }, required: ['replies', 'statement', 'note'] }
const VOTE = { type: 'object', properties: {
  nominate: { type: ['integer', 'null'] }, voteFor: { type: 'array', items: { type: 'integer' } },
  slayerShot: { type: ['integer', 'null'] }, speech: { type: 'string' }, note: { type: 'string' } },
  required: ['nominate', 'voteFor', 'slayerShot', 'speech', 'note'] }
const NIGHT = { type: 'object', properties: { choice: { type: 'string' }, note: { type: 'string' } }, required: ['choice', 'note'] }

const base = p => `${BRIEF}\n\n你在一局12人《血染钟楼·暗流涌动》（Trouble Brewing）中扮演 ${p}号玩家（座位1到12围成一圈，12号与1号相邻）。
不要运行任何命令、不要读取任何文件：你知道的一切就是下面这些，按时间顺序。
像一个认真的真人玩家那样玩，完全按你的角色和阵营行事：善良玩家要找出并处决恶魔，可以坦白也可以出于策略隐藏身份；邪恶玩家知道队友，要伪装（恶魔可用说书人给的伪装角色）、撒谎、误导、保护恶魔。你得到的信息可能因中毒或醉酒而是假的。私聊的内容别人听不到，但全桌会看到谁和谁私聊了。
=== 你到目前为止知道的一切 ===
${know[p].join('\n') || '（暂无）'}
=== 你之前留给自己的私人笔记 ===
${notes[p] || '（无）'}`
const pAgent = (p, task, label, schema) => agent(`${base(p)}\n\n=== 现在 ===\n${task}`, { label, phase: label.includes('夜') ? '夜晚' : '白天', schema, model: 'sonnet' }).then(x => x && ({ player: p, ...x }))

const stBase = `${BRIEF}\n\nYou are the Storyteller of a 12-player Blood on the Clocktower: Trouble Brewing game run in the grimoire (server at 127.0.0.1:7878, already running: never start or stop it, never edit repository files). Players are numbered 1-12 (p1..p12). Setup: ${DIR}/setup.json.
Use ONLY this helper: \`${ST} status\` (phase, pending decisions with ids, last events), \`${ST} grimoire\` (the truth), \`${ST} answer ID 'JSON'\`, \`${ST} override 'JSON'\` (needs reason, replaces, change), \`${ST} branch SEQ\` (Go back; avoid it once players have been told something on the abandoned branch, because what they heard cannot be unsaid), \`${ST} deliver\`. When the Spy looks at the Grimoire, the helper snapshots the actual Grimoire for them at that moment; if you show a drunk or poisoned Spy a false Grimoire (answer False), first run \`${ST} spyfake '<the false Grimoire you show>'\`. For answer JSON shapes grep /Users/apple/Documents/deus-ex-fiasco/tests/fixtures/tb/*.yaml for the prompt type, or read crates/rulesets/src/tb/vocabulary/. The engine decides mechanics and refuses illegal answers: read its diagnostics and answer legally. If it stops (blocked / unsupported), decide as a real Storyteller would (override with a reason, or Go back) and record why.
Keep your notebook at ${DIR}/st-notes.md: read it first, append every Storyteller choice and why (false info for the Drunk/poisoned, how the Spy registers, the bluffs, the numbers you chose), so later Storyteller turns stay consistent. Be a fair, experienced Storyteller aiming for a close, fun game. A player's choice comes only from that player's answer given to you; never invent one. Decisions that are yours (DeliveryConfirmation, StorytellerDecision, info for drunk/poisoned players, registrations) you make.
As the very last command before you return, run \`${ST} deliver\` exactly once and put its whole output, verbatim, in the field delivery (it is what the players now learn, point-in-time; do not run it at any other time).
Return: summary (<=150 words: what happened in this stretch, what you chose and why); asks (every player you now need a choice from tonight, with the exact words you say to them in Chinese, e.g. "请选择一名玩家：他今晚中毒" — include the Drunk acting as their believed character; empty if none); reached ('night' when waiting on asks, 'day' when the next decision is the day's nominations and nothing needs asking, 'over' when a team has won and the win is announced, 'stopped' if you could not continue); winner ('' unless over); delivery.`
const stCall = (task, label, ph) => agent(`${stBase}\n\nNow: ${task}`, { label, phase: ph, schema: STR, model: 'opus' })

phase('开局')
let r = await stCall(`the game was just created. Advance night 1 through decisions that need no player's choice and stop at the first decision that needs one; return asks for every player choice of night 1.`, '说书人·开局', '开局')
deliver(r, '开局'); timeline.push({ who: 'ST', when: '开局', summary: r.summary })
let night = 1, day = 0, guard = 0
while (guard++ < 45) {
  if (r.reached === 'over' || r.reached === 'stopped') break
  if (r.asks && r.asks.length) {
    const asks = r.asks
    const ans = (await parallel(asks.map(a => () => pAgent(a.player, `第${night}夜，说书人唤醒你，对你说：「${a.ask}」\n返回 choice（用玩家号表达，比如 "3" 或 "3,7"）和 note（更新后的私人笔记，≤400字，写下你真实的判断和计划）。`, `${a.player}号·第${night}夜`, NIGHT).then(x => x && ({ ...x, ask: a.ask }))))).filter(Boolean)
    ans.forEach(x => { notes[x.player] = x.note; tell(x.player, `【你在第${night}夜的行动】说书人问「${x.ask}」，你选择了 ${x.choice}`) })
    timeline.push({ who: 'players', when: `第${night}夜`, answers: ans.map(x => ({ player: x.player, ask: x.ask, choice: x.choice, note: x.note })) })
    r = await stCall(`players answered: ${JSON.stringify(ans.map(x => ({ player: x.player, asked: x.ask, choice: x.choice })))}. Enter each choice when the engine asks for it, make your own Storyteller decisions and deliver the information, and continue until a decision needs a player choice you do not have, or the day's nominations are next (stop there), or the game is over.`, `说书人·第${night}夜`, '夜晚')
    deliver(r, `第${night}夜`); timeline.push({ who: 'ST', when: `第${night}夜`, summary: r.summary })
    continue
  }
  if (r.reached !== 'day') break
  day++
  phase('白天')
  // 1. whispers
  const w = (await parallel(P.map(p => () => pAgent(p, `第${day}天白天开始了。先是私聊时间：你可以私下找最多2名玩家各说一段话（≤100字），用来交换信息、试探、结盟、撒谎或隐藏身份；也可以不私聊。返回 whispers（[{to, text}]）和 note（更新后的私人笔记，≤400字）。`, `${p}号·第${day}天私聊`, WHISPER)))).filter(Boolean)
  w.forEach(x => { notes[x.player] = x.note })
  const pairs = new Set()
  w.forEach(x => (x.whispers || []).slice(0, 2).forEach(m => { if (P.includes(m.to) && m.to !== x.player) {
    tell(m.to, `【私聊·第${day}天】${x.player}号悄悄对你说：「${m.text}」`); tell(x.player, `【私聊·第${day}天】你悄悄对${m.to}号说：「${m.text}」`)
    pairs.add([x.player, m.to].sort((a, b) => a - b).join('号和') + '号') } }))
  pairs.forEach(pr => tellAll(`【公开】[第${day}天] ${pr}私下交谈了`))
  // 2. replies + public statements
  const s = (await parallel(P.map(p => () => pAgent(p, `第${day}天：私聊时间结束。你可以回复私聊过你的人（最多2条，≤100字），然后在全桌公开发言一次（≤150字：可以声明角色和信息、质疑别人、提出处决方向；死亡玩家也可以发言）。返回 replies（[{to, text}]）、statement 和 note（≤400字）。`, `${p}号·第${day}天发言`, SAY)))).filter(Boolean)
  s.forEach(x => { notes[x.player] = x.note; (x.replies || []).slice(0, 2).forEach(m => { if (P.includes(m.to) && m.to !== x.player) {
    tell(m.to, `【私聊·第${day}天】${x.player}号回复你：「${m.text}」`); tell(x.player, `【私聊·第${day}天】你回复${m.to}号：「${m.text}」`) } }) })
  s.forEach(x => tellAll(`【公开】[第${day}天] ${x.player}号发言：${x.statement}`))
  // 3. nominations and votes
  const v = (await parallel(P.map(p => () => pAgent(p, `第${day}天：所有人都发完言了。进入提名和投票。返回：
- nominate：你要提名的玩家号（只有存活玩家能提名；每天每人最多提名一次、每人最多被提名一次；不提名填 null）
- voteFor：如果这些玩家被提名，你会举手投票处决的玩家号列表（你若已死亡，只有一张一次性的死人票，投出就没了）
- slayerShot：只有当你要在白天公开宣称自己是杀手并对某人开枪时填目标号，否则 null
- speech：提名或投票时你想公开说的一句话（可为空）
- note：更新后的私人笔记（≤400字）`, `${p}号·第${day}天投票`, VOTE)))).filter(Boolean)
  v.forEach(x => { notes[x.player] = x.note; if (x.speech) tellAll(`【公开】[第${day}天] ${x.player}号说：${x.speech}`) })
  timeline.push({ who: 'players', when: `第${day}天`, whispers: w.map(x => ({ player: x.player, whispers: x.whispers })), statements: s.map(x => ({ player: x.player, replies: x.replies, statement: x.statement, note: x.note })), votes: v.map(x => ({ player: x.player, nominate: x.nominate, voteFor: x.voteFor, slayerShot: x.slayerShot, speech: x.speech, note: x.note })) })
  r = await stCall(`it is day ${day}. The players' intents (player, nominate, voteFor = players they would vote to execute, slayerShot, speech): ${JSON.stringify(v.map(x => ({ player: x.player, nominate: x.nominate, voteFor: x.voteFor, slayerShot: x.slayerShot, speech: x.speech })))}. Their public statements: ${JSON.stringify(s.map(x => ({ player: x.player, statement: x.statement })))}.
Run the day as a real Storyteller would: first any Slayer shots claimed, in seat order (the engine knows whether the shooter is really the Slayer). Then open nominations and take the nominations in seat order (a player nominates at most once a day and is nominated at most once a day; skip nominations the engine refuses; the dead cannot nominate). For each, the voters are the players whose voteFor contains the nominee: alive players, plus dead players who still have their vote token (a dead player who votes spends it); the Butler votes only if their Master votes in that same vote. Then close nominations (the engine resolves the execution), deliver what follows, start the night, and stop at the first decision that needs a player's choice; return asks for every player choice of that night. If the game ends, finish announcing it.`, `说书人·第${day}天`, '白天')
  deliver(r, `第${day}天`); timeline.push({ who: 'ST', when: `第${day}天`, summary: r.summary })
  night = day + 1
}
log(`游戏结束：${r.reached} ${r.winner}，共 ${day} 天`)

phase('复盘')
const [audit, replay] = await parallel([
  () => agent(`You are an independent rules auditor for a just-finished 12-player Blood on the Clocktower: Trouble Brewing game run by the Clocktower engine (repository /Users/apple/Documents/deus-ex-fiasco). Read the whole game: \`curl -s 127.0.0.1:7878/api/state\` (log with every decision, input, event and cited rule ids; view; told), \`${ST} grimoire\`, \`${ST} public\`, the Storyteller's notebook ${DIR}/st-notes.md, and the players' day intents in this timeline: ${JSON.stringify(timeline.filter(t => t.votes).map(t => ({ when: t.when, votes: t.votes.map(x => ({ player: x.player, nominate: x.nominate, voteFor: x.voteFor, slayerShot: x.slayerShot })) })))}. Check every mechanical outcome against the pinned rules (specs/sources/, specs/ruleset-registry/rules/, specs/decisions.md): deaths, executions and vote counts, the information each player received (true unless drunk/poisoned or a registration applied), Spy registrations, the Butler, Virgin, Mayor, Soldier, Slayer, poisoning windows, the win. Also check the Storyteller agent turned the players' intents into votes faithfully and broke no rule the engine cannot see (a dead player voting twice, a Butler voting without the Master). Classify each finding WRONG (cite the passage), QUESTIONABLE or COSMETIC, and say whether the fault is the engine, the grimoire app, or the Storyteller agent. Edit nothing. Return a concise Chinese report.`, { label: '规则审计', phase: '复盘', model: 'opus' }),
  () => agent(`为刚结束的一局12人《血染钟楼·暗流涌动》写一份完整复盘（中文 Markdown），写入 ${DIR}/replay.md，然后返回一段≤150字的摘要。
材料：魔典真相 \`${ST} grimoire\` 和 ${DIR}/setup.json；完整引擎记录 \`curl -s 127.0.0.1:7878/api/state\`（log 里每个决定、输入、事件及引用的规则；view.told 是每位玩家被私下告知的信息）；公开记录 \`${ST} public\`；说书人笔记 ${DIR}/st-notes.md；以及下面的流程记录（含每天的私聊、发言、提名投票意向、夜间选择和每位玩家的私人笔记）。
结构：1) 角色分配（真实角色、酒鬼以为的角色、阵营、座位图）；2) 逐夜逐日：说书人的选择和原因；每位玩家被告知了什么、真相是什么（中毒/醉酒/间谍登记造成的假信息要标出）；私聊（谁对谁说了什么，谁在撒谎）、发言要点、提名、投票、处决和死亡；3) 每位玩家的视角弧线：他们相信什么、怎么推理、哪里对哪里错，邪恶方如何伪装（用他们的笔记）；4) 胜负的关键转折点；5) 对引擎和魔典本身的观察（任何拒绝、停止、覆盖、回退）。尽量完整，宁长勿漏，但不要编造材料里没有的东西。
流程记录：${JSON.stringify(timeline)}`, { label: '写复盘', phase: '复盘', model: 'opus' }),
])
return { reached: r.reached, winner: r.winner, days: day, audit, replay }
