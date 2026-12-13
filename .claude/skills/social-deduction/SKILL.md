---
name: social-deduction
description: Game-agnostic basics of hidden-role / social-deduction games (Blood on the Clocktower, Werewolf/狼人杀, Mafia, Avalon, Secret Hitler) - how to deceive consistently (bluffs, double bluffs, when to reveal or hide), how information spreads and how to read it (hard and soft claims, timing, whispers, who talked to whom, votes, counting claims against known numbers), and 轮次 (how many elimination rounds the uninformed majority has left and what a wrong or skipped elimination costs, for any number of kills per night), with rounds.md for the worked arithmetic. Use when playing, running or reviewing any such game, alongside the game's own skill (e.g. botc-general). Strategy advice, not a rule source for the engine.
---

# 身份推理游戏的通用方法

这是一套通用方法，适用于任何“少数知情的坏人藏在多数不知情的好人中”的游戏。

- **具体游戏的规则看各自的技能**：《血染钟楼》见 `botc-general` 和 `botc-<剧本>` 技能。规则以那个游戏的规则为准。
- **本技能全是策略建议，不是规则，也不是引擎的规则来源。**
- **出处**：建议后面括注的是社区教程，链接列在文末。没有括注的是本技能自己的总结。
- **游戏专属标注**：标【狼】的只适用于狼人杀类游戏，标【阿】的只适用于阿瓦隆，标【希】的只适用于《秘密希特勒》。

## 1. 信息：怎么读

### 1.1 来源分级
- **规则给的信息**：游戏机制直接告诉你的。它可能被规则允许的效果扭曲，但它不是谁编出来的。
- **公开机制产生的事实**：投票、淘汰、谁死了、谁的能力公开触发了。所有人都看到，没人能改。
- **玩家的话**：只是“某人这么说”。它不能直接排除任何可能，只有和前两类对得上时才有分量（emma 1）。
- **重行动、轻言辞**：投票记录比发言更能反映阵营；发言的价值在于，公开表态后，他接下来怎么投票就好预测了（MMW）。

### 1.2 硬声明和软声明
- **硬声明**：说出完整身份和全部信息，例如“我是 X，第一晚得知 A 和 B 中有一个是 Y”。它可以被核对，也可以被反驳。好人的硬声明是在给全队交材料；坏人的硬声明是在冒险，换取信任。
- **软声明**：只透露一部分，例如“我有信息”“我是不会被夜杀的那类”。它留有退路，可以试探谁会来认领、谁会来撞。代价是别人很难据此做决定。
- **读别人的声明**：问三件事。他为什么在这个时候说？说的内容能不能被核对？他接下来的行动和声明一致吗？
- **链式推理**：先假设一个声明为真，顺着推下去，推出矛盾就说明它是假的。两个声明冲突时，两条链都推一遍再比较。要推翻一条链，就攻击它的源头，而不是结论（BotC 官方百科 Player Strategy）。

### 1.3 时机
- **早说**：信息越早公开越早有用，也更难被后来者“抢先认领”。代价是你成了靶子。
- **晚说**：保护自己，也能看谁先来冒认。代价是你可能还没说就被淘汰了，信息跟着丢掉。**在你可能出局之前，一定要把信息交出去。**
- **留意别人的时机**：一个关键信息拖到对说话者有利的时刻才拿出来，要追问为什么之前不说。证词在压力下变了，要特别注意。不要让人悄悄改写自己说过的话（werewolv.es 指南）。

### 1.4 私聊，以及谁和谁说话
- 私聊的内容别人听不到，但“谁和谁私聊了”常常是公开的。这本身就是信息。
- **一对人私下频繁交谈、公开却互相怀疑**，可能是同伙在演戏（3thanguy）。
- **试探法**：把一条秘密只告诉一个人。如果信息泄露了，或者你当晚就被杀了，这个人可疑（3thanguy）。
- **代言**：把你的信息交给一个可信的人代为公布，你自己就不会暴露（3thanguy；BotC 官方百科 Player Strategy）。
- 私下的、无法核对的声明要打折扣：私聊渠道最容易被滥用（MMW）。

### 1.5 投票
- **看三样东西**：谁在什么时候上票、谁在最后一刻改票、谁的投票和他自己说的推理相反。对每一票都问“他为什么这样投”（bulbagarden；Nathenson）。
- **坏人很少给自己同伙投下决定性的那一票**。如果有人一路推某人却在关键票缩手，要追问（Nathenson）。
- **【狼】** 票型比发言更能看出阵营（smzdm）。
- 不要过度解读举手的先后。单张票是模糊的，要看整局的模式（3thanguy）。

### 1.6 数声明
- 把公开的身份数量（每类身份各几人）和声明对上：
  - 数量刚好对上，说明声明者大多是真的；
  - 认领的人比名额多，说明有人在说谎；
  - 认领的人比名额少，说明有人在藏。
  - 两人认同一个唯一身份，至少一人在说谎（BotC 官方百科 Player Strategy；3thanguy）。
- 撞车时，不必立刻对质。看两人之后的行为：谁先退让、和谁谈过之后退让，往往比当面质问更说明问题（3thanguy）。

### 1.7 “世界”推理
- 列出几种可能的世界。每个世界写明：谁是坏人、谁在说谎、谁的信息被扭曲了。
- 用所有已知事实逐一检查每个世界，排除不相容的世界（emma 1）。
- 一个有效的信息，往往是“A 或 B 或 C”，而不是一个结论。把每种解释都写出来。
- **确认比冲突更有用**：确认一个好人，能直接缩小嫌疑范围；冲突通常还要靠一次淘汰或第三个来源来解开（emma 1）。

## 2. 欺骗：怎么说谎

### 2.1 一致的谎言
- **提前编好**：一个伪装身份、一个备用身份，以及“之前为什么那样做”的解释（bulbagarden；Behind the Curtain #3）。
- **按真角色的逻辑来编**：如果你冒充查验类身份，先想清楚真的持有者会查谁、为什么查，再按这个逻辑报结果（werewolv.es meta）。
- **谎中带真**：给一些无害的真信息来换取信任。不确定你冒充的身份怎么运作时，私下问主持人（BotC 官方百科 Player Strategy；emma 2）。
- **记账**：把你对每个人说过的话都写在笔记里。私下对不同的人说了不同版本，以后这些版本必须还能拼成一个故事。
- **少说比说错安全**：靠省略来误导，比直接撒谎更难被抓（werewolv.es 指南）。改变立场要有新的信息作理由，不能只是为了圆谎。

### 2.2 伪装和反伪装
- **伪装（bluff）**：冒充一个不在场、或不会被戳穿的身份。最安全的是“没人能来撞”的身份；最有用的是能解释你行为的身份。
- **撞车**：故意冒认一个在场好人的身份，让你们两个都显得不可靠，或者把淘汰引到他身上。适合可以牺牲的坏人，不适合核心的坏人（3thanguy；emma 2）。
- **好人也可以伪装**：冒充坏人想先杀的身份，替真正的持有者挡刀（Nerdist；BotC 官方百科）。
- **双重伪装（double bluff）**：故意让人“识破”一层假象，让他相信藏在后面的第二层就是真相。比如先软声明一个身份，再“被逼着”交代另一个身份。别人会更相信被逼出来的那个。
  - 只在有明确收益时用。每多一层“他知道我知道”，风险都在增加，而价值主要在于用了暗中知道的信息却不暴露来源（MMW）。
- **【狼】悍跳**（坏人冒充核心查验身份）：
  - 模仿真查验者的发言逻辑，正面压对方（小米游戏）。
  - 先立住好人形象再推人；一旦被怀疑，推人就失效了（TapTap）。
  - 推票不要太狠，言行要一致（TapTap）。

### 2.3 什么时候亮，什么时候藏
- **好人亮身份**：
  - 信息足以改变当天的决定时，亮；
  - 自己可能出局之前，亮；
  - 需要队友为你作证时，亮。
- **好人藏身份**：
  - 身份越强，越要防夜里被针对；
  - 信息需要多晚积累才有用时，先藏。
- **坏人的信任度要适中**：可疑到“夜里没被杀”显得很正常，又不至于被淘汰。没有靠行动赚来的信任，看起来是假的（emma 2）。
- **坏人保持发言**：沉默的坏人最先被怀疑。有一个声明的身份，比什么都不说活得更久（Behind the Curtain #3）。
- **同伙之间**：
  - 不要在每个同伙身上给出同样的假判断（bulbagarden）。
  - 不要刻意拉开距离，拉得太明显反而像演的（bulbagarden）。
  - 不要死保已经暴露的同伙；必要时可以投他出局，这叫“倒钩”（起点；smzdm）。

## 3. 轮次

“轮次”指好人还剩几次淘汰机会。按最坏情况算：此后每次淘汰都错、每个夜晚坏人都杀满。

- **每晚至多死 m 人、存活人数降到 K 时坏人获胜**：白天开始时有 N 人存活，剩余轮次 = ⌊(N − K − 1)/(m + 1)⌋ + 1，含最后一个“必须打中”的白天。
- **m = 1、K = 2 时**：剩余轮次 = ⌊(N − 1)/2⌋。例如 N = 12 时，剩余的白天从 12、10、8、6、4 人开始。
- **不淘汰的代价**：m = 1、K = 2 时，N 为偶数，不淘汰不损失轮次；N 为奇数，损失一轮。
- **平安夜**：一个平安夜是半轮。
- **每晚死亡人数不固定时**：一夜杀多人，或要满足条件才杀，就按最坏情况逐步走一遍。

推导、核对表、各种变体，以及好人和坏人各自怎么用，见 [rounds.md](rounds.md)。

## 4. 社交与说服

- **把推理留在桌上**：
  - 说清楚你相信哪个“世界”，以及什么证据会改变你的看法。
  - 留下你的嫌疑排序和理由，这样你出局后它们还在（werewolv.es 指南）。
- **发言顺序**：先表态，再给身份，最后讲理由。不要发誓，不要煽情；逻辑没闭合就直说不确定（smzdm）。
- **主动**：问问题，要求别人解释他的怀疑。沉默的好人阵营正中坏人下怀；牵强的推理是危险信号（Nerdist）。
- **指控的分寸**：指控别人显得可疑，但从不指控任何人更可疑；和别人意见过于一致的人，看起来像是一伙的（UltraBoardGames）。
- **让关键的人混在人群里**：每个好人都投得准，掌握信息的那个人就不显眼（【阿】MMW）。
- **公平**：不要拿“他是现实中的谁”或打字习惯这类游戏外的东西当证据（werewolv.es meta）。

## 5. 常见错误

- 消极，比如“我只是个普通人”；把“和大多数人意见不同”当成坏人的证据；不留任何推理就出局（werewolv.es 指南）。
- 盯死一个人；因为“他投了我”就投他；从没有证明的前提出发推理（bulbagarden）。
- 迷信肢体语言或语气，尤其在线上。要看的是信息能不能拼在一起（werewolv.es 指南；Nerdist；Behind the Curtain #3）。
- 把信息当成事实，而不是待检验的假设（Behind the Curtain #3）。
- 好人为了“好玩”说出伤害自己阵营的谎（【希】tartanllama）。
- “我不会玩，你们投我吧”，等于白送坏人一轮（smzdm）。
- 坏人放弃：只要还没输，就还有翻盘的可能，死人也一样（BotC 官方百科 Player Strategy）。

## 出处（社区教程，非规则）

- emma 1、emma 2：<https://emmaonclocktower.substack.com/p/clocktower-for-dummies-part-1-concepts>、<https://emmaonclocktower.substack.com/p/clocktower-for-dummies-part-2-the>
- Behind the Curtain #3：<https://bloodontheclocktower.com/blogs/news/behind-the-curtain-3-strategy-beginner-intermediate-and-advanced>
- Nathenson：<https://bloodontheclocktower.com/blogs/news/blood-on-the-clocktower-is-a-strategy-game>
- BotC 官方百科 Player Strategy：<https://wiki.bloodontheclocktower.com/Player_Strategy>
- 3thanguy：<https://3thanguy7aov.substack.com/p/some-thoughts-on-blood-on-the-clocktower>
- MMW（Resistance/Avalon）：<https://markmywords.substack.com/p/resistance-and-avalon-strategy-analysis>
- werewolv.es 指南：<https://werewolv.es/the-ultimate-werewolf-online-strategy-guide>；werewolv.es meta：<https://werewolv.es/mafia-game-tips-understanding-your-groups-meta-game>
- bulbagarden（Mafia）：<https://bulbagarden.net/threads/a-players-guide-to-mafia-take-2.298610/>
- Nerdist：<https://nerdist.com/article/how-to-be-the-best-werewolf-player-ever/>
- UltraBoardGames：<https://ultraboardgames.com/lupus-in-tabula/tips.php>
- tartanllama（Secret Hitler）：<https://secrethitler.tartanllama.xyz/>
- smzdm：<https://post.smzdm.com/p/a70kxel9/>；小米游戏：<https://game.xiaomi.com/viewpoint/1543958016_1763964256113_149>；TapTap：<https://www.taptap.cn/moment/153915850376610812>；起点（术语）：<https://m.qidian.com/chapter/1038453302/786868456/>；17173（术语）：<https://news.17173.com/bc/content/04212021/170503754.shtml>
