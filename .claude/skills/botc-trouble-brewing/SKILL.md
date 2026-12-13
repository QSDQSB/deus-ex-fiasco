---
name: botc-trouble-brewing
description: Trouble Brewing (暗流涌动) script guide for Blood on the Clocktower - the 22 characters with engine ids and official Chinese ability texts, setup counts, the Baron and Drunk at setup, and common situations, with per-character tips in characters.md. Use when playing, storytelling, simulating or reviewing a Trouble Brewing game; load botc-general with it. Agent guidance, not a rule source for the engine.
---

# 暗流涌动（Trouble Brewing）剧本技能

本技能只讲本剧本特有的内容：角色、配置和常见局面；逐角色提示（玩法、伪装、说书人处理）在同目录的 [characters.md](characters.md)。通用的游戏流程、真假信息和通用策略见 `botc-general` 技能，推理与欺骗的通用方法、轮次计算见 `social-deduction` 技能，这里不重复。其他剧本按同样的方式命名为 `botc-<剧本>`。

**本技能不是规则来源，也不是引擎的规则来源。** 规则陈述都转述自 `specs/sources/` 下已固定的文本，每条后面括注出处页面；括注 `Dxx` 的是 `specs/decisions.md` 中的项目裁定（不是官方文本）。“玩法”“伪装”“说书人”提示是策略建议，不是规则。引擎与固定文本是权威；本技能与引擎不一致时，以引擎为准，并把不一致记下来。

---

## 1. 剧本概览

本剧本共 22 个角色：镇民 13、外来者 4、爪牙 4、恶魔 1（en-wiki-script-tb；zh-wiki-script-tb；script-tool-roles 中 edition 为 tb 的非旅行者角色亦为这 22 个）。旅行者不在本次模拟范围内。

能力原文取自 zh-wiki 各角色页“角色能力”一节（与 zh-ran 对应页一致）。带 `*` 的“每个夜晚*”指除首个夜晚以外的每个夜晚。

### 镇民（13）

| 中文名 | 引擎 id | 能力原文 |
| --- | --- | --- |
| 洗衣妇 | washerwoman | 在你的首个夜晚，你会得知两名玩家和一个镇民角色：这两名玩家之一是该角色。 |
| 图书管理员 | librarian | 在你的首个夜晚，你会得知两名玩家和一个外来者角色：这两名玩家之一是该角色（或者你会得知没有外来者在场）。 |
| 调查员 | investigator | 在你的首个夜晚，你会得知两名玩家和一个爪牙角色：这两名玩家之一是该角色（或者你会得知没有爪牙在场）。 |
| 厨师 | chef | 在你的首个夜晚，你会得知场上邻座的邪恶玩家有多少对。 |
| 共情者 | empath | 每个夜晚，你会得知与你邻近的两名存活的玩家中邪恶玩家的数量。 |
| 占卜师 | fortuneteller | 每个夜晚，你要选择两名玩家：你会得知他们之中是否有恶魔。会有一名善良玩家始终被你的能力当作恶魔。 |
| 送葬者 | undertaker | 每个夜晚*，你会得知今天白天死于处决的玩家的角色。 |
| 僧侣 | monk | 每个夜晚*，你要选择除你以外的一名玩家：当晚恶魔的负面能力对他无效。 |
| 守鸦人 | ravenkeeper | 如果你在夜晚死亡，你会被唤醒，然后你要选择一名玩家：你会得知他的角色。 |
| 贞洁者 | virgin | 当你首次被提名时，如果提名你的玩家是镇民，他立刻被处决。 |
| 猎手 | slayer | 每局游戏限一次，你可以在白天时公开选择一名玩家：如果他是恶魔，他死亡。 |
| 士兵 | soldier | 恶魔的负面能力对你无效。 |
| 镇长 | mayor | 如果只有三名玩家存活且白天没有人被处决，你的阵营获胜。如果你在夜晚即将死亡，可能会有一名其他玩家代替你死亡。 |

### 外来者（4）

| 中文名 | 引擎 id | 能力原文 |
| --- | --- | --- |
| 管家 | butler | 每个夜晚，你要选择除你以外的一名玩家：明天白天，只有他投票时你才能投票。 |
| 酒鬼 | drunk | 你不知道你是酒鬼。你以为你是一个镇民角色，但其实你不是。 |
| 陌客 | recluse | 你可能会被当作邪恶阵营、爪牙角色或恶魔角色，即使你已死亡。 |
| 圣徒 | saint | 如果你死于处决，你的阵营落败。 |

### 爪牙（4）

| 中文名 | 引擎 id | 能力原文 |
| --- | --- | --- |
| 投毒者 | poisoner | 每个夜晚，你要选择一名玩家：他在当晚和明天白天中毒。 |
| 间谍 | spy | 每个夜晚，你能查看魔典。你可能会被当作善良阵营、镇民角色或外来者角色，即使你已死亡。 |
| 红唇女郎 | scarletwoman | 如果大于等于五名玩家存活时（旅行者不计算在内）恶魔死亡，你变成那个恶魔。 |
| 男爵 | baron | 会有额外的外来者在场。[+2 外来者] |

### 恶魔（1）

| 中文名 | 引擎 id | 能力原文 |
| --- | --- | --- |
| 小恶魔 | imp | 每个夜晚*，你要选择一名玩家：他死亡。如果你以这种方式自杀，一名爪牙会变成小恶魔。 |

本剧本的整体风格：较直接的“猎魔”，但邪恶方有投毒者、间谍等制造错误信息的手段；双方都可以靠适时的牺牲占上风（小恶魔自杀传位、红唇女郎接任、处决可疑的自家爪牙以显得正直，男爵故意给出明显假的信息让人以为有投毒者）（en-wiki-script-tb；zh-wiki-script-tb）。

---

## 2. 配置

### 2.1 按人数的类型数量

未经 [方括号] 调整前，各人数的角色类型数量如下（GEN-SETUP-TYPE-COUNTS，引自 script-tool-print-template，经所有者按中文旅行者表核对，D75）：

| 玩家数 | 镇民 | 外来者 | 爪牙 | 恶魔 |
| --- | --- | --- | --- | --- |
| 5 | 3 | 0 | 1 | 1 |
| 6 | 3 | 1 | 1 | 1 |
| 7 | 5 | 0 | 1 | 1 |
| 8 | 5 | 1 | 1 | 1 |
| 9 | 5 | 2 | 1 | 1 |
| 10 | 7 | 0 | 2 | 1 |
| 11 | 7 | 1 | 2 | 1 |
| 12 | 7 | 2 | 2 | 1 |
| 13 | 9 | 0 | 3 | 1 |
| 14 | 9 | 1 | 3 | 1 |
| 15 | 9 | 2 | 3 | 1 |

- 暗流涌动至少需要 5 名玩家（GEN-SETUP-TB-MIN-PLAYERS）；超过 15 人时多出的玩家须为旅行者（GEN-SETUP-OVER-FIFTEEN），本模拟不使用旅行者。
- 每个角色至多由一名玩家持有（D85）；所有角色都必须属于本剧本（D84）。
- 7 人及以上，首夜爪牙得知谁是恶魔，恶魔得知爪牙并看到三个不在场的善良角色作为伪装；5–6 人局没有这一步（zh-wiki-script-tb 夜晚顺序表；en-wiki-imp “Fighting the Imp”）。

### 2.2 男爵 [+2 外来者]

男爵在设置时移除两个镇民、加入两个外来者，总数仍等于玩家数；这只在选角色时发生，游戏中途成为男爵不会再调整（en-wiki-setup “Add and Remove Characters”；zh-wiki-rules-summary 一、7；GEN-SETUP-MODIFY-AT-SETUP-ONLY）。例如 8 人局有男爵时为 3 镇民、3 外来者、1 爪牙、1 恶魔。若加入的外来者是酒鬼，还要按酒鬼的设置方式处理（en-wiki-baron How to Run）。

注意 5 人局有男爵时只剩 1 个镇民；若那是洗衣妇，她只能得知自己和另一名玩家之一是洗衣妇，等于明示男爵在场，zh-wiki 建议说书人此时调整配置（zh-wiki-washerwoman 规则细节）。

### 2.3 酒鬼

- 酒鬼是外来者，计入外来者数量。设置时酒鬼标记不进袋，改放一个镇民标记进袋；拿到它的玩家实际是酒鬼，以为自己是那个镇民（en-wiki-drunk How to Run；zh-wiki-drunk）。
- 酒鬼以为自己是的镇民，不能同时是其他玩家的实际角色（D56，所有者的房规，非官方文本）。所以要选一个**不在场**的镇民给酒鬼。
- 引擎的 setup 里用 `drunk` 字段写明酒鬼玩家及其以为的镇民（见 `tools/simulation/README.md` 的示例）。

### 2.4 给说书人的配置建议

- 选你觉得有趣、互动好、自己能驾驭的组合（zh-wiki-rules-summary 一、6 的提示；en-wiki-setup）。
- 官方给新手说书人三套 8 人推荐配置，可以照搬或微调（en-wiki-setup “Secretly Choose Characters”；zh-wiki-script-tb 推荐配置）：
  1. 厨师、共情者、占卜师、送葬者、贞洁者、酒鬼（以为是调查员）、红唇女郎、小恶魔：善良方信息多，场面热闹，对还不会伪装的邪恶方也相对安全。记得给酒鬼调查员假信息，且他提名贞洁者不会被处决。
  2. 猎手、守鸦人、镇长、占卜师、共情者、圣徒、投毒者、小恶魔：节奏较安静，大家慢慢判断圣徒、猎手、镇长是否说实话；投毒者目标多。猎手太精明、圣徒不够精明、或投毒者找不到信息位时，游戏可能很快结束。镇长夜里被攻击时记得可以让别人代死，例如守鸦人。
  3. 洗衣妇、占卜师、送葬者、猎手、贞洁者、陌客、间谍、小恶魔：较进阶，需要更深的推理。陌客可以被占卜师、送葬者、猎手当作恶魔；间谍可以被洗衣妇、贞洁者、送葬者当作镇民。
- 不要打破规则：不要私自增减爪牙、外来者或恶魔（en-wiki-storyteller-advice “Don't break the rules”；zh-wiki-storyteller-advice）。
- 尽量让游戏打到最后一天（三四人存活时最紧张）；帮助弱势一方，但不要用规则直接决定胜负（en-wiki-storyteller-advice “Get the game to last until the final day”）。手段示例见第 3 节和 characters.md。
- 5–6 人局：恶魔不知道爪牙、没有伪装，人少时可考虑让占卜师成为自己的“干扰项”以给他更多信息（en-wiki-fortuneteller How to Run；en-wiki-imp “Fighting the Imp”）。
- 间谍与陌客“可以但不建议”的操作很多；在这类对局里追求玩家体验而不是创意（zh-wiki-spy、zh-wiki-recluse 规则细节；en-wiki-storyteller-advice “Your role is to create a fun and engaging game”）。

---

## 3. 本剧本的常见局面（策略建议）

- **小恶魔自杀传位。** 被怀疑或想借“夜死者可信”取信时，小恶魔自杀，存活爪牙成为新恶魔（en-wiki-imp Tips）。对好人而言，奇怪时机的夜死是重要线索：死者是邪恶的，回看他背书过谁（en-wiki-imp “Fighting the Imp”）。有间谍时更常见（en-wiki-spy “Fighting the Spy”）。说书人：红唇女郎优先接任（en-wiki-scarletwoman “Fighting the Scarlet Woman”）；陌客不可被选（D87）。
- **红唇女郎接任。** 处决或猎手打死小恶魔而游戏继续；送葬者看到真的小恶魔标记也不代表醉了（en-wiki-scarletwoman “Fighting the Scarlet Woman”）。猎手最好等不足 5 人再开枪（en-wiki-slayer Tips）。
- **镇长三人终局。** 三人存活、当天不处决则善良胜；好人要权衡镇长是否真、是否醉、是否中毒（en-wiki-mayor Tips）。没公开的士兵在终局也更敢不处决（en-wiki-soldier Tips）。邪恶冒充镇长可号召平票（en-wiki-mayor “Bluffing as”）。说书人通常让镇长活到这一刻（en-wiki-mayor How to Run）。
- **贞洁者测试。** 让已用完能力的镇民提名贞洁者，成则二人都确认为好（en-wiki-virgin Tips）。不成则提名者邪恶、是外来者或酒鬼，或贞洁者醉了；间谍能触发（同上）。触发即处决、当天结束（en-wiki-virgin How to Run）；送葬者当晚能看到死者（en-wiki-undertaker Tips）。
- **猎手开枪。** 越晚越准，但别死前没开；常用来测圣徒；陌客可能中枪死亡，冒充者开枪只会“无事发生”（en-wiki-slayer Tips、How to Run）。邪恶可以“打”队友洗白（en-wiki-slayer “Bluffing as”）。
- **管家投票。** 主人举手管家才可举；主人邪恶时管家的票只会帮倒忙；违规投票仍计票（en-wiki-butler Tips、How to Run）。
- **中毒信息与酒鬼。** 首夜信息基本可信（en-wiki-poisoner “Fighting the Poisoner”）；一人持续出错像酒鬼，多人时对时错像投毒者（en-wiki-drunk Tips）。说书人：信息可真可假，给假信息时守住该能力的信息形式（zh-wiki-washerwoman、zh-wiki-librarian、zh-wiki-investigator 规则细节）；邪恶碾压时可给醉酒共情者几晚真信息，善良碾压时在关键时刻给错误信息（en-wiki-storyteller-advice）。
- **外来者数量与男爵。** 公开的外来者比基础表多，说明可能有男爵，或有邪恶在冒充外来者（en-wiki-baron “Fighting the Baron”；en-wiki-drunk “Bluffing as”）。单爪牙且爪牙不是男爵时，外来者数量可直接推出（en-wiki-investigator Tips）。
- **平安夜。** 可能是士兵、僧侣，或恶魔攻击了死人；不要急着认领（en-wiki-soldier Tips；en-wiki-imp Tips）。
- **杀得太准。** 信息位接连夜死而守鸦人、士兵无恙，提示间谍在场（en-wiki-spy “Fighting the Spy”；en-wiki-ravenkeeper Tips）。
- **互相背书的团伙。** 小恶魔常与爪牙互证：洗衣妇/图书管理员确认爪牙、共情者报邻座为好后死掉传位、死后报守鸦人确认新恶魔、扮猎手“打”队友（en-wiki-imp “Fighting the Imp”）。
- **两人认同一角色。** 常见做法是两人都处决；但圣徒撞车不能这么处理，所以邪恶敢撞圣徒（en-wiki-saint “Bluffing as”；en-wiki-poisoner “Fighting the Poisoner”）。
- **5–6 人小镇。** 恶魔与爪牙互不认识，好人可冒充爪牙引恶魔自曝，厨师可报假数字搅局（en-wiki-imp “Fighting the Imp”；en-wiki-chef Tips）。
- **说书人配合伪装。** 邪恶冒充猎手、贞洁者时，说书人要像对真角色一样走流程、摆弄魔典（en-wiki-storyteller-advice “Listen to the bluffs of the evil players”）。
