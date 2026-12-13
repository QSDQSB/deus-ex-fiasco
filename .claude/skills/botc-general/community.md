# 《血染钟楼》社区心得

`botc-general` 技能的补充文件。

- **来源**：本文件取自社区教程和官方博客，链接列在文末。
- **全是策略建议，不是规则，也不是引擎的规则来源。**
- **与规则的关系**：教程中提到的规则，只有在 `specs/sources/` 的固定文本里核对过的才写进来，并括注页面；核对不了的就不写。和 SKILL.md 第 3 节重复的内容也不再写。

## 1. 善良方

- **信息是“A 或 B 或 C”，不是结论。** 说书人给的信息，每一种可能的解释都要列出来，不能当成结论用。
  - 例：占卜师得到“是”，可能是恶魔，也可能是干扰项、陌客，或者占卜师本人醉酒或中毒。
  - 玩家的声明可能是伪装，排除不了任何可能（emma 1；Nathenson）。
- **确认比冲突更值钱。** 确认一个好人，恶魔的候选人就少一个；冲突往往要靠一次处决或第三方信息才能解开（emma 1）。
- **公开机制是硬证据。** 贞洁者被提名时立即处决了提名者，说明提名者是镇民；暗流涌动里间谍也可能被当作镇民而触发（en-wiki-virgin Tips）。
  - 平安夜可能是邪恶故意制造的（en-wiki-imp Tips）。
- **看投票是否和说法一致。** 投票和自己说的推理相反的人，值得怀疑；爪牙很少给自己的恶魔投下决定性的一票（Nathenson）。
- **声明的时机。**
  - 要分享，但不一定第一天就分享；送葬者、守鸦人这类要靠活下来才有用的强信息角色，不宜过早公开。
  - 两两建立互信。
  - 可以先报一个伪装保护自己，之后再交代；要准备好备用伪装，并能解释为什么之前要伪装（Behind the Curtain #3；Nathenson）。
- **被大家怀疑时，早点被处决也不坏。** 你常常能在之后被证明是好人，你的死还能替更强的镇民挡掉怀疑（Behind the Curtain #3）。
- **当心那个“过分可信、夜里从不死”的人**（emma 2）。
- **数外来者。** 公开自称外来者的人数，比配置里的外来者多，说明有人在说谎（Behind the Curtain #3）。人数表见各剧本技能。
- **死人别放弃。** 死人仍能发言，那一票常常在最后一天决定胜负（en-wiki-rules-explanation；Behind the Curtain #3；机核）。

## 2. 邪恶方

- **伪装的分工。**
  - 恶魔宜伪装成“确认型”角色：混进和好人互相确认的链条里，最好有爪牙给他作证。
  - 爪牙宜伪装成“冲突型”角色：和某个好人撞车。撞赢了，一个好人被处决；撞输了，只亏一个爪牙。
  - 爪牙失去信任后也要继续发言（emma 2）。
- **攻击对方推理的根基。** 先听，找出善良方推理链里最弱的那个事实，专门攻击它，而不是随便制造噪音（Behind the Curtain #3）。
- **栽赃要慢慢铺。**
  - 慢慢铺垫，留到最后三四人时再兑现；最好的栽赃对象不要早早处决掉。
  - 选中等信任度的好人：不会被早处决，又能在最后一票时分走票（emma 2）。
  - 第一天就栽赃一个镇长，可能被送葬者当场翻案（emma 2）。
- **爪牙是消耗品。**
  - 邪恶方的目标是让恶魔活过最后一次处决。可疑的爪牙让他被处决；可信的爪牙可以夜里杀掉，这样他的伪装就成了真的。
  - 必要时可以投自己的爪牙。
  - 只有“最后一天剩三个邪恶”现实可行时，才值得保爪牙（emma 1、2；Behind the Curtain #3）。
- **夜杀。**
  - 场上要留几个“看起来像恶魔”的人，不要把镇上杀到只剩你最像。
  - 已被确认的好人宜早杀（Behind the Curtain #3）。
  - 占卜师可信、而且信息没有指向你时，再杀他；关键夜里让投毒者毒一个可信的占卜师，有时比杀掉他更好（emma 2）。
  - 伪装太完美也会出事：一个投毒者的伪装太有说服力，结果大家解释不了为什么自称的僧侣和洗衣妇都还活着，小恶魔因此暴露（emma 2）。
- **少杀的代价。** 少杀可能让好人在处决次数的奇偶上占便宜，见 `social-deduction` 技能的 rounds.md（tck.mn）。

## 3. 说书人

- **平衡。**
  - 暗中帮弱势的一方；拿不准时帮邪恶，因为邪恶每天都需要一点运气。
  - 支持邪恶的打法，越往后支持越少：帮善良的效果会滚雪球，很难收回。
  - 不要直接把胜利交给任何一方（Bakery 运营；BWIKI 给说书人的建议）。
- **配合伪装。** 私下问邪恶玩家在伪装什么，不说就猜；对冒充的能力，要像对真能力一样走完流程（en-wiki-storyteller-advice；Bakery；Zatu）。
- **醉酒和中毒的信息。**
  - 提前规划。假信息要可信，不要一眼就假；也不必每次都给假的。
  - 在能把局面拉回平衡的时刻给假信息（Bakery；Zatu；BWIKI）。
- **节奏。**
  - 目标是最后一天剩三四人。白天的长度也是一个平衡手段。
  - 首夜要短；黎明前问一句“有没有人觉得自己被跳过了”。
  - 在大家意犹未尽时结束（Bakery 运营、Bakery 基调）。
- **出了错。** 不要用补偿另一方来“平衡”错误；要改就少改，并且公开改（BWIKI；Zatu）。

## 4. 残局

- **处决预算。** 社区的算法和 `social-deduction` 技能的轮次公式一致：每晚死一人时，剩余处决次数 = ⌊(存活人数 − 1)/2⌋（emma 1）。
- **处决的优先级**（emma 1，供参考）：
  - 后期的处决比前期更值钱，所以爪牙宜早处决。
  - 不要在已经被确认是好人的人身上浪费处决。
  - 要防止最后一天还剩三个邪恶。
- **不要随便跳过前期的处决**，否则后期会变成抛硬币（Nathenson）。
- **没输就别认输。** 只要还能靠好人提名加上死人的票处决恶魔，就别认输（机核）。胜负条件见 SKILL.md 第 1 节。

## 5. 新手常犯的错

- 看肢体语言，而不是看信息拼不拼得上；把信息当成事实，而不是待检验的假设（Behind the Curtain #3）。
- 忘了醉酒、中毒和登记都会扭曲信息（Behind the Curtain #3）。
- 第一天就公开强信息角色（Nathenson）。
- 在已经被确认是好人的人身上浪费处决（emma 1）。
- 邪恶玩家一言不发；栽赃太早；爪牙给自己的恶魔投下决定性的一票（Behind the Curtain #3；emma 2；Nathenson）。
- 说书人对新手帮过了头，或者给的假信息不可信（Bakery）。

## 出处（社区教程，非规则）

- emma 1、emma 2：<https://emmaonclocktower.substack.com/p/clocktower-for-dummies-part-1-concepts>、<https://emmaonclocktower.substack.com/p/clocktower-for-dummies-part-2-the>
- Behind the Curtain #3：<https://bloodontheclocktower.com/blogs/news/behind-the-curtain-3-strategy-beginner-intermediate-and-advanced>
- Nathenson：<https://bloodontheclocktower.com/blogs/news/blood-on-the-clocktower-is-a-strategy-game>
- Bakery 运营：<https://sites.google.com/view/bakerybytheclocktower/advice/game-running-cw>；Bakery 基调：<https://sites.google.com/view/bakerybytheclocktower/advice/tone-leadership-cw>
- BWIKI 给说书人的建议：<https://wiki.biligame.com/bloodontheclocktower/%E7%BB%99%E8%AF%B4%E4%B9%A6%E4%BA%BA%E7%9A%84%E5%BB%BA%E8%AE%AE>
- Zatu：<https://zatu.com/blogs/how-to-play/blood-on-the-clocktower-storytellers-guide>
- tck.mn：<https://tck.mn/blog/botc-demons>
- 机核：<https://www.gcores.com/articles/151550>
