---
name: social-deduction
description: Game-agnostic social-deduction knowledge that is not obvious from first principles - the community vocabulary (hard/soft claim, 悍跳, 倒钩, 归票, 抗推, double bluff), a few proven information and deception techniques, and 轮次 arithmetic (how many elimination rounds the majority has left for any number of kills per night, what a skipped elimination or a quiet night is worth). Use when playing, running or reviewing any hidden-role game (Blood on the Clocktower, Werewolf/狼人杀, Mafia, Avalon), alongside the game's own skill. Strategy advice, not a rule source for the engine.
---

# 身份推理游戏：术语、技巧与轮次

只写不显然的内容；一般的逻辑推理、说服和“要积极发言”之类不写。具体游戏的规则看它自己的技能（《血染钟楼》见 `botc-general`）。**全是建议，不是规则，也不是引擎的规则来源。**

## 1. 术语

- **硬声明 / 软声明**：硬声明给出完整身份和信息，可被核对也可被反驳；软声明只透露一部分（“我有信息”），留退路、能试探谁来认领或撞车，但别人难以据此行动。
- **撞车（对跳）**：两人认领同一唯一身份，至少一人在说谎。
- **悍跳**【狼人杀】：坏人冒充核心查验身份，模仿真查验者的逻辑正面压对方；先立住好人形象再推人，一被怀疑就推不动（小米游戏；TapTap）。
- **倒钩**：坏人投票出局自己暴露的同伙来换取信任（起点；bulbagarden）。
- **归票 / 分票 / 冲票**：有号召力的人把票集中到一个目标 / 好人票分散 / 坏人统一投票（17173）。
- **抗推**：好人被投出局，坏人白赚一轮（17173）。
- **双重伪装**：故意让人识破第一层假象，让他相信被“逼出来”的第二层是真的。每多一层“他知道我知道”风险都在增加，只在收益明确时用（MMW）。

## 2. 不显然的技巧

- **一致的谎言要按真角色的逻辑编**：先想真持有者会查谁、为什么，再报结果；谎中带一点无害的真话（werewolv.es meta；emma 2）。私下对不同人说的版本，以后必须还能拼成一个故事。
- **坏人的信任度要适中**：可疑到“夜里没被杀”显得正常，又不至于被处决；没靠行动赚来的信任看起来是假的（emma 2）。
- **同伙不要一致**：不要对每个同伙给同样的假判断，也不要刻意拉开距离（bulbagarden）。
- **攻击推理链的源头**，而不是结论（BotC 官方百科 Player Strategy）。
- **私聊的形状也是信息**：谁和谁私聊常是公开的；一对人私下频繁交谈、公开却互相怀疑，可能是同伙在演（3thanguy）。
- **单线秘密**：把一条秘密只告诉一个人，泄露了或你当晚就死，这个人可疑（3thanguy）。
- **代言**：把信息交给可信的人代为公布，自己不暴露（3thanguy）。
- **数声明**：认领数比公开名额多，有人说谎；少，有人在藏。撞车时先观察谁先退让、和谁谈过之后退让，往往比当面对质更有用（3thanguy）。
- **看票不看脸**：投票记录和“投票与自己推理是否一致”比发言、语气、肢体语言可靠；坏人很少给自己同伙投下决定性一票（MMW；Nathenson）。

## 3. 轮次

“轮次”指好人还剩几次投票淘汰的机会（用法同 zh-wiki-soldier“提示与技巧”：平安夜“给了善良阵营玩家更多可以处决的轮次”）。

**算法**：从当前白天起，假设此后每次淘汰都错、每晚坏人都杀满，逐步走到坏人获胜；途经的白天数就是剩余轮次，最后一个是“必须打中”的白天，可犯错次数 = 轮次 − 1。

**公式**：白天至多淘汰 1 人，每晚至多死 m 人，存活降到 K 人坏人获胜。白天开始时 N 人存活：

> 剩余轮次 = ⌊(N − K − 1)/(m + 1)⌋ + 1　（m = 1 时 = ⌊(N − K + 1)/2⌋）

- **不淘汰**：下一个白天从 N − m 开始。当 (N − K − 1) 除以 (m + 1) 余数等于 m 时不损失轮次，否则损失一轮。m = 1、K = 2：N 偶数免费，N 奇数丢一轮。
- **少死一人**（平安夜、复活）赚 1/(m + 1) 轮，**多死一人**亏 1/(m + 1) 轮；是否凑成整轮，代回公式看下一个白天的人数。m = 1 时一个平安夜是半轮。
- 每晚死亡数不固定（蓄力、条件触发）时，不套公式，按算法逐步走，把对方的每种选法都走一遍。
- 已用穷举核对：K = 1–3、m = 1–3、N ≤ 24 时公式与逐步模拟一致。

**核对（m = 1，K = 2）**：N = 12 → 白天从 12、10、8、6、4 人开始，5 轮；N = 11 → 11、9、7、5、3，5 轮；12 人时不处决 → 11 人，仍 5 轮；11 人时不处决 → 10 人，只剩 4 轮。平安夜：12 → 错杀 11 → 夜杀 10 → 错杀 9 → 平安夜 9，从 9 起还有 4 轮，合计 6 轮，多一轮。

**《血染钟楼》中的参数**（读能力原文，不凭记忆）：
- 每天至多处决一次，可以不处决（zh-wiki-rules-summary；en-wiki-glossary）；剩两名存活玩家时邪恶胜，K = 2（同上）。
- 小恶魔 m = 1，首夜不杀，所以第一天从全部玩家数起：12 人局 5 轮（zh-wiki-imp）。沙巴洛斯 m = 2，且可能反刍一名死者（zh-wiki-shabaloth）。珀可以不杀、下次杀三人（zh-wiki-po），要逐步走。僵怖只在当天无人死亡时才杀（zh-wiki-zombuul）：每天恰好少一人，轮次 = N − K，不处决总要花一轮；它“被当作死亡”时要按真实存活人数算。
- 镇长：三人存活且当天不处决则镇长的阵营胜（zh-wiki-mayor），三人的白天对好人未必必须打中；红唇女郎：存活 ≥ 5 时恶魔死亡，她接任，打中了也还没赢（zh-wiki-scarletwoman）；圣徒被处决即输（zh-wiki-saint）；贞洁者触发的处决就是当天那次（en-wiki-virgin）。

**怎么用（建议）**：好人每天先报“几人、几轮、能错几次”；不淘汰免费的白天可以等信息，否则别拖；轮次富余时用处决换信息，紧张时只处决最像恶魔的。坏人在“不淘汰要花一轮”的白天制造平票就赚一轮，在“不淘汰免费”的白天要推动错杀；故意少杀（攻击死人）支撑伪装要付 1/(m + 1) 轮。

出处（社区）：emma 2 <https://emmaonclocktower.substack.com/p/clocktower-for-dummies-part-2-the>；Nathenson <https://bloodontheclocktower.com/blogs/news/blood-on-the-clocktower-is-a-strategy-game>；BotC 官方百科 Player Strategy <https://wiki.bloodontheclocktower.com/Player_Strategy>；3thanguy <https://3thanguy7aov.substack.com/p/some-thoughts-on-blood-on-the-clocktower>；MMW <https://markmywords.substack.com/p/resistance-and-avalon-strategy-analysis>；werewolv.es meta <https://werewolv.es/mafia-game-tips-understanding-your-groups-meta-game>；bulbagarden <https://bulbagarden.net/threads/a-players-guide-to-mafia-take-2.298610/>；小米游戏 <https://game.xiaomi.com/viewpoint/1543958016_1763964256113_149>；TapTap <https://www.taptap.cn/moment/153915850376610812>；起点 <https://m.qidian.com/chapter/1038453302/786868456/>；17173 <https://news.17173.com/bc/content/04212021/170503754.shtml>。
