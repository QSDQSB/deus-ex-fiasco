---
name: botc-general
description: General Blood on the Clocktower (血染钟楼) guide for any script - game flow, nominations and executions, win conditions, true and false information (drunk, poisoned, registering), "worlds" reasoning, strategy for the Storyteller, good players, the Demon and Minions, private and public talk, and the discipline of a simulated game. Use when playing, storytelling, simulating or reviewing any Clocktower game; load the script skill (botc-<script>, e.g. botc-trouble-brewing) and social-deduction with it. Agent guidance, not a rule source for the engine.
---

# 《血染钟楼》通用技能

适用于任何剧本；各剧本的角色、配置和逐角色提示见对应的剧本技能（`botc-<剧本>`，如 `botc-trouble-brewing`）；欺骗、读信息和轮次计算的通用方法见 `social-deduction` 技能。社区教程里的心得（善良、邪恶、说书人、残局、新手常犯的错）在同目录的 [community.md](community.md)。

**本技能不是规则来源，也不是引擎的规则来源。** 规则陈述后面括注所依据的固定来源页面（`specs/sources/`）；第 3 节的策略和第 4 节的模拟纪律是建议和本项目的约定，不是游戏规则。引擎与固定文本是权威；本技能与引擎不一致时，以引擎为准，并把不一致记下来。

## 1. 游戏流程

**引擎执行规则，是规则的权威；本节只用于帮你了解流程。** 与引擎不一致时，以引擎为准。

- **设置**：每人秘密得到一个角色；善良阵营 = 镇民 + 外来者，邪恶阵营 = 爪牙 + 恶魔。镇民、外来者、爪牙的数量是公开的；有些角色会在设置时改动这些数量（en-wiki-setup、en-wiki-character-types）。
- **首个夜晚**：游戏从夜晚开始。七人及以上时，爪牙得知谁是恶魔；恶魔得知爪牙是谁，并看到三个不在场的善良角色，可用于伪装（en-wiki-glossary、zh-wiki-rules-summary）。首个夜晚之后才可以谈论自己的角色（en-wiki-glossary）。
- **夜晚**：说书人按夜晚顺序唤醒角色。夜里不要谈论当晚的事（zh-wiki-rules-summary）。天亮时只宣布谁死了（或无人死亡），不说原因（en-wiki-abilities、zh-wiki-rules-summary）。
- **白天**：可以公开发言，也可以私聊，想说什么都可以，包括撒谎（en-wiki-rules-explanation）。
- **提名与投票**：只有存活玩家能提名；每人每天最多提名一次，每人每天最多被提名一次；同一时间只能进行一个提名；死亡玩家也可以被提名（en-wiki-glossary、zh-wiki-rules-summary）。计票从被提名者的下一位开始顺时针进行，被提名者最后计票。存活玩家每天可以投任意多次票。
- **处决**：得票数至少达到存活人数的一半，并且多于当天其他任何被提名者，此人成为“即将被处决”的人。如果和他的票数相同，则两人都不被处决；之后的提名必须得到更多票才能取而代之。每天最多处决一人，也可以不处决；处决之后白天立即结束（en-wiki-glossary、zh-wiki-rules-summary）。
- **死亡**：死者立即失去能力，角色不公开。死者仍可发言，但不能提名，并且整局只剩一次投票（一枚投票标记）（en-wiki-glossary、zh-wiki-rules-summary）。
- **胜负**：所有恶魔都死亡时善良获胜；只剩两名存活玩家（不计旅行者）时邪恶获胜；两者同时成立时善良获胜。有些角色能让游戏在恶魔死后继续。同一阵营的玩家一起胜负，无论生死（zh-wiki-rules-summary、en-wiki-alignment）。

## 2. 信息与真假

- **信息**只来自你自己的能力，说书人只告诉你能力规定你得知的内容（en-wiki-abilities）。别人的话只是“某人这么说”，不是信息。
- **醉酒和中毒**：玩家失去能力，但他不知道；说书人照常唤醒他，并可以给他错误信息（en-wiki-glossary）。注意：这样的信息不可靠，但不一定是错的（en-wiki-poisoner、en-wiki-drunk）。别人对醉酒或中毒玩家使用的能力照常生效（zh-wiki-important-details）。
- **以为**：有的玩家以为自己是另一个角色，例如酒鬼拿到的是一个镇民标记（en-wiki-glossary）。
- **被当作（登记）**：玩家可能在规则或能力判断中被当作另一个角色或阵营。他的真实阵营不变，也不因此获得那个角色的能力（en-wiki-glossary、zh-wiki-glossary）。
- **始终可信的**：说书人对规则的解释始终是真的（en-wiki-glossary）；得知自己的角色或阵营发生变化也不属于信息，不会被醉酒或中毒影响（zh-wiki-important-details）。
- **你知道的 ≠ 事实**：你的角色标记、你得到的信息、别人的声明都可能有误。
- **“世界”推理**（这是我们的叫法）：把可能的情况分成几个世界，每个世界写明谁是恶魔、谁在说谎、谁醉酒或中毒、谁被当作了别的身份，然后逐一检查它和所有已知事实是否相容。常用的检查有：
  - 公开的外来者人数和自称外来者的人数是否对得上（en-wiki-baron）；
  - 某人的信息是否突然变了（en-wiki-poisoner）；
  - 推断场上是哪个恶魔、每个人是怎么死的（en-wiki-script-snv、en-wiki-script-bmr）；
  - 排除“谁不是恶魔”，和找到恶魔一样有用（en-wiki-imp、en-wiki-fortuneteller）。

## 3. 各类代理的常用策略（建议，不是规则）

### 说书人代理
- **公平、不破坏规则**：不能临时改变配置或生死（en-wiki-storyteller-advice）。
- **尽量让游戏拖到最后一天**：在规则允许的范围内暗中帮助弱势的一方。例如，邪恶太强时，给醉酒的信息角色真信息；善良太强时，在关键时刻给醉酒或中毒玩家错误信息。不要利用某条规则直接决定胜负（en-wiki-storyteller-advice）。
- **你的选择**：给醉酒或中毒玩家什么信息、某人被当作什么、给恶魔哪三个伪装（通常两个镇民加一个外来者比较好，zh-wiki-rules-summary）。用这些制造怀疑，但要让善良仍有路可走。
- **配合邪恶的谎言**：仔细听邪恶玩家声称自己是什么，在规则允许时让信息支持他们的说法（en-wiki-storyteller-advice、zh-wiki-important-details）。
- **让玩家自己做决定**：不要引导玩家的选择（en-wiki-storyteller-advice）。
- **保持一致**：记好笔记，写下每个选择和理由，包括错误信息、登记、伪装、数字。后面的选择要和笔记一致。
- **私下回答规则问题**，回答必须真实（en-wiki-storyteller-advice、en-wiki-glossary）。

### 善良玩家
- **公开还是隐藏**：信息角色可以早点公开信息，也可以先隐藏，以免被恶魔或投毒的人盯上；有的角色会故意伪装成别的角色，吸引恶魔攻击自己（en-wiki-script-tb）。但在自己可能死去之前要把信息说出来（en-wiki-undertaker）。
- **保护脆弱的角色**：保护你信任的人；可以让关键的信息角色借用你的角色名来掩护（en-wiki-empath、en-wiki-soldier）。
- **声明与反声明**：两人声明同一个角色时，通常至少有一人在说谎；需要时可以把两人都处决（en-wiki-saint）。私下透露给信任的人，可以留到关键时刻再公开。
- **留意可疑迹象**：恶魔的击杀精准得可疑，说明他可能知道得太多；两个人第一天就频繁私聊；人数对不上；死亡时机反常（en-wiki-spy、en-wiki-imp）。
- **主动做事来获取信息**，必要时用牺牲换信息（en-wiki-script-tb、en-wiki-script-bmr）。
- **死者**：死后仍是团队的一员，胜负往往由死者的发言和那一票决定，要留到关键时刻再用（en-wiki-rules-explanation）。

### 邪恶玩家
**恶魔**
- 用给你的三个伪装，它们不在场，所以安全；声称一个在场的角色是大胆的打法（en-wiki-imp）。
- 白天要不惜代价活下来。夜里优先杀掉强力的信息角色和受信任的人，避开那些“希望被攻击”的角色（en-wiki-imp）。
- 夜里选择不杀人，可以给“保护类”角色的伪装提供支撑（en-wiki-imp）。
- 被查出邪恶时，可以辩称查你的人醉酒、中毒，或者你被当作了别的身份（en-wiki-imp）。

**爪牙**
- 私下和恶魔对好伪装，互相印证，但不要绑得太紧，以免一人暴露就牵连另一人（en-wiki-scarletwoman、en-wiki-spy）。
- **栽赃**：报出指向善良玩家的假信息；声称一个已被处决的镇民其实是酒鬼（en-wiki-empath、en-wiki-undertaker）。
- **搅局**：和在场的关键角色撞同一个角色；或者自称外来者，把人数搅乱（en-wiki-baron、en-wiki-drunk）。
- **当替罪羊**：你被处决，恶魔就多活一天，必要时牺牲自己（en-wiki-baron）。但不要让自己比恶魔更受信任（en-wiki-spy）。
- **引导投票与残局计算**：一票之差就能造成平票，使当天无人被处决。剩四人时，善良如果处决了一个不是恶魔的人，通常就输了（zh-wiki-rules-summary、en-wiki-storyteller-advice）。

### 私聊和公开发言
- 私下可以说和公开不同的话，从说书人那里回来后也可以说假话（en-wiki-storyteller-advice）。
- 好信息先告诉值得信任的人；公开确认某人是好人，可能让他成为恶魔的目标（en-wiki-ravenkeeper）。
- 怀疑邪恶已经掌握了全部信息时，善良应该把信息全部公开（en-wiki-spy）。
- 谁和谁私聊是公开的，内容不公开（线上规则，zh-wiki-rules-summary）。留意谁总和谁私聊、谁替谁说话。

## 4. 模拟纪律（本模拟的规定，不是游戏规则）

- **只用当下已知的信息**：玩家只根据到目前为止被告知的内容推理，不预判后面的事，不读文件，不运行命令。
- **入戏**：玩家始终按自己的角色和阵营行事，可以撒谎、坦白或隐藏身份，就像这个角色会做的那样。
- **说书人从不替玩家做选择**：玩家的选择只能来自这名玩家自己的回答。规则交给说书人的决定，由说书人自己做。
- **说出去的不能收回**：已经告诉玩家的内容不能撤回。引擎停下或无法裁决时，如实报告，不要编造结果。
