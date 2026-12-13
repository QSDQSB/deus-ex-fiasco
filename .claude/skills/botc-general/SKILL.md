---
name: botc-general
description: General Blood on the Clocktower (血染钟楼) knowledge for any script - the rule details that are easy to get wrong (nominations, execution threshold, ties, dead votes, wins), how drunk, poisoned and registering players distort information, the non-obvious tactics of each side and of the Storyteller, and the discipline of a simulated game. Use when playing, storytelling, simulating or reviewing any Clocktower game, with the script skill (botc-<script>, e.g. botc-trouble-brewing) and social-deduction. Agent guidance, not a rule source for the engine.
---

# 《血染钟楼》通用要点

只写容易弄错的规则和不显然的打法；常识性的推理不写。各剧本的角色和配置见 `botc-<剧本>`，轮次和通用欺骗技巧见 `social-deduction`。

**本技能不是规则来源，也不是引擎的规则来源。** 规则后括注固定来源页面（`specs/sources/`）；与引擎不一致时以引擎为准并记下来。第 3、4 节是建议，不是规则。

## 1. 容易弄错的规则

- **阵营与数量**：善良 = 镇民 + 外来者，邪恶 = 爪牙 + 恶魔；各类型人数公开，有些角色会在设置时改动（en-wiki-setup、en-wiki-character-types）。
- **首夜**：七人及以上，爪牙得知恶魔，恶魔得知爪牙并看到三个不在场的善良角色作伪装（en-wiki-glossary、zh-wiki-rules-summary）。
- **黎明**：只宣布谁死了（或无人死亡），不说原因（zh-wiki-rules-summary）。
- **提名**：只有存活玩家能提名；每人每天最多提名一次、最多被提名一次；死人也可以被提名（en-wiki-glossary、zh-wiki-rules-summary）。
- **处决门槛**：票数 ≥ 存活人数的一半，且多于当天其他被提名者。与当前“即将被处决”者平票，则两人都不处决，后来者须超过这个票数（zh-wiki-rules-summary）。每天至多处决一次，可以不处决；处决后白天立即结束（en-wiki-glossary）。
- **死人**：立即失去能力，角色不公开；仍可发言，不能提名，整局只剩一票（en-wiki-glossary、en-wiki-rules-explanation）。
- **胜负**：所有恶魔死亡，善良胜；只剩两名存活玩家（不计旅行者），邪恶胜；同时成立，善良胜。同阵营无论生死一起胜负（zh-wiki-rules-summary、en-wiki-alignment）。

## 2. 信息的真假

- **只有自己的能力给的才是信息**；别人的话只是声明（en-wiki-abilities）。
- **醉酒或中毒**：失去能力但不知道；照常被唤醒，信息可真可假（en-wiki-glossary、en-wiki-poisoner、en-wiki-drunk）。别人对他使用的能力照常生效（zh-wiki-important-details）。
- **被当作（登记）**：在某次判定中被当作别的角色或阵营；真实阵营不变，也不获得那个能力（en-wiki-glossary、zh-wiki-glossary）。
- **始终为真的**：说书人对规则的解释；得知自己角色或阵营变化（不受醉酒中毒影响）（en-wiki-glossary、zh-wiki-important-details）。
- **世界推理的抓手**：外来者人数对不上（en-wiki-baron）、某人信息突然变化（en-wiki-poisoner）、死法推断恶魔（en-wiki-script-snv、en-wiki-script-bmr）、“谁不是恶魔”和“谁是恶魔”一样有用（en-wiki-imp、en-wiki-fortuneteller）。

## 3. 不显然的打法（建议）

**善良**
- 信息位可以先借用别人的角色名、或伪装成恶魔想杀的角色来挡刀；但在可能死前把信息交出去（en-wiki-script-tb、en-wiki-empath、en-wiki-undertaker）。
- 两人认同一角色时，必要时两人都处决（en-wiki-saint）。
- 杀得“太准”说明恶魔知道得太多（间谍之类）；这时好人应全部公开信息（en-wiki-spy）。
- 被大家怀疑时，早死也不坏：你可能事后被证明是好人，还替强镇民挡了刀（Behind the Curtain #3）。
- 死人那一票常常决定最后一天，留着（en-wiki-rules-explanation）。

**邪恶**
- 恶魔用给的三个伪装；声称在场角色是大胆打法（en-wiki-imp）。恶魔宜混进“互相确认”的链条，爪牙宜去和好人撞车：撞赢处决一个好人，撞输只亏一个爪牙（emma 2）。
- 恶魔攻击死人可制造平安夜，支撑士兵或僧侣的伪装（en-wiki-imp）。被查出邪恶时，推说查验者醉了、中毒，或自己被“当作”（en-wiki-imp）。
- 爪牙是消耗品：可疑的让他被处决，可信的夜里杀掉坐实伪装；目标是恶魔活过最后一次处决（emma 1、2；en-wiki-baron）。不要让爪牙比恶魔更受信任（en-wiki-spy）。
- 栽赃慢慢铺，留到最后三四人兑现；场上留几个像恶魔的人，别把镇上杀到只剩你最像（emma 2；Behind the Curtain #3）。
- 一票之差能造成平票，当天无人处决（zh-wiki-rules-summary）。

**说书人**
- 不改配置、不改生死；在规则内暗中帮弱势方，拿不准时帮邪恶，帮善良的效果会滚雪球；不用某条规则直接定胜负（en-wiki-storyteller-advice；Bakery）。
- 给恶魔的伪装通常两个镇民一个外来者（zh-wiki-rules-summary）。
- 听邪恶的伪装，让信息在规则允许时支持它；冒充的能力也要像真的一样走流程（en-wiki-storyteller-advice）。
- 醉酒中毒的假信息要可信、不必每次都假，在能拉回平衡的时刻用（Bakery；Zatu）。
- 私下回答规则问题，必须真实（en-wiki-storyteller-advice、en-wiki-glossary）。

## 4. 模拟纪律（本项目的约定，不是游戏规则）

- 玩家只用到目前为止被告知的内容推理，不读文件、不运行命令、不预判。
- 玩家按自己的角色和阵营行事，可以撒谎、坦白或隐藏。
- 说书人从不替玩家做选择；规则交给说书人的决定由说书人做，并记进笔记保持前后一致。
- 说出去的不能收回；引擎停下或无法裁决时如实报告，不编造结果。

社区出处：emma 1、2 <https://emmaonclocktower.substack.com/p/clocktower-for-dummies-part-1-concepts>、<https://emmaonclocktower.substack.com/p/clocktower-for-dummies-part-2-the>；Behind the Curtain #3 <https://bloodontheclocktower.com/blogs/news/behind-the-curtain-3-strategy-beginner-intermediate-and-advanced>；Bakery <https://sites.google.com/view/bakerybytheclocktower/advice/game-running-cw>；Zatu <https://zatu.com/blogs/how-to-play/blood-on-the-clocktower-storytellers-guide>。
