---
name: botc-trouble-brewing
description: Trouble Brewing (暗流涌动) script facts for Blood on the Clocktower - the 22 characters with engine ids and official Chinese ability texts, setup counts by player number, the Baron and Drunk at setup, the project's rulings, and the script's characteristic situations; non-obvious per-character notes in characters.md. Use when playing, storytelling, simulating or reviewing a Trouble Brewing game, with botc-general. Agent guidance, not a rule source for the engine.
---

# 暗流涌动（Trouble Brewing）

本剧本的事实和不显然的要点；通用内容见 `botc-general` 和 `social-deduction`，逐角色要点见 [characters.md](characters.md)。其他剧本照此命名为 `botc-<剧本>`。

**本技能不是规则来源，也不是引擎的规则来源。** 规则后括注固定来源页面（`specs/sources/`），`Dxx` 是 `specs/decisions.md` 的项目裁定；与引擎不一致时以引擎为准并记下来。第 3 节是建议。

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

## 2. 配置

各人数的类型数量（script-tool-print-template；GEN-SETUP-TYPE-COUNTS，D75），男爵调整前：

| 玩家数 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 镇民 | 3 | 3 | 5 | 5 | 5 | 7 | 7 | 7 | 9 | 9 | 9 |
| 外来者 | 0 | 1 | 0 | 1 | 2 | 0 | 1 | 2 | 0 | 1 | 2 |
| 爪牙 | 1 | 1 | 1 | 1 | 1 | 2 | 2 | 2 | 3 | 3 | 3 |
| 恶魔 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 |

- 至少 5 人；超过 15 人的部分须为旅行者，本模拟不用旅行者（GEN-SETUP-TB-MIN-PLAYERS、GEN-SETUP-OVER-FIFTEEN）。每个角色至多一人持有，且须属于本剧本（D85、D84）。
- 5–6 人局没有首夜的爪牙、恶魔互认和伪装（zh-wiki-script-tb 夜晚顺序表；en-wiki-imp）。
- **男爵**：设置时 −2 镇民 +2 外来者，总数不变；只在选角色时生效，中途成为男爵不再调整（en-wiki-setup；zh-wiki-rules-summary；GEN-SETUP-MODIFY-AT-SETUP-ONLY）。5 人局有男爵且唯一镇民是洗衣妇时，等于明示男爵，宜调整配置（zh-wiki-washerwoman）。
- **酒鬼**：是外来者，计入外来者数量；袋里放一个镇民标记代替，拿到的人以为自己是那个镇民（en-wiki-drunk；zh-wiki-drunk）。那个镇民必须**不在场**（D56，房规）。引擎 setup 用 `drunk` 字段（见 `tools/simulation/README.md`）。
- 官方的三套 8 人新手配置见 en-wiki-setup “Secretly Choose Characters”、zh-wiki-script-tb。

## 3. 本剧本的典型局面（建议）

- **小恶魔自杀传位**：被怀疑或想借“夜死者可信”取信时自杀，存活爪牙成为新恶魔；红唇女郎优先接任，陌客不可被选（en-wiki-imp；en-wiki-scarletwoman；D87）。好人：时机奇怪的夜死，死者多半邪恶，回看他背书过谁（en-wiki-imp）。
- **红唇女郎**：存活 ≥ 5 时恶魔死亡，她接任，游戏继续；所以猎手和处决恶魔最好等存活不足 5 人（en-wiki-scarletwoman；en-wiki-slayer）。
- **镇长终局**：三人存活、当天不处决则镇长的阵营胜；醉酒或中毒的镇长不会以能力获胜（zh-wiki-mayor）。邪恶冒充镇长可号召平票（en-wiki-mayor）。
- **贞洁者测试**：让已用完能力的镇民提名贞洁者；触发则两人都确认、当天结束。不触发：提名者邪恶、是外来者（含酒鬼），或贞洁者醉了；间谍能触发（en-wiki-virgin）。
- **外来者数量**：公开的外来者比基础表多，可能有男爵，或有邪恶冒充外来者（en-wiki-baron；en-wiki-drunk）。
- **平安夜**：士兵、僧侣，或恶魔攻击死人（en-wiki-soldier；en-wiki-imp）。
- **杀得太准**：信息位接连夜死、守鸦人和士兵无恙，提示间谍（en-wiki-spy）。
- **撞圣徒**：两人认同一角色通常都处决，但圣徒不能这样处理，所以邪恶敢撞圣徒（en-wiki-saint）。
- **5–6 人局**：恶魔与爪牙互不认识；好人可冒充爪牙引恶魔自曝，厨师可报假数字搅局（en-wiki-imp；en-wiki-chef）。
