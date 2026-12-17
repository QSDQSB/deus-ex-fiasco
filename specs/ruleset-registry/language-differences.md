# Differences between the English and the Chinese text

This is the comparison that `specs/decisions.md` D23 asks for, made on 2026-12-11 against ruleset version 2026-12-11. It lists every place found where the pinned English and Chinese texts say different things, or where one says something the other does not.

The findings themselves are not rulings. Where both texts speak and differ, the item is a candidate conflict for the project owner (D17), and until it is ruled on, a rule that depends on it is `UNRESOLVED_RULING`.

## Rulings so far

- **Text only in Chinese** is cited through English inferred from it (D25). Each finding whose English side is "absent" was read again; its entry below says what came of it: the inferred English in `specs/sources/en-inferred/`, or a conflict or an unclear passage for the owner. Of the 170: 159 have inferred English in 62 files (7 of them recommendations to the Storyteller), 2 turned out to be in the English text already (poisoner.3, ravenkeeper.3), 8 are conflicts for the owner (investigator.2, investigator.3, savant.1, snakecharmer.3, pithag.2, pithag.5, phases-of-a-day-and-a-night.1, how-abilities-work-and-when-they-stop-working.2) and 1 is unclear (drunkenness-and-poisoning.3). The owner has since ruled for the Chinese text on the two general-rules conflicts (D28, D29), and the unclear passage was rendered once the page defining its category was pinned (D30); those three now have inferred English too, making 162. The six character conflicts are queued for the owner with their characters (D44). The second reading was done by subagents, one per batch, and its quotes were checked by script; the English renderings have not been reviewed by a person.
- **Night order:** the engine follows 钟楼百科's recommended order (D26).
- **Findings that quote both texts** are queued for the owner ahead of their characters' work (D44) and ruled in the dashboard's window (D48). Each ruling is recorded under its finding as a `- Ruling:` line; a finding left for later keeps any note as an `- Owner note:` line, which is not a ruling (D50).

## How it was made

- **Exact checks** were done by script: ability lines, the ran.dogyupi.com copies, the night order and the jinxes. Their results are in the next section and involve no judgement.
- **The reading comparison** was done by seven agents, each given a batch of pages in both languages and told to flag differences in meaning, to quote both texts exactly, to use nothing but the files, and to decide nothing. An agent can miss a difference or misjudge one, so a page with no finding is not proven identical.
- Every quoted passage below was then checked by script to occur verbatim in the pinned file it is attributed to. All of them do.
- "Could change play" is the agent's estimate, there to help sort the list: `yes`, `possibly` or `unsure`.

## Summary

| Part | Pages compared | Pages with no finding | Findings | yes | possibly | unsure |
| --- | --- | --- | --- | --- | --- | --- |
| Trouble Brewing | 22 characters | 0 | 117 | 16 | 58 | 43 |
| Bad Moon Rising | 25 characters | 4 | 77 | 11 | 43 | 23 |
| Sects & Violets | 25 characters | 1 | 101 | 17 | 45 | 39 |
| General rules | 7 English, 4 Chinese (14 topics) | 0 | 52 | 13 | 21 | 18 |
| **Total** | | | **347** | 57 | 167 | 123 |

In 170 of the 347 findings the English text is silent and only the Chinese text says something; in 12 it is the other way round. The remaining 165 quote both texts.

By kind: only in chinese 172, clarification 51, how to run 38, ability 30, example 18, rule 15, only in english 12, glossary term 11.

Two things explain much of the one-sided count. Most 钟楼百科 character pages have a 规则细节 (rule details) section and a section describing each reminder token, which the English pages do not have. And the phrase 死亡或离场 ("dies or leaves play"), usually saying when a reminder is removed, occurs in 30 of the pinned 钟楼百科 pages.

## Exact checks

**Ability lines, English.** For all 72 characters the ability line in the script tool's data occurs word for word in the English wiki page.

**Ability lines, Chinese.** For all 72 characters the 角色能力 section of the 钟楼百科 page and the ability line of the ran.dogyupi.com page are identical.

**The ran.dogyupi.com copies.** Of 2,407 explanation lines on its 72 pages (lines of at least 12 characters between 角色简介 and the attribution line), 146 do not occur word for word in the 钟楼百科 page of the same character. The ones inspected were the site's own headings (for example "洗衣妇在夜里什么时候行动？") and night reminder texts. They have not all been classified.

**Night order.** The script tool's night order and the 钟楼百科 page 夜晚行动顺序一览 list the same base-script characters. The first night agrees for all three scripts. On other nights these characters are in a different relative order:

| Script | Script tool | 钟楼百科 |
| --- | --- | --- |
| Trouble Brewing | Undertaker, then Butler | Butler, then Undertaker |
| Bad Moon Rising | Courtier, then Innkeeper | Innkeeper, then Courtier |
| Bad Moon Rising | Professor, then Tinker, Moonchild, Grandmother | Tinker, Moonchild, Grandmother, then Professor |
| Sects & Violets | Snake Charmer, Witch, Cerenovus, then Pit-Hag | Pit-Hag, then Snake Charmer, Witch, Cerenovus |

The 钟楼百科 page says of itself that it moved some characters on purpose, and that the Storyteller may follow either the original order or the one it recommends: "说书人在查询夜晚顺序表时，可以自行选择'''依照原本的夜晚顺序表的顺序'''执行角色行动，或是'''按此处推荐的顺序'''执行角色行动。"

The full orders compared, other nights:

- Trouble Brewing, script tool: dusk > poisoner > monk > scarletwoman > imp > ravenkeeper > empath > fortuneteller > undertaker > butler > spy > dawn
- Trouble Brewing, 钟楼百科: dusk > poisoner > monk > scarletwoman > imp > ravenkeeper > empath > fortuneteller > butler > undertaker > spy > dawn
- Bad Moon Rising, script tool: dusk > sailor > courtier > innkeeper > gambler > devilsadvocate > lunatic > exorcist > zombuul > pukka > shabaloth > po > assassin > godfather > gossip > professor > tinker > moonchild > grandmother > chambermaid > dawn
- Bad Moon Rising, 钟楼百科: dusk > sailor > innkeeper > courtier > gambler > devilsadvocate > lunatic > exorcist > zombuul > pukka > shabaloth > po > assassin > godfather > gossip > tinker > moonchild > grandmother > professor > chambermaid > dawn
- Sects & Violets, script tool: dusk > philosopher > snakecharmer > witch > cerenovus > pithag > fanggu > nodashii > vortox > vigormortis > barber > sweetheart > sage > dreamer > flowergirl > towncrier > oracle > seamstress > juggler > mathematician > dawn
- Sects & Violets, 钟楼百科: dusk > philosopher > pithag > snakecharmer > witch > cerenovus > fanggu > nodashii > vortox > vigormortis > barber > sweetheart > sage > dreamer > flowergirl > towncrier > oracle > seamstress > juggler > mathematician > dawn

**Jinxes.** No jinx in the script tool's data is between two characters of the same base script. Seven are between characters of different base scripts, which Phase 1 does not combine.

## Trouble Brewing

Notes from the comparison:

> Note (not a finding): the English ability texts of chef, investigator, washerwoman and librarian begin "You start knowing", and the Chinese ones begin "在你的首个夜晚，你会得知". The two glossaries define these terms the same way (en-wiki/glossary.wiki "Start knowing"; zh-wiki/glossary.wiki "在你的首个夜晚得知"), so this wording is not listed as a difference below. Findings only state what differs; none says which text is right.

### chef (Chef / 厨师)

**chef.1** · example · could change play: yes

- English: "Here, the {{Good|Recluse}} is registering as evil for the {{Evil|Imp}}-{{Evil|Recluse}} pair, but as good for the {{Evil|Poisoner}}-{{Good|Recluse}} pair."
- Chinese: "建议说书人应该提前告知玩家，否则应该默认这种情况下要么得知“0”，要么得知“2”。"
- Both pages give the example where a Recluse sits between the Imp and the Poisoner and the Chef learns "1". The Chinese page adds a note that this is only an illustration and that, unless the Storyteller told the players beforehand, the default result in this situation should be "0" or "2", not "1".
- Ruling: 2026-12-12, the owner, in chat. Follow Chinese: unless the Storyteller told the players beforehand, a Chef reading with a misregistering player between two evil players gives "0" or "2", not "1". / 依照中文：除非说书人提前告知玩家，当会被误认的玩家位于两名邪恶玩家之间时，厨师应得知“0”或“2”，而不是“1”。

**chef.2** · clarification · could change play: yes

- English: "Here, the {{Good|Recluse}} is registering as evil for the {{Evil|Imp}}-{{Evil|Recluse}} pair, but as good for the {{Evil|Poisoner}}-{{Good|Recluse}} pair."
- Chinese: "但通常来说，我们建议按照在[[厨师]]的单次能力探查中始终保持同一阵营来进行判断，以提升[[厨师]]玩家的游戏体验。"
- The Chinese rule-details section recommends that a misregistering player keeps one alignment for the whole of a single Chef reading. The English page has no such recommendation and its only statement on the point is the example where the Recluse registers differently in each pair.
- Ruling: 2026-12-12, the owner, in chat. Follow Chinese: within one Chef reading, a player who might register falsely registers as one alignment for every pair. / 依照中文：在厨师的单次能力探查中，可能被误认的玩家对所有相邻对始终被当作同一阵营。

**chef.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "[[厨师]]的能力探查的是相邻玩家，且并未加“存活”这一附加条件。"
- The Chinese page states explicitly that the Chef's ability looks at neighbouring players with no "alive" condition. The English page does not say whether dead players count.
- Second reading (D25): English inferred in `en-inferred-chef`, under chef.3.

**chef.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "在游戏中途产生的[[厨师]]，获取到的信息仍然会考虑仍然在游戏中的所有玩家（已经提前离开游戏的旅行者则不算在内）。"
- The Chinese page says a Chef created mid-game counts all players still in the game, excluding Travellers who have already left. The English page says nothing about a Chef created mid-game or about departed Travellers.
- Second reading (D25): English inferred in `en-inferred-chef`, under chef.4.

### investigator (Investigator / 调查员)

**investigator.1** · ability · could change play: yes

- English: "You start knowing that 1 of 2 players is a particular Minion."
- Chinese: "在你的首个夜晚，你会得知两名玩家和一个爪牙角色：这两名玩家之一是该角色（或者你会得知没有爪牙在场）。"
- The Chinese ability text includes an alternative outcome, "(or you learn that no Minions are in play)". The English ability text has no such alternative.
- Ruling: 2026-12-12, the owner, in chat. Follow Chinese: the Investigator learns that 1 of 2 players is a particular Minion, or learns that no Minions are in play. / 依照中文：调查员得知两名玩家之一是某个特定爪牙，或者得知没有爪牙在场。

**investigator.2** · only in chinese · could change play: yes

- English: absent
- Chinese: "在仅有一名爪牙且为[[间谍]]的情况下，[[调查员]]可能会将[[间谍]]当作非爪牙角色，从而得知没有爪牙在场。"
- The Chinese page says that when the only Minion is the Spy, the Investigator may register the Spy as a non-Minion and learn that no Minions are in play. The English page has no such outcome.
- Second reading (D25): **a conflict for the owner** (D17); no English inferred. The English text does speak: ""You start knowing that 1 of 2 players is a particular Minion."". The outcome rests on the Chinese ability text, which adds "or you learn that no Minion is in play"; the English ability states only that the Investigator learns that 1 of 2 players is a particular Minion and has no zero outcome (unlike the English Librarian ability), so learning that no Minion is in play is not compatible with the English text.
- Ruling: 2026-12-12, the owner, in chat. Adopt: when the only Minion is the Spy, the Investigator may register the Spy as a non-Minion and so learn that no Minions are in play. / 采纳：在仅有一名爪牙且为间谍的情况下，调查员可能会将间谍当作非爪牙角色，从而得知没有爪牙在场。
- Ruling: 2026-12-12, the owner, in chat (D79). Widened: the Spy may register as a non-Minion to the Investigator whenever it matters, also when another Minion is in play; the Investigator is then shown the other Minion. / 扩展（D79）：只要会影响结果，间谍就可以对调查员登记为非爪牙，即使有其他爪牙在场；此时调查员得知的是另一名爪牙。

**investigator.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "此时有新的[[调查员]]产生时，也会因此得知“0”。"
- The Chinese page says an Investigator created mid-game when no Minion is in play (it names the Pit-Hag as a cause) learns "0". The English page does not cover this case.
- Second reading (D25): **a conflict for the owner** (D17); no English inferred. The English text does speak: ""You start knowing that 1 of 2 players is a particular Minion."". The Chinese gives the Investigator a "0" outcome that comes from the Chinese ability's "or you learn that no Minion is in play" clause, which the English ability does not contain, so the two texts differ on whether the Investigator can learn "0" at all.
- Ruling: 2026-12-12, the owner, in chat. Adopt: an Investigator created while no Minion is in play learns "0" (no Minions in play). / 采纳：没有爪牙在场时新产生的调查员会得知“0”（没有爪牙在场）。

**investigator.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "但即使如此，说书人也应该让[[调查员]]得知爪牙角色"
- The Chinese page says a drunk or poisoned Investigator may be shown a wrong player, a wrong character or both, but the Storyteller should still show a Minion character. The English page gives no instruction for a drunk or poisoned Investigator.
- Second reading (D25): English inferred in `en-inferred-investigator`, under investigator.4.

**investigator.5** · how to run · could change play: unsure

- English: "put the Investigator's '''MINION''' reminder token by any Minion character token"
- Chinese: "放置条件：放置在一个对应爪牙角色或能被当作爪牙角色的角色标记旁边。"
- The Chinese reminder-token section allows the MINION token by a Minion character or by a character that can register as a Minion. The English How to Run names only a Minion character token (its Recluse example does show a non-Minion registering as a Minion).
- Ruling: 2026-12-12, the session under D52. Align: the MINION reminder goes by a player whose character is that Minion or who registers as that Minion, as the English Recluse example shows; the engine records the registration, not the token. / 对齐合并：“爪牙”提示标记放在角色为该爪牙或被当作该爪牙的玩家旁，英文的陌客例子也是如此；引擎记录的是被当作的角色，而不是标记。

### washerwoman (Washerwoman / 洗衣妇)

**washerwoman.1** · only in chinese · could change play: yes

- English: absent
- Chinese: "在极端情况下（如5人局且有[[男爵]]在场时），洗衣妇会得知自己与任意一名玩家之中有[[洗衣妇]]"
- The Chinese page says the Washerwoman can never learn that no Townsfolk is in play, and that in an extreme case (5 players with a Baron) she learns that herself or any other player is the Washerwoman; it also tells the Storyteller to adjust the setup to avoid this. The English page says nothing about this case.
- Second reading (D25): English inferred in `en-inferred-washerwoman`, under washerwoman.1.

**washerwoman.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "但即使如此，说书人也应该让洗衣妇得知镇民角色"
- The Chinese page says a drunk or poisoned Washerwoman may be shown a wrong player, a wrong character or both, but the Storyteller should still show a Townsfolk character. The English page gives no instruction for a drunk or poisoned Washerwoman.
- Second reading (D25): English inferred in `en-inferred-washerwoman`, under washerwoman.2.

**washerwoman.3** · how to run · could change play: unsure

- English: "put the Washerwoman's '''TOWNSFOLK''' reminder token by any Townsfolk character token"
- Chinese: "放置条件：放置在一个镇民角色或能被当作镇民角色的角色标记旁边。"
- The Chinese reminder-token section allows the TOWNSFOLK token by a Townsfolk character or by a character that can register as a Townsfolk. The English How to Run names only a Townsfolk character token (its Spy example does show a non-Townsfolk registering as a Townsfolk).
- Ruling: 2026-12-12, the session under D52. Align: the TOWNSFOLK reminder goes by a player whose character is a Townsfolk or who registers as one, as the English Spy example shows; as ruled for investigator.5. / 对齐合并：“镇民”提示标记放在角色为镇民或被当作镇民的玩家旁，英文的间谍例子也是如此；与 investigator.5 的裁定一致。

### librarian (Librarian / 图书管理员)

**librarian.1** · only in chinese · could change play: possibly

- English: absent
- Chinese: "或者，如果说书人由于场上无外来者而未放置这两个标记，则对图书管理员展示手势“0”。"
- The Chinese How to Run tells the Storyteller to place no tokens and show a "0" gesture when no Outsider is in play. The English How to Run gives no procedure for the zero case (the English ability text and an example do mention the zero outcome).
- Second reading (D25): English inferred in `en-inferred-librarian`, under librarian.1.

**librarian.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "但即使如此，说书人也应该让[[图书管理员]]得知外来者角色"
- The Chinese page says a drunk or poisoned Librarian may be shown a wrong player, a wrong character or both, but the Storyteller should still show an Outsider character. The English page gives no instruction for a drunk or poisoned Librarian.
- Second reading (D25): English inferred in `en-inferred-librarian`, under librarian.2.

**librarian.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "因此醉酒或中毒的[[图书管理员]]在某些情况下，说书人也可以给出“0”这样的信息以进行信息混淆。"
- The Chinese page says the Storyteller may in some cases give "0" to a drunk or poisoned Librarian as false information. The English page does not address this.
- Second reading (D25): English inferred in `en-inferred-librarian`, under librarian.3.

**librarian.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "[[图书管理员]]能将[[间谍]]当作外来者，并得知[[间谍]]和任意其他玩家之中有一个任意外来者角色。"
- The Chinese page states that the Spy can register as an Outsider to the Librarian, who then learns that the Spy or any other player is any Outsider character. The English page does not mention the Spy at all.
- Second reading (D25): English inferred in `en-inferred-librarian`, under librarian.4.

**librarian.5** · how to run · could change play: unsure

- English: "put the Librarian's '''OUTSIDER''' reminder token by any Outsider character token"
- Chinese: "放置条件：放置在一个对应外来者角色或能被当作外来者角色的角色标记旁边。"
- The Chinese reminder-token section allows the OUTSIDER token by an Outsider character or by a character that can register as an Outsider. The English How to Run names only an Outsider character token.
- Ruling: 2026-12-12, the session under D52. Align: the OUTSIDER reminder goes by a player whose character is an Outsider or who registers as one (e.g. the Spy, as ruled for spy.3); as ruled for investigator.5 and washerwoman.3. / 对齐合并：“外来者”提示标记放在角色为外来者或被当作外来者的玩家旁（例如间谍，见 spy.3 的裁定）；与 investigator.5 和 washerwoman.3 的裁定一致。

### empath (Empath / 共情者)

**empath.1** · only in chinese · could change play: possibly

- English: absent
- Chinese: "因此在当晚复活的角色（通常会是在[[共情者]]行动之前复活），也可能会因为成为与[[共情者]]邻近的存活玩家，从而影响[[共情者]]获取的信息。"
- The Chinese page adds that a player resurrected that night can become one of the Empath's alive neighbours and so change the Empath's number. The English page says the information is accurate at dawn but does not mention resurrection.
- Second reading (D25): English inferred in `en-inferred-empath`, under empath.1.

### fortuneteller (Fortune Teller / 占卜师)

**fortuneteller.1** · clarification · could change play: yes

- English: "The Red Herring is the same player throughout the entire game."
- Chinese: "一旦被他标记为“干扰项”的那名玩家变为邪恶阵营，说书人就需要重新选择另一名善良玩家并放置“干扰项”标记。"
- The English page says the Red Herring is the same player for the whole game. The Chinese rule-details section says that if the Red Herring player becomes evil, the Storyteller must choose another good player and move the token (it adds that this cannot arise in Trouble Brewing because that script has no alignment change).
- Ruling: 2026-12-12, the owner, in chat. Follow Chinese: if the Red Herring player turns evil, the Storyteller chooses another good player as the Red Herring; while that player's alignment does not change, the Red Herring stays the same. The owner asked to follow Chinese if it gives a rationale, otherwise English; it does (zh-wiki/fortuneteller.wiki:55): "the same player all game" was written for Trouble Brewing, which has no alignment change, and the ability checks a good player dynamically, as with the Widow; the English ability line also says "a good player". / 依照中文：如果“干扰项”玩家变为邪恶阵营，说书人重新选择另一名善良玩家作为“干扰项”；只要该玩家阵营不变，“干扰项”就始终不变。所有者要求：中文若有依据则依照中文，否则依照英文；中文给出了依据（zh-wiki/fortuneteller.wiki:55）：“一整场游戏中只会是同一名玩家”是针对没有阵营转变的暗流涌动而写的，占卜师的能力是动态检测善良玩家，与寡妇的情况类似；英文的能力本身也写作“一名善良玩家”。

**fortuneteller.2** · ability · could change play: unsure

- English: "There is a good player that registers as a Demon to you."
- Chinese: "会有一名善良玩家始终被你的能力当作恶魔。"
- The Chinese ability text says a good player "always" (始终) registers as a Demon "to your ability"; the English ability text has no word for "always".
- Ruling: 2026-12-12, the session under D52. Align: "always" repeats that the Red Herring is fixed; whether it moves when that player turns evil is fortuneteller.1. / 对齐合并：“始终”只是重申“干扰项”固定不变；该玩家变为邪恶时是否更换见 fortuneteller.1。

**fortuneteller.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "以为自己是[[占卜师]]的[[酒鬼]]因为不具有[[占卜师]]的能力，也就因此不会有“干扰项”这个标记。[[提线木偶]]同理。"
- The Chinese page says a Drunk (or Marionette) who thinks they are the Fortune Teller has no Red Herring token. The English page does not address this.
- Second reading (D25): English inferred in `en-inferred-fortuneteller`, under fortuneteller.3.

**fortuneteller.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "[[占卜师]]因为选择“干扰项”而得知“是”不会计入到[[数学家]]的能力检测中"
- The Chinese page gives a Mathematician interaction: a "yes" caused by the Red Herring does not count for the Mathematician, but a "no" on the Red Herring while drunk or poisoned does. The English page has no Mathematician interaction.
- Second reading (D25): English inferred in `en-inferred-fortuneteller`, under fortuneteller.4.

**fortuneteller.5** · only in chinese · could change play: possibly

- English: absent
- Chinese: "如果[[涡流]]在场，[[占卜师]]仅仅选中了“干扰项”会得知“是”"
- The Chinese page gives a Vortox interaction: with a Vortox in play, a Fortune Teller who chose only the Red Herring (no Demon) learns "yes". The English page has no Vortox interaction.
- Second reading (D25): English inferred in `en-inferred-fortuneteller`, under fortuneteller.5.

**fortuneteller.6** · only in chinese · could change play: possibly

- English: absent
- Chinese: "会让[[占卜师]]不再把“干扰项”错认成恶魔。"
- The Chinese page gives a Barista interaction: while the Barista's "true information" effect applies, the Red Herring no longer registers as a Demon to the Fortune Teller. The English page has no Barista interaction.
- Second reading (D25): English inferred in `en-inferred-fortuneteller`, under fortuneteller.6.

**fortuneteller.7** · only in chinese · could change play: unsure

- English: absent
- Chinese: "移除时机：占卜师死亡或离场时。"
- The Chinese reminder-token section says the Red Herring token is removed when the Fortune Teller dies or leaves play. The English page gives no instruction on removing the RED HERRING token.
- Second reading (D25): English inferred in `en-inferred-fortuneteller`, under fortuneteller.7.

**fortuneteller.8** · how to run · could change play: unsure

- English: "In smaller games, making the Fortune Teller their own Red Herring is sometimes advised, as the Fortune Teller gets more information that way."
- Chinese: "在小型游戏中（指汀西维尔模式），我们建议你在某些情况下将占卜师本人作为“干扰项”，以使占卜师能通过这种方式得到更多信息。"
- The Chinese advice specifies that "smaller games" means Teensyville mode; the English advice says only "smaller games".
- Ruling: 2026-12-12, the session under D52. Align: advice only in both texts; "smaller games" means Teensyville, and it sets no rule. / 对齐合并：两边都只是建议；“小型游戏”指汀西维尔模式，不构成规则。

### undertaker (Undertaker / 送葬者)

**undertaker.1** · ability · could change play: possibly

- English: "Each night*, you learn which character died by execution today."
- Chinese: "每个夜晚*，你会得知今天白天死于处决的玩家的角色。"
- The Chinese ability text says "today during the day" (今天白天); the English ability text says only "today".
- Ruling: 2026-12-12, the session under D52. Align: "today" and "today during the day" name the same execution; whether a night execution counts is left to undertaker.2. / 对齐合并：“今天”和“今天白天”指同一次处决；夜晚的处决是否计入留给 undertaker.2。

**undertaker.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "在夜晚因处决而死亡的玩家其角色不会被[[送葬者]]得知。"
- The Chinese page states that a player who dies by execution at night is not learned by the Undertaker. The English page has no statement about executions at night.
- Second reading (D25): English inferred in `en-inferred-undertaker`, under undertaker.2.

**undertaker.3** · clarification · could change play: possibly

- English: "The Storyteller either does not wake the Undertaker at night, or wakes them but does not show a token."
- Chinese: "说书人可以自行决定并提前告知玩家本场游戏将以何种方式运作。然而，不论是否唤醒[[送葬者]]，都不应该对[[侍女]]获得的消息产生影响。"
- Both pages give the two options (do not wake, or wake and show nothing). The Chinese page adds that the Storyteller decides and tells the players in advance which way the game runs, and that the choice must not affect what the Chambermaid learns; the English page has neither addition.
- Ruling: 2026-12-12, the owner, in chat. House rule: when nobody died by execution today, the Storyteller always wakes the Undertaker and shows no token. What this means for the Chambermaid's count is left to the Chambermaid's findings. Owner's note: "let's fix 'wake them and show nothing'." / 本地规则：当天无人死于处决时，说书人总是唤醒送葬者且不展示任何标记。这对侍女计数的影响留给侍女的差异处理。所有者的说明（原文为英文）：“固定为‘唤醒但不展示’。”

**undertaker.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "如果白天无人被处决，或发生了处决但无人死亡，但[[涡流]]在场，[[送葬者]]不会因此得知错误的信息。"
- The Chinese page gives a Vortox interaction: with no death by execution, the Undertaker gets no information and so no false information from the Vortox. The English page has no Vortox interaction.
- Second reading (D25): English inferred in `en-inferred-undertaker`, under undertaker.4.

**undertaker.5** · only in chinese · could change play: unsure

- English: absent
- Chinese: "放置条件：在因处决而死亡的玩家的角色标记旁放置，而不论此时送葬者是否醉酒中毒。"
- The Chinese reminder-token section says the DIED TODAY token is placed whether or not the Undertaker is drunk or poisoned. The English How to Run does not mention drunkenness or poisoning.
- Second reading (D25): English inferred in `en-inferred-undertaker`, under undertaker.5.

**undertaker.6** · only in chinese · could change play: possibly

- English: absent
- Chinese: "因此如果送葬者在游戏中途产生，仍然要根据当前情况补放标记，而不是因为没有放置标记便不在夜晚告知送葬者信息。"
- The Chinese page says an Undertaker created mid-game still gets the token placed retroactively and is told that day's executed character that night. The English page does not cover an Undertaker created mid-game.
- Second reading (D25): English inferred in `en-inferred-undertaker`, under undertaker.6.

### monk (Monk / 僧侣)

**monk.1** · ability · could change play: unsure

- English: "Each night*, choose a player (not yourself): they are safe from the Demon tonight."
- Chinese: "每个夜晚*，你要选择除你以外的一名玩家：当晚恶魔的负面能力对他无效。"
- The English ability text says the player is "safe from the Demon"; the Chinese says "the Demon's harmful ability has no effect on him". The scope is worded differently (the Demon versus the Demon's harmful ability).
- Ruling: 2026-12-12, the session under D52. Align: the player the Monk chooses is safe tonight from every harmful effect of the Demon's ability, death included; "safe from the Demon" and "the Demon's harmful ability has no effect" say the same, as the English page's own clarification shows. / 对齐合并：僧侣选择的玩家当晚不受恶魔能力的任何有害效果影响，包括死亡；“免受恶魔伤害”与“恶魔的负面能力对他无效”意思相同，英文页面自己的说明也是如此。

**monk.2** · how to run · could change play: possibly

- English: "Put the Monk's '''SAFE''' reminder token by the chosen player's character token."
- Chinese: "若此时僧侣醉酒中毒，不放置该标记。"
- The Chinese reminder-token section says the SAFE token is not placed if the Monk is drunk or poisoned at that time. The English How to Run places the token with no such condition.
- Ruling: 2026-12-12, the session under D52. Align: a Monk who is drunk or poisoned when choosing protects nobody that night, so no SAFE reminder is placed; this follows from the general rules, as with innkeeper.2. / 对齐合并：选择时醉酒或中毒的僧侣当晚不保护任何人，因此不放置“保护”提示标记；这由通则得出，与 innkeeper.2 一致。

**monk.3** · how to run · could change play: possibly

- English: "At dawn, remove the '''SAFE''' reminder token."
- Chinese: "移除时机：在黎明时，或僧侣死亡或离场时。"
- The English page removes the SAFE token at dawn. The Chinese page removes it at dawn or when the Monk dies or leaves play.
- Ruling: 2026-12-12, the session under D52. Align: the protection ends at dawn, and also when the Monk dies or leaves play, as ruled for poisoner.2 and innkeeper.4. / 对齐合并：保护在黎明结束，僧侣死亡或离场时也结束，与 poisoner.2 和 innkeeper.4 的裁定一致。

**monk.4** · clarification · could change play: possibly

- English: "The Monk's protection also prevents all other harmful effects of the Demon's ability, such as poisoning or turning the protected player evil."
- Chinese: "[[僧侣]]能够保护的有害效果包括：死亡，醉酒，中毒，疯狂，阵营变化，来自与该玩家（保护目标）阵营不同的恶魔对他进行的角色变化，[[涡流]]的错误信息，等等。"
- The English page names poisoning and turning evil as examples. The Chinese page lists more protected effects: drunkenness, madness, character change by a Demon whose alignment differs from the target's, and the Vortox's false information.
- Ruling: 2026-12-12, the session under D52. Align: the protection covers every harmful effect of the Demon's ability on the protected player; the effects each text lists (death, drunkenness, poisoning, madness, alignment change, character change by a Demon of the other alignment, the Vortox's false information) are examples. / 对齐合并：保护涵盖恶魔能力对受保护玩家的一切有害效果；两种文本所列举的效果（死亡、醉酒、中毒、疯狂、阵营变化、来自不同阵营恶魔的角色变化、涡流的错误信息）都只是例子。

**monk.5** · only in chinese · could change play: possibly

- English: absent
- Chinese: "[[僧侣]]无法保护的效果包括：复活（[[沙巴洛斯]]和[[哈迪寂亚]]），来自与该玩家（保护目标）阵营相同的恶魔对他进行的角色变化，照看[[小怪宝]]，成为[[痢蛭]]的寄生对象"
- The Chinese page lists Demon effects the Monk does not stop: resurrection (Shabaloth, Al-Hadikhia), character change by a Demon of the same alignment as the target, babysitting Lil' Monsta, and becoming the Lleech's host (only the poisoning is prevented). The English page has no list of unprotected effects.
- Second reading (D25): English inferred in `en-inferred-monk`, under monk.5.

**monk.6** · clarification · could change play: unsure

- English: "If the Leviathan nominates and executes the Monk-protected player, good wins."
- Chinese: "如果利维坦提名并处决了僧侣上个夜晚保护的那名玩家，善良阵营获胜。"
- In the Leviathan jinx (and identically in the Riot jinx) the Chinese text says "the player the Monk protected last night"; the English says "the Monk-protected player" with no time reference.
- Ruling: 2026-12-12, the session under D52. Follow Chinese, as the owner ruled innkeeper.1: in the Leviathan and Riot jinxes, good wins if the Leviathan nominates and executes the player the Monk protected the previous night. / 依照中文，与所有者对 innkeeper.1 的裁定一致：在利维坦和暴乱的相克规则中，如果利维坦提名并处决了僧侣上个夜晚保护的那名玩家，善良阵营获胜。

### slayer (Slayer / 猎手)

**slayer.1** · ability · could change play: unsure

- English: "Once per game, during the day, publicly choose a player: if they are the Demon, they die."
- Chinese: "每局游戏限一次，你可以在白天时公开选择一名玩家：如果他是恶魔，他死亡。"
- The Chinese ability text says "you may" (你可以) publicly choose a player; the English ability text has no "may".
- 中文说明: 中文的能力说“你可以”在白天公开选择一名玩家；英文的能力没有“可以”。
- Ruling: 2026-12-12, the owner, on the dashboard. Follow Chinese: once per game, during the day, the Slayer may publicly choose a player; using the ability is optional. Owner's note: "it's really the same" / 依照中文：每局游戏限一次，猎手可以在白天公开选择一名玩家；使用能力不是必须的。

**slayer.2** · clarification · could change play: unsure

- English: "If the Slayer slays the Lleech host, the host dies."
- Chinese: "如果猎手选择了痢蛭的宿主，则宿主会死亡。"
- In the Lleech jinx the English condition is that the Slayer "slays" the host; the Chinese condition is that the Slayer "chooses" (选择了) the host.
- 中文说明: 在痢蛭的相克规则中，英文的条件是猎手“击杀”宿主；中文的条件是猎手“选择了”宿主。
- Ruling: 2026-12-12, the owner, on the dashboard. Follow Chinese: in the Lleech jinx, if the Slayer chooses the Lleech host, the host dies. Owner's note: "slayer 'chooses' the host to enable his ability (to shoot), then the host will die. This is the same..." / 依照中文：在痢蛭的相克规则中，如果猎手选择了痢蛭的宿主，宿主死亡。

**slayer.3** · only in chinese · could change play: unsure

- English: absent
- Chinese: "移除时机：猎手死亡或离场时。"
- The Chinese reminder-token section says the NO ABILITY token is removed when the Slayer dies or leaves play. The English page gives no instruction on removing it.
- Second reading (D25): English inferred in `en-inferred-slayer`, under slayer.3.

### soldier (Soldier / 士兵)

**soldier.1** · ability · could change play: unsure

- English: "You are safe from the Demon."
- Chinese: "恶魔的负面能力对你无效。"
- The English ability text says the Soldier is "safe from the Demon"; the Chinese says "the Demon's harmful ability has no effect on you". The scope is worded differently (the Demon versus the Demon's harmful ability).
- Ruling: 2026-12-12, the session under D52. Align: the Soldier is safe from every harmful effect of the Demon's ability, death included; "safe from the Demon" and "the Demon's harmful ability has no effect on you" say the same, as ruled for monk.1. / 对齐合并：士兵不受恶魔能力的任何有害效果影响，包括死亡；“免受恶魔伤害”与“恶魔的负面能力对你无效”意思相同，与 monk.1 的裁定一致。

**soldier.2** · example · could change play: possibly

- English: "However, because the Soldier cannot be killed by the Demon, nobody dies that night."
- Chinese: "因此通过镇长的能力造成夜晚无人死亡的操作不建议频繁发生。"
- Both pages give the Mayor-redirect example with the same outcome. The Chinese page adds a note that it only illustrates the Mayor's logic and that using the Mayor's ability to cause a no-death night is not recommended to happen often; the English page has no such note.
- Ruling: 2026-12-12, the session under D52. Align: in the example nobody dies, because the Soldier cannot be killed by the Demon; the Chinese note against causing such nights often is advice to the Storyteller and sets no rule. / 对齐合并：例子中当晚无人死亡，因为士兵不会被恶魔杀死；中文关于不宜频繁造成此类夜晚的备注是给说书人的建议，不构成规则。

**soldier.3** · clarification · could change play: possibly

- English: "The Soldier is also protected from all other harmful effects of the Demon's ability, such as poisoning or turning the Soldier evil."
- Chinese: "与[[僧侣]]的能力相似，[[士兵]]能够免疫的有害效果包括：死亡，醉酒，中毒，疯狂，阵营变化，来自与自身阵营不同的恶魔对他进行的角色变化，等等。"
- The English page names poisoning and turning evil as examples. The Chinese page lists more: drunkenness, madness, and character change by a Demon whose alignment differs from the Soldier's.
- Ruling: 2026-12-12, the session under D52. Align: the Soldier is immune to every harmful effect of the Demon's ability; the effects each text lists (death, drunkenness, poisoning, madness, alignment change, character change by a Demon of the other alignment) are examples, as ruled for monk.4. / 对齐合并：士兵免疫恶魔能力的一切有害效果；两种文本所列举的效果（死亡、醉酒、中毒、疯狂、阵营变化、来自不同阵营恶魔的角色变化）都只是例子，与 monk.4 的裁定一致。

**soldier.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "[[士兵]]无法免疫的效果包括：来自与该玩家（保护目标）阵营相同的恶魔对他进行的角色变化，照看[[小怪宝]]，成为[[痢蛭]]的寄生对象"
- The Chinese page lists Demon effects the Soldier is not immune to: character change by a Demon of the same alignment, babysitting Lil' Monsta, and becoming the Lleech's host (only the poisoning is prevented). The English page has no list of such effects.
- Second reading (D25): English inferred in `en-inferred-soldier`, under soldier.4.

### ravenkeeper (Ravenkeeper / 守鸦人)

**ravenkeeper.1** · clarification · could change play: yes

- English: "Each night*, the Leviathan chooses an alive player (different to previous nights): a chosen Ravenkeeper uses their ability but does not die."
- Chinese: "每个夜晚*，利维坦要选择一名存活的善良玩家（与之前的每个夜晚不同）：如果守鸦人被选择，他的能力生效但不会死亡。"
- In the Leviathan jinx the English says the Leviathan chooses "an alive player"; the Chinese says "an alive good player" (存活的善良玩家). The Riot jinx says "alive good player" in both languages.
- 中文说明: 在利维坦的相克规则中，英文说利维坦选择“一名存活的玩家”；中文说“一名存活的善良玩家”。暴乱的相克规则两种语言都说“存活的善良玩家”。
- Ruling: 2026-12-12, the session under D52. Follow Chinese: in the Leviathan jinx, the Leviathan chooses an alive good player, as the Riot jinx says in both languages and the English Sage page says of the Leviathan jinx. The Leviathan is in none of the three base scripts, so no Phase 1 outcome depends on it. / 依照中文：在利维坦的相克规则中，利维坦选择一名存活的善良玩家，与两种语言的暴乱相克规则以及英文贤者页面对利维坦相克规则的说法一致。利维坦不在三个基础剧本中，因此第一阶段没有结果取决于此。

**ravenkeeper.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "醉酒或中毒的[[守鸦人]]，或是以为自己是[[守鸦人]]的[[酒鬼]]或[[提线木偶]]如果在夜晚死亡，仍然会被唤醒并使用能力。"
- The Chinese page says a drunk or poisoned Ravenkeeper, or a Drunk or Marionette who thinks they are the Ravenkeeper, is still woken to use the ability when dying at night. The English page gives no instruction for these cases.
- Second reading (D25): English inferred in `en-inferred-ravenkeeper`, under ravenkeeper.2.

**ravenkeeper.3** · only in chinese · could change play: unsure

- English: absent
- Chinese: "只要[[守鸦人]]死在夜晚，不论因什么原因而死，他都能被唤醒并使用能力。"
- The Chinese page states explicitly that the Ravenkeeper is woken whatever the cause of the death at night. The English page says "If you die at night" without commenting on the cause.
- Second reading (D25): the English text already says this: "If the Ravenkeeper died tonight, wake them.". No English inferred.

### mayor (Mayor / 镇长)

**mayor.1** · clarification · could change play: possibly

- English: "that player does not die tonight."
- Chinese: "则当晚不会有玩家死亡。（但这种情况不建议频繁发生）"
- When the Storyteller redirects the Demon's attack to a dead player, the Soldier or a Monk-protected player, English says that chosen player does not die; Chinese says no player dies that night, and adds advice that this should not happen often.
- 中文说明: 当说书人把恶魔的攻击转移到一名死亡玩家、士兵或受僧侣保护的玩家身上时，英文说这名被选中的玩家不会死亡；中文说当晚不会有玩家死亡，并补充建议这种情况不应频繁发生。
- Ruling: 2026-12-12, the session under D52. Align: when the Storyteller redirects the Demon's attack to a player who cannot die from it, that attack kills nobody; the Chinese advice that this should not happen often is guidance, not a rule. / 对齐合并：当说书人把恶魔的攻击转移到一名不会因此死亡的玩家身上时，这次攻击不会杀死任何人；中文“不建议频繁发生”的建议是指导，不是规则。

**mayor.2** · ability · could change play: unsure

- English: "If you die at night, another player might die instead."
- Chinese: "如果你在夜晚即将死亡，可能会有一名其他玩家代替你死亡。"
- The English ability text says "if you die"; the Chinese ability text says "if you are about to die" and that another player dies "in your place". (The English summary bullets do use "would die".)
- 中文说明: 英文的能力说“如果你死亡”；中文的能力说“如果你即将死亡”，并说另一名玩家“代替你”死亡。（英文的概述要点确实用的是“将会死亡”。）
- Ruling: 2026-12-12, the session under D52. Align: if the Mayor would die at night, another player might die in the Mayor's place, as the English summary also says ("would die"). / 对齐合并：如果镇长在夜晚将会死亡，可能会有另一名玩家代替镇长死亡，英文概述也是这样说的（“将会死亡”）。

**mayor.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "显然此时已经达成了邪恶阵营的胜利条件"
- A translator's note in the Chinese Traveller bullet states that if only three players including Travellers are alive, evil's win condition has already been met, so at least three non-Traveller players must be alive for the Mayor win. English only says Travellers count and must be exiled first.
- Second reading (D25): English inferred in `en-inferred-mayor`, under mayor.3.

**mayor.4** · only in chinese · could change play: yes

- English: absent
- Chinese: "镇长的能力有效与否是在处决阶段结算的"
- Chinese says that although the win is declared at dusk, whether the Mayor's ability works is settled during the day (execution phase), and a rules-detail bullet adds that a Poisoner or other drunk/poison source therefore still blocks the Mayor win. English only says to declare the win at dusk and gives no timing for when the ability is checked.
- Second reading (D25): English inferred in `en-inferred-mayor`, under mayor.4.

**mayor.5** · only in chinese · could change play: yes

- English: absent
- Chinese: "代替[[镇长]]死亡的角色，其死亡原因会与[[镇长]]保持一致"
- Chinese says the player who dies instead of the Mayor dies from the same cause as the Mayor would have (example: a Sage dying in the Mayor's place from a Demon attack triggers its ability). English says nothing on the cause of the substitute death.
- Second reading (D25): English inferred in `en-inferred-mayor`, under mayor.5.

**mayor.6** · only in chinese · could change play: possibly

- English: absent
- Chinese: "代替[[镇长]]死亡的角色会被当作选中为该能力的目标"
- Chinese says the substitute counts as the chosen target of the killing ability (with a Moonchild example where the redirect makes the kill fail). English has no such statement.
- Second reading (D25): English inferred in `en-inferred-mayor`, under mayor.6.

**mayor.7** · only in chinese · could change play: possibly

- English: absent
- Chinese: "对于[[数学家]]获取的信息，可以+1或不变"
- Chinese gives a Mathematician interaction: when the Mayor cannot trigger the substitute-death ability, the Storyteller may count it as +1 or not, and is advised to prefer not counting it. English has nothing on this.
- Second reading (D25): English inferred in `en-inferred-mayor`, under mayor.7.

**mayor.8** · clarification · could change play: possibly

- English: "If the Leviathan and the Mayor are alive on day 5 & no execution occurs, good wins."
- Chinese: "（即使镇长是邪恶阵营也是如此。）"
- The Chinese Leviathan jinx adds that good wins even if the Mayor is evil; the English jinx does not address an evil Mayor.
- 中文说明: 中文的利维坦相克规则补充说，即使镇长是邪恶阵营，善良阵营也获胜；英文的相克规则没有提到邪恶的镇长。
- Ruling: 2026-12-12, the session under D52. Align: in the Leviathan jinx good wins, whatever the Mayor's alignment; the English "good wins" already sets no condition on it. The Leviathan is in none of the three base scripts. / 对齐合并：在利维坦的相克规则中，无论镇长是什么阵营，都是善良阵营获胜；英文的“善良阵营获胜”本来就没有对此设条件。利维坦不在三个基础剧本中。

**mayor.9** · clarification · could change play: unsure

- English: "The Mayor may choose to stop the riot."
- Chinese: "镇长可以停止暴乱的提名链。"
- The English Riot jinx says the Mayor may stop "the riot"; the Chinese says the Mayor may stop the Riot's "nomination chain".
- 中文说明: 英文的暴乱相克规则说镇长可以停止“暴乱”；中文说镇长可以停止暴乱的“提名链”。
- Ruling: 2026-12-12, the session under D52. Align: the riot the Mayor may stop is the Riot's chain of nominations; both say the same. The Riot is in none of the three base scripts. / 对齐合并：镇长可以停止的暴乱就是暴乱的提名链；两边说的是同一件事。暴乱不在三个基础剧本中。

**mayor.10** · only in english · could change play: unsure

- English: "The Mayor would never wake at night."
- Chinese: absent
- English (in the bluffing section) states that the Mayor never wakes at night and never learns that they were targeted and someone else died instead; the Chinese page has no such statement.

### virgin (Virgin / 贞洁者)

**virgin.1** · example · could change play: unsure

- English: "The {{Good|Washerwoman}} nominates the Virgin. The {{Good|Washerwoman}} dies, and voting ends."
- Chinese: "[[洗衣妇]]被处决，并且投票终止。"
- In the same example English says the Washerwoman "dies"; Chinese says the Washerwoman "is executed".
- 中文说明: 在同一个例子中，英文说洗衣妇“死亡”；中文说洗衣妇“被处决”。
- Ruling: 2026-12-12, the owner, in chat. Align: what the Virgin's ability causes is an execution; the death in the English example is what an execution normally leads to under the general rules, not a further effect of the Virgin. Owner's note: "the Virgin's ability should be an execution; the game's normal logic is that under normal circumstances an execution causes death. Being on the block, execution and death are three concepts." / 对齐合并：贞洁者的能力造成的是处决；英文例子中的死亡是一般规则下处决通常带来的结果，而不是贞洁者的额外效果。所有者的说明：“贞洁者带来的能力应该是‘处决’，游戏正常衍生的逻辑是‘在正常情况下处决会死亡’。‘站上处决台’、‘处决’和‘死亡’是三个概念。”

**virgin.2** · only in chinese · could change play: yes

- English: absent
- Chinese: "则说书人会宣布该玩家被处决但没有死亡（不会说明具体原因）"
- Chinese says a Townsfolk nominator who cannot die by execution (Fool, Sailor, a player protected by the Devil's Advocate) is declared executed but not dead, and the day still ends immediately. English How to Run says only that the nominating player is executed and "dies", with no case for a nominator who survives execution.
- Second reading (D25): English inferred in `en-inferred-virgin`, under virgin.2.

**virgin.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "由说书人来对以何种顺序结算这两个效果做出决定"
- Chinese says that if the Townsfolk nominator is also Witch-cursed, the curse and the Virgin execution trigger simultaneously and the Storyteller decides the order, preferring the result that yields more information. English has nothing on this.
- Second reading (D25): English inferred in `en-inferred-virgin`, under virgin.3.

**virgin.4** · only in chinese · could change play: unsure

- English: absent
- Chinese: "移除时机：贞洁者死亡或离场时。"
- Chinese states when the NO ABILITY reminder is removed (when the Virgin dies or leaves play); English only says when to place it.
- Second reading (D25): English inferred in `en-inferred-virgin`, under virgin.4.

**virgin.5** · clarification · could change play: unsure

- English: "since it registers as a Townsfolk"
- Chinese: "因为他可能会被当作镇民"
- About the Spy triggering the Virgin, English says the Spy "registers" as a Townsfolk; Chinese says the Spy "might be" registered as a Townsfolk.
- 中文说明: 关于间谍触发贞洁者，英文说间谍“被当作”镇民；中文说间谍“可能会”被当作镇民。
- Ruling: 2026-12-12, the owner, in chat. Follow Chinese: the Spy might register as a Townsfolk to the Virgin, and the Storyteller decides whether it does. / 依照中文：间谍可能会被贞洁者当作镇民，是否如此由说书人决定。

**virgin.6** · only in english · could change play: unsure

- English: "You would never wake during the night."
- Chinese: absent
- English (bluffing section) states the Virgin never wakes at night; the Chinese page does not state this.

### butler (Butler / 管家)

**butler.1** · how to run · could change play: possibly

- English: "They point at any player."
- Chinese: "让管家指向除自己外的任意一名玩家。"
- English How to Run lets the Butler point at "any player"; Chinese How to Run says any player other than themself. (Both ability texts exclude the Butler.)
- Ruling: 2026-12-12, the session under D52. Align: the Butler chooses a player other than themself, as both ability lines say; "any player" in How to Run sets no further rule, as ruled for chambermaid.1. / 对齐合并：管家选择除自己以外的一名玩家，两种语言的能力描述都如此；运行说明中的“任意玩家”不另立规则，与 chambermaid.1 的裁定一致。

**butler.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "若此时管家醉酒中毒，不放置该标记。"
- Chinese says the MASTER reminder is not placed if the Butler is drunk or poisoned when choosing; English says to mark the chosen player and gives no drunk/poisoned exception.
- Second reading (D25): English inferred in `en-inferred-butler`, under butler.2.

**butler.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "移除时机：在黄昏时，或管家死亡或离场时。"
- Chinese states the MASTER reminder is removed at dusk, or when the Butler dies or leaves play; English gives no removal timing.
- Second reading (D25): English inferred in `en-inferred-butler`, under butler.3.

**butler.4** · clarification · could change play: yes

- English: "or if the Master lowers their hand before their vote is tallied, the Butler must lower their hand too."
- Chinese: "即使[[管家]]的投票被说书人统计后主人在自己的票被统计之前又把手放下，[[管家]]的票依然会被计算且不算作弊。"
- English says that if the Master lowers their hand before the Master's vote is tallied, the Butler must lower theirs too. Chinese adds that if the Butler's vote was already counted while the Master's hand was up and the Master then lowers their hand before being counted, the Butler's vote still counts and is not cheating.
- Ruling: 2026-12-12, the session under D52. Align: a Butler's vote counted while the Master's hand was up stands, because a vote is a hand that is up when the Storyteller reaches it, and the Butler may be counted before the Master; the English instruction to lower the hand concerns votes not yet counted. / 对齐合并：主人举手时已被统计的管家票依然有效，因为说书人数到时举着的手即为一票，管家也可能在主人之前被统计；英文“须放下手”针对的是尚未统计的票。

**butler.5** · only in chinese · could change play: unsure

- English: absent
- Chinese: "对于[[管家]]的作弊行为，不要以“不好的事”来进行处罚"
- Chinese instructs the Storyteller not to punish an illegal Butler vote with in-game penalties and says such a vote remains counted and valid; English says to tally the vote anyway and talk privately later, but has no statement about penalties.
- Second reading (D25): English inferred in `en-inferred-butler`, under butler.5.

**butler.6** · only in chinese · could change play: unsure

- English: absent
- Chinese: "[[管家]]玩家可以在交流阶段公开声明自己是[[管家]]，并询问主人自己可以参与针对哪些玩家的提名投票"
- Chinese gives running advice for clockwise tallying when the Master sits after the Butler (encourage raising hands early) and for online games (the Butler may publicly ask the Master which votes to join). English has no such guidance.
- Second reading (D25): English inferred (a recommendation to the Storyteller) in `en-inferred-butler`, under butler.6.

**butler.7** · only in english · could change play: unsure

- English: "You would wake each night, including the first night, and select a player."
- Chinese: absent
- English (bluffing section) states explicitly that the Butler wakes on the first night too; the Chinese page only says "each night" and has no explicit first-night statement.

### drunk (Drunk / 酒鬼)

**drunk.1** · how to run · could change play: yes

- English: "put the Drunk's '''IS THE DRUNK''' reminder token by any Townsfolk character token, changing that player's character to the '''Drunk'''."
- Chinese: "将酒鬼的“是酒鬼”提示标记放置在用于替换的那名镇民角色标记旁，用于提醒那名玩家的角色实际上是酒鬼。"
- English How to Run says the reminder goes by "any" Townsfolk token and that this changes that player into the Drunk; Chinese How to Run says it goes by the Townsfolk token that was added as the replacement, as a reminder that this player is the Drunk. (The Chinese reminder-token section separately says "one of the Townsfolk tokens".)
- 中文说明: 英文的“运作方式”说，提示标记放在“任意”一个镇民角色标记旁，并且这会把那名玩家的角色变为酒鬼；中文的“运作方式”说，提示标记放在作为替换加入的那个镇民角色标记旁，用于提醒这名玩家是酒鬼。（中文的提示标记一节另外说的是“其中一个镇民角色标记”。）
- Ruling: 2026-12-12, the owner, on the dashboard. Follow Chinese: the IS THE DRUNK reminder goes by the Townsfolk token that was added as the replacement, as a reminder that this player is the Drunk. Owner's note: "It is describing the off-line face-to-face character drawing process. So either is fine. We can follow the zh text." / 依照中文：“是酒鬼”提示标记放在作为替换加入的那个镇民角色标记旁，用于提醒这名玩家是酒鬼。

**drunk.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "如果[[酒鬼]]醉酒或中毒，他不会有任何变化。"
- Chinese says a Drunk who is made drunk or poisoned is unchanged and keeps believing they are a Townsfolk, because this kind of ability is not disabled by drunkenness or poison. English does not address this.
- Second reading (D25): English inferred in `en-inferred-drunk`, under drunk.2.

**drunk.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "说书人无法欺骗一个未转变阵营的[[酒鬼]]说他的阵营发生了变化。"
- Chinese limits what the Storyteller may falsely tell the Drunk: nothing outside "believing they are a Townsfolk" (no false alignment change), but they may be told they became another Townsfolk such as the Farmer. English only says the Storyteller may give false information.
- Second reading (D25): English inferred in `en-inferred-drunk`, under drunk.3.

**drunk.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "咖啡师的“清醒且健康”效果能够让能获取信息的[[酒鬼]]在生效期间内获得正确信息。"
- Chinese gives a Barista interaction (the Drunk gets true information while "sober and healthy"); English has no such interaction.
- Second reading (D25): English inferred in `en-inferred-drunk`, under drunk.4.

**drunk.5** · only in chinese · could change play: unsure

- English: absent
- Chinese: "移除时机：酒鬼离场时。"
- Chinese states the IS THE DRUNK reminder is placed after all character tokens are collected back into the Grimoire and removed when the Drunk leaves play; English gives the placement step but no removal timing.
- Second reading (D25): English inferred in `en-inferred-drunk`, under drunk.5.

### recluse (Recluse / 陌客)

**recluse.1** · ability · could change play: unsure

- English: "You might register as evil & as a Minion or Demon, even if dead."
- Chinese: "你可能会被当作邪恶阵营、爪牙角色或恶魔角色，即使你已死亡。"
- English joins the two parts with "&" (evil and as a Minion or Demon); Chinese lists three alternatives separated by commas and "or" (evil alignment, Minion character, or Demon character).
- 中文说明: 英文用“&”连接两部分（邪恶阵营，以及爪牙或恶魔角色）；中文列出三个并列的选项，用逗号和“或”分隔（邪恶阵营、爪牙角色或恶魔角色）。
- Ruling: 2026-12-12, the owner, in chat. Follow English, as offered: registering as evil and as a Minion or Demon go together, as ruled for spy.2. / 依照英文（按所给选项）：被当作邪恶阵营与被当作爪牙或恶魔角色是一起的，与 spy.2 的裁定一致。

**recluse.2** · how to run · could change play: possibly

- English: "Each time the Recluse is targeted by an ability that detects or affects evil characters, choose which character and alignment the Recluse registers as."
- Chinese: "每当因游戏规则或角色能力的效果要探查或影响玩家的阵营或角色，且陌客因此被选中为目标时，由你决定陌客被当作哪种角色和哪种阵营。"
- English limits the Storyteller's choice to abilities that detect or affect "evil characters"; Chinese applies it whenever a game rule or an ability detects or affects a player's alignment or character and the Recluse is the target.
- 中文说明: 英文把说书人的选择限定在探查或影响“邪恶角色”的能力；中文则在任何游戏规则或能力探查或影响玩家的阵营或角色、且陌客是目标时都适用。
- Ruling: 2026-12-12, the owner, in chat. Follow English: the Storyteller chooses the character and alignment the Recluse registers as each time the Recluse is targeted by an ability that detects or affects evil characters, as ruled for spy.4. / 依照英文：每当陌客成为探查或影响邪恶角色的能力的目标时，由说书人决定陌客被当作哪种角色和哪种阵营，与 spy.4 的裁定一致。

**recluse.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "阵营与角色是独立判断的"
- Chinese states alignment and character are decided independently, so the Recluse can register as a "good Demon" or an "evil Recluse" to abilities that detect both. English has no such statement.
- Second reading (D25): English inferred in `en-inferred-recluse`, under recluse.3.

**recluse.4** · only in chinese · could change play: unsure

- English: absent
- Chinese: "希望各位说书人在有[[陌客]]在场的对局中为玩家提供良好的游戏体验而非寻求创意。"
- Chinese adds Storyteller guidance that many Recluse rulings are "allowed but not recommended" and to favour player experience over creativity; English says the Storyteller chooses "whatever is most interesting".
- Second reading (D25): English inferred (a recommendation to the Storyteller) in `en-inferred-recluse`, under recluse.4.

**recluse.5** · clarification · could change play: unsure

- English: "The Recluse might register as the Demon to the Sage."
- Chinese: "陌客可能会被贤者当作杀死他的恶魔。"
- The Chinese Sage jinx specifies the Recluse may register as "the Demon that killed" the Sage; English says only "the Demon".
- 中文说明: 中文的贤者相克规则指明陌客可能被当作“杀死他的恶魔”；英文只说“恶魔”。
- Ruling: 2026-12-12, the owner, in chat. Align: both texts mean the same thing: the Recluse might register to the Sage as the Demon that killed the Sage. / 对齐合并：两种文本意思相同：陌客可能会被贤者当作杀死贤者的恶魔。

**recluse.6** · clarification · could change play: unsure

- English: "If the Recluse registers as evil to the Ogre, the Ogre learns that they are evil."
- Chinese: "如果陌客被食人魔当作邪恶阵营，食人魔会得知自己转变为邪恶。"
- English says the Ogre "learns that they are evil" (who "they" is is not explicit); Chinese says the Ogre learns that the Ogre itself has turned evil.
- 中文说明: 英文说食人魔得知“they are evil”（英文代词“they”指谁并不明确）；中文说食人魔得知自己已转变为邪恶。
- Ruling: 2026-12-12, the owner, in chat. Follow Chinese: the Ogre learns that the Ogre itself has turned evil. / 依照中文：食人魔得知自己已转变为邪恶。

**recluse.7** · only in english · could change play: unsure

- English: "You would never wake, learn anything, or act during the day."
- Chinese: absent
- English (bluffing section) states the Recluse never wakes, learns anything or acts; the Chinese page has no such statement.

### saint (Saint / 圣徒)

**saint.1** · example · could change play: possibly

- English: "so the {{Traveler|Scapegoat}} dies instead."
- Chinese: "因此[[替罪羊]]代替[[圣徒]]被处决。"
- In the Scapegoat example English says the Saint is executed and the Scapegoat "dies instead"; Chinese says the Scapegoat "is executed instead of" the Saint. The two texts differ on who counts as executed.
- Ruling: 2026-12-12, the session under D52. Align: the Scapegoat is executed in the Saint's place and the Saint does not die; the English Undertaker page says the same of the Scapegoat's execution. / 对齐合并：替罪羊代替圣徒被处决，圣徒没有死亡；英文送葬者页面对替罪羊的处决也是如此说明。

**saint.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "照看[[小怪宝]]的[[圣徒]]如果作为场上最后一名存活的恶魔被处决，善良阵营会获胜。"
- Chinese gives a Lil' Monsta interaction: a Saint babysitting Lil' Monsta who is executed as the last living Demon makes good win. English has no such interaction.
- Second reading (D25): English inferred in `en-inferred-saint`, under saint.2.

**saint.3** · only in english · could change play: unsure

- English: "You would never wake, learn anything, or act during the day, except on your execution, at which point the game is already over."
- Chinese: absent
- English (bluffing section) states the Saint never wakes, learns or acts; the Chinese page has no such statement.

### poisoner (Poisoner / 投毒者)

**poisoner.1** · only in chinese · could change play: possibly

- English: absent
- Chinese: "若此时投毒者醉酒中毒，不放置该标记。"
- Chinese says the POISONED reminder is not placed if the Poisoner is drunk or poisoned when choosing; English says the chosen player becomes poisoned and gets the reminder, with no exception stated.
- Second reading (D25): English inferred in `en-inferred-poisoner`, under poisoner.1.

**poisoner.2** · how to run · could change play: yes

- English: "Each dusk, the poisoned player becomes '''healthy'''—remove their '''POISONED''' reminder."
- Chinese: "移除时机：白天阶段结束时，或投毒者死亡或离场时。"
- English removes the poison at each dusk (and has one example where the Poisoner becomes the Imp); Chinese additionally says the reminder is removed when the Poisoner dies or leaves play, and words the regular removal as "when the day phase ends".
- 中文说明: 英文在每个黄昏移除中毒（并有一个投毒者成为小恶魔的例子）；中文另外说，投毒者死亡或离场时也移除该提示标记，并把常规的移除表述为“白天阶段结束时”。
- Ruling: 2026-12-12, the owner, in chat. Align: both apply, combined into one rule. The poisoned player becomes healthy at each dusk (English), worded in Chinese as when the day phase ends, and also when the Poisoner dies or leaves play (Chinese). / 对齐合并：两者都适用，合并为一条规则。中毒的玩家在每个黄昏恢复健康（英文；中文表述为白天阶段结束时），投毒者死亡或离场时也恢复健康（中文）。

**poisoner.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "每个夜晚，你要选择一名玩家：他会中毒到下个黄昏。"
- Chinese states the ability could equally be written "poisoned until the next dusk" and that the printed wording is only a simplification for new players. English has no such restatement.
- Second reading (D25): the English text already says this: "Each dusk, the poisoned player becomes '''healthy'''—remove their '''POISONED''' reminder.". No English inferred.

**poisoner.4** · clarification · could change play: unsure

- English: "Each night, the Poisoner chooses someone to poison for that night and the entire next day."
- Chinese: "每个夜晚，投毒者会选择一名玩家在当晚的剩余时间和接下来的一整个白天阶段里中毒。"
- English says poisoned "for that night"; Chinese says "for the rest of that night".
- 中文说明: 英文说中毒“在当晚”；中文说中毒“在当晚的剩余时间”。
- Ruling: 2026-12-12, the owner, on the dashboard. Align: both texts mean the same thing, so they are combined into one rule: the chosen player is poisoned for the rest of that night and the whole next day. Owner's note: "the chinese text actually means exactly the same." / 对齐合并：两种文本意思相同，合并为一条规则：被选中的玩家在当晚的剩余时间和接下来的一整个白天里中毒。

**poisoner.5** · clarification · could change play: unsure

- English: "(e.g. {{Good|Butler}}, {{Good|Chef}} who has gotten their info)"
- Chinese: "（比如你是[[陌客]]，或者已经给出过信息的[[厨师]]）"
- As an example of a character "unaffected by poison", English names the Butler; Chinese names the Recluse.
- 中文说明: 作为“不受中毒影响”的角色的例子，英文举的是管家，中文举的是陌客。
- Ruling: 2026-12-12, the owner, on the dashboard. Follow English: the example of a character unaffected by poison is the Butler. / 依照英文：不受中毒影响的角色的例子是管家。

**poisoner.6** · only in english · could change play: possibly

- English: "If the {{Evil|Imp}} chooses to kill themselves, the {{Evil|Scarlet Woman}} will become the new Demon... unless you poison them first!"
- Chinese: absent
- English (tips) describes poisoning the Scarlet Woman so that another Minion becomes the Imp when the Imp kills itself; the Chinese Poisoner page omits this interaction.

### spy (Spy / 间谍)

**spy.1** · ability · could change play: unsure

- English: "Each night, you see the Grimoire."
- Chinese: "每个夜晚，你能查看魔典。"
- English says "you see the Grimoire"; Chinese says "you can look at the Grimoire".
- 中文说明: 英文说“你看到魔典”；中文说“你能查看魔典”。
- Ruling: 2026-12-12, the owner, in chat. Follow English: each night the Spy is always shown the Grimoire. / 依照英文：每个夜晚，间谍总是会看到魔典。

**spy.2** · ability · could change play: unsure

- English: "You might register as good & as a Townsfolk or Outsider, even if dead."
- Chinese: "你可能会被当作善良阵营、镇民角色或外来者角色，即使你已死亡。"
- English joins the two parts with "&" (good and as a Townsfolk or Outsider); Chinese lists three alternatives (good alignment, Townsfolk character, or Outsider character).
- 中文说明: 英文用“&”连接两部分（善良阵营，以及镇民或外来者角色）；中文列出三个并列的选项（善良阵营、镇民角色或外来者角色）。
- Ruling: 2026-12-12, the owner, in chat. Follow English, as offered: registering as good and as a Townsfolk or Outsider go together. / 依照英文（按所给选项）：被当作善良阵营与被当作镇民或外来者角色是一起的。

**spy.3** · clarification · could change play: possibly

- English: "If any character has an ability that detects Townsfolk or Outsiders, then the Spy might register as a specific Townsfolk or Outsider to that player."
- Chinese: "如果任何角色的能力会探查或影响镇民角色或外来者角色，间谍可能会被那名角色当作是一个特定的镇民或外来者角色。"
- English covers abilities that "detect" Townsfolk or Outsiders; Chinese covers abilities that "detect or affect" them.
- 中文说明: 英文涵盖“探查”镇民或外来者的能力；中文涵盖“探查或影响”它们的能力。
- Ruling: 2026-12-12, the owner, in chat. Align: the Spy might register as a specific Townsfolk or Outsider to abilities that detect or affect Townsfolk or Outsiders; the English How to Run (spy.4) already says "detects or affects". / 对齐合并：对于探查或影响镇民或外来者角色的能力，间谍可能会被当作一个特定的镇民或外来者角色；英文的运行说明（spy.4）本就写作“探查或影响”。

**spy.4** · how to run · could change play: possibly

- English: "Each time the Spy is targeted by an ability that detects or affects good characters, choose what character and alignment the Spy registers as."
- Chinese: "每当因游戏规则或角色能力的效果要探查或影响玩家的阵营或角色，且间谍因此被选中为目标时，由你决定间谍被当作哪种角色和哪种阵营。"
- English limits the Storyteller's choice to abilities that detect or affect "good characters"; Chinese applies it whenever a game rule or an ability detects or affects a player's alignment or character and the Spy is the target.
- 中文说明: 英文把说书人的选择限定在探查或影响“善良角色”的能力；中文则在任何游戏规则或能力探查或影响玩家的阵营或角色、且间谍是目标时都适用。
- Ruling: 2026-12-12, the owner, in chat. Follow English: the Storyteller chooses the character and alignment the Spy registers as each time the Spy is targeted by an ability that detects or affects good characters. / 依照英文：每当间谍成为探查或影响善良角色的能力的目标时，由说书人决定间谍被当作哪种角色和哪种阵营。

**spy.5** · only in chinese · could change play: yes

- English: absent
- Chinese: "仅在暗流涌动这一剧本的实体版本中，[[间谍]]的夜晚顺序位于[[投毒者]]（首夜）和[[僧侣]]（非首夜）之后"
- Chinese says that only in the physical Trouble Brewing edition the Spy acts after the Poisoner (first night) and the Monk (other nights), so does not see the Imp's DEAD or the Butler's MASTER reminders and still sees the Grimoire on the night the Imp kills itself; otherwise the Spy should be woken near dawn as in the online order. The English page gives no position in the night order.
- Second reading (D25): English inferred in `en-inferred-spy`, under spy.5.

**spy.6** · only in chinese · could change play: yes

- English: absent
- Chinese: "如果[[间谍]]醉酒或中毒，说书人对他展示的魔典内容可能会是错误的。"
- Chinese says seeing the Grimoire is "gaining information", so a drunk or poisoned Spy may be shown a false Grimoire. English does not address a drunk or poisoned Spy.
- Second reading (D25): English inferred in `en-inferred-spy`, under spy.6.

**spy.7** · only in chinese · could change play: possibly

- English: absent
- Chinese: "间谍查看魔典时，除去角色标记和提示标记之外，还能查看玩家的阵营。"
- Chinese says the Spy also sees every player's alignment, shown by whether a character token is upright or upside-down. English only mentions (in tips) reminder tokens and "the alignment of any Travellers".
- Second reading (D25): English inferred in `en-inferred-spy`, under spy.7.

**spy.8** · only in chinese · could change play: possibly

- English: absent
- Chinese: "如果说书人选择在展示完后放回剧本盒，则[[间谍]]无法看到这一信息。"
- Chinese says whether the Demon's three bluffs are visible to the Spy depends on whether the Storyteller leaves them in the Grimoire or returns them to the box. English has nothing on this.
- Second reading (D25): English inferred in `en-inferred-spy`, under spy.8.

**spy.9** · only in chinese · could change play: possibly

- English: absent
- Chinese: "来将[[间谍]]在魔典中的角色标记替换成其他角色标记"
- Chinese says the Storyteller should not swap the Spy's own token in the Grimoire for another character token to pass extra information to characters who can see the Grimoire. English has no such instruction.
- Second reading (D25): English inferred in `en-inferred-spy`, under spy.9.

**spy.10** · only in chinese · could change play: possibly

- English: absent
- Chinese: "[[间谍]]是有可能被当作“善良的间谍”或者是“邪恶的镇民”的"
- Chinese states alignment and character are decided independently, so the Spy can register as a "good Spy" or an "evil Townsfolk". English says the Storyteller chooses "what character and alignment" but has no explicit independence statement.
- Second reading (D25): English inferred in `en-inferred-spy`, under spy.10.

**spy.11** · only in chinese · could change play: possibly

- English: absent
- Chinese: "在线上游戏中，[[间谍]]不应该也无法看到说书人做的任何自定义笔记。"
- Chinese says the Storyteller may record information by means other than reminder tokens and the Spy does not learn it, and cannot see custom notes online. English has nothing on Storyteller notes.
- Second reading (D25): English inferred in `en-inferred-spy`, under spy.11.

**spy.12** · only in chinese · could change play: unsure

- English: absent
- Chinese: "想办法在白天时私下与[[间谍]]沟通"
- Chinese instructs the Storyteller to privately explain to the Spy any unusual reminder-token placement so the Spy reads the Grimoire correctly. English only says to keep the Grimoire tidy and correctly oriented.
- Second reading (D25): English inferred in `en-inferred-spy`, under spy.12.

**spy.13** · only in chinese · could change play: unsure

- English: absent
- Chinese: "希望各位说书人在有[[间谍]]在场的对局中为玩家提供良好的游戏体验而非寻求创意。"
- Chinese adds Storyteller guidance that many Spy rulings are "allowed but not recommended"; English has no such caution.
- Second reading (D25): English inferred (a recommendation to the Storyteller) in `en-inferred-spy`, under spy.13.

**spy.14** · only in chinese · could change play: possibly

- English: absent
- Chinese: "[[戏子]]：互为克星的角色在同一时间里只能有其中一个角色在场。"
- Chinese lists two extra jinxes with characters from the Chinese-only 华灯 series (戏子 and 戏子（改）): only one of the jinxed pair may be in play. The English jinx list has no such entries.
- Second reading (D25): English inferred in `en-inferred-spy`, under spy.14.

### scarletwoman (Scarlet Woman / 红唇女郎)

**scarletwoman.1** · clarification · could change play: yes

- English: "If five or more players are alive when the Imp kills themself at night, the Scarlet Woman must become the new Imp."
- Chinese: "（前提是，红唇女郎此时能力正常生效）"
- Chinese adds the condition that this applies only if the Scarlet Woman's ability is working at that moment; the English sentence has no such condition.
- 中文说明: 中文补充了一个条件：只有当红唇女郎此时能力正常生效时才适用；英文的这句话没有这个条件。
- Ruling: 2026-12-12, the session under D52. Align: if the Imp kills itself with five or more players alive, the Scarlet Woman becomes the new Imp, provided her ability is working at that moment, as the general rules on abilities already give. / 对齐合并：小恶魔自杀时若有五名或更多玩家存活，红唇女郎成为新的小恶魔，前提是她此时能力正常生效，这本就是一般能力规则的结果。

**scarletwoman.2** · how to run · could change play: possibly

- English: "mark the Scarlet Woman with the '''IS THE DEMON''' reminder"
- Chinese: "交换恶魔与红唇女郎的角色，并用红唇女郎的“是恶魔”标记标记原恶魔"
- English (and the Chinese How to Run) mark the Scarlet Woman with IS THE DEMON; the Chinese reminder-token section additionally recommends swapping the characters of the dead Demon and the Scarlet Woman and putting the IS THE DEMON reminder on the original Demon.
- 中文说明: 英文（以及中文的运行说明）用“是恶魔”标记标记红唇女郎；中文的提示标记部分另外建议交换已死恶魔与红唇女郎的角色，并把“是恶魔”标记放在原恶魔旁。
- Ruling: 2026-12-12, the session under D52. Align: the Scarlet Woman becomes the Demon. The Chinese token swap with the IS THE DEMON reminder is a recommended way to record this in a physical Grimoire; the engine records the change of character itself, not the tokens. / 对齐合并：红唇女郎变成恶魔。中文所述的交换标记并放置“是恶魔”提示标记，是在实体魔典中记录这一变化的推荐做法；引擎记录的是角色变化本身，而不是标记。

**scarletwoman.3** · only in chinese · could change play: unsure

- English: absent
- Chinese: "移除时机：当红唇女郎变成的这个恶魔角色离场时。"
- Chinese states the IS THE DEMON reminder is placed only when no spare Demon token is available and is removed when that Demon leaves play; English gives no placement condition or removal timing.
- Second reading (D25): English inferred in `en-inferred-scarletwoman`, under scarletwoman.3.

**scarletwoman.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "[[红唇女郎]]不会因此变成[[痢蛭]]"
- Chinese gives a Leech interaction: if exactly five non-Traveller players are alive before the host dies, the Scarlet Woman does not become the Leech, because the host and the Leech do not die simultaneously and fewer than five are alive when the Leech dies. English has no such interaction.
- Second reading (D25): English inferred in `en-inferred-scarletwoman`, under scarletwoman.4.

**scarletwoman.5** · clarification · could change play: unsure

- English: "If there would be two Demons, one of which was the Scarlet Woman, the Scarlet Woman becomes the Scarlet Woman again."
- Chinese: "如果即将出现两名存活的恶魔，其中之一是由红唇女郎转变的，则红唇女郎变成的恶魔会变回红唇女郎。"
- In the Al-Hadikhia jinx English says "two Demons"; Chinese says "two living Demons".
- 中文说明: 在哈迪寂亚的相克规则中，英文说“两名恶魔”；中文说“两名存活的恶魔”。
- Ruling: 2026-12-12, the owner, in chat. Follow Chinese: in the Al-Hadikhia jinx only living Demons count; the Scarlet Woman becomes the Scarlet Woman again only if there would be two living Demons, one of them the Scarlet Woman. / 依照中文：在哈迪寂亚的相克规则中只计算存活的恶魔；只有即将出现两名存活的恶魔、其中之一是红唇女郎时，红唇女郎才变回红唇女郎。

**scarletwoman.6** · clarification · could change play: unsure

- English: "If there would be two Demons, one of which was the Scarlet Woman, the Scarlet Woman remains the Scarlet Woman."
- Chinese: "如果即将出现两名存活的恶魔，其中之一是由红唇女郎转变的，红唇女郎不会变成恶魔。"
- In the Fang Gu jinx English says "two Demons"; Chinese says "two living Demons".
- 中文说明: 在方古的相克规则中，英文说“两名恶魔”；中文说“两名存活的恶魔”。
- Ruling: 2026-12-12, the owner, in chat. Follow Chinese: in the Fang Gu jinx only living Demons count; the Scarlet Woman stays the Scarlet Woman only if there would be two living Demons, one of them the Scarlet Woman. / 依照中文：在方古的相克规则中只计算存活的恶魔；只有即将出现两名存活的恶魔、其中之一是红唇女郎时，红唇女郎才不会变成恶魔。

**scarletwoman.7** · clarification · could change play: unsure

- English: "If Lil' Monsta dies with 5 or more players alive, the Scarlet Woman babysits Lil' Monsta for the rest of the game."
- Chinese: "如果在五名及以上的玩家存活时照看小怪宝的玩家死亡，之后红唇女郎必须要一直照看小怪宝。"
- English triggers when "Lil' Monsta dies"; Chinese triggers when "the player babysitting Lil' Monsta dies".
- 中文说明: 英文的触发条件是“小怪宝死亡”；中文的触发条件是“照看小怪宝的玩家死亡”。
- Ruling: 2026-12-12, the owner, in chat. Align: the two triggers are the same event. Lil' Monsta is a Demon not bound to one character: a Minion babysits it, and who babysits may change from night to night. By the game rules, the death of the player babysitting it right now is Lil' Monsta dying. Owner's note: "lil' monsta is a special demon that doesn't bind with a specific character, the minions take care of it on each night and it might transfer from one to another. You should differentiate the concept that 'the one taking care of him right now dies' always leads to lil' monsta dies, this is about the game rules." / 对齐合并：两种触发条件是同一事件。小怪宝是一个不与某个角色绑定的恶魔：由爪牙照看它，照看者每晚可能变化。按照游戏规则，此刻照看它的玩家死亡就是小怪宝死亡。所有者的说明（原文为英文）：小怪宝是一个特殊的恶魔，不与特定角色绑定，爪牙每晚照看它，它可能从一名爪牙转到另一名爪牙；应当分清这个概念：“此刻照看它的人死亡”总是导致小怪宝死亡，这属于游戏规则。

**scarletwoman.8** · only in chinese · could change play: possibly

- English: absent
- Chinese: "[[孟婆]]：如果恶魔选择死亡且红唇女郎即将变成恶魔，改为恶魔与红唇女郎交换角色，随后原恶魔死亡。"
- Chinese lists three extra jinxes with characters from the Chinese-only 华灯 series (梼杌, 入殓师, 孟婆). The English jinx list has no such entries.
- Second reading (D25): English inferred in `en-inferred-scarletwoman`, under scarletwoman.8.

### baron (Baron / 男爵)

**baron.1** · example · could change play: unsure

- English: "The game is being set up for fifteen players, with nine Townsfolk, two Outsiders, three Minions, and one Demon."
- Chinese: "有九名镇民，两名外来者（[[圣徒]]和[[管家]]），三名爪牙，和一名恶魔。"
- The Chinese example names the two Outsiders already in the setup (Saint and Butler) before saying the Storyteller "must" add the Drunk and the Recluse; the English example does not say which Outsiders are already present.
- Ruling: 2026-12-12, the session under D52. Align: in the example the Baron adds two Outsiders to a setup that already has two; the Chinese only names those two (Saint, Butler), and no count or outcome changes. / 对齐合并：例子中男爵在已有两名外来者的配置上再加入两名外来者；中文只是写出了已有的两名（圣徒、管家），人数与结果都不变。

### imp (Imp / 小恶魔)

**imp.1** · how to run · could change play: possibly

- English: "The chosen player '''dies'''—put the Imp's '''DEAD''' reminder by the chosen player's character token in the Grimoire and put a shroud on it."
- Chinese: "放置条件：小恶魔选择的玩家当前存活，且能被小恶魔杀死，且小恶魔未醉酒中毒，那么在该玩家的角色标记旁放置"
- English How to Run says the chosen player dies and gets the DEAD reminder, with no conditions; the Chinese reminder-token section places it only if the chosen player is alive, can be killed by the Imp, and the Imp is not drunk or poisoned. (The Chinese How to Run paragraph itself matches the English.)
- Ruling: 2026-12-12, the session under D52. Align: the Imp's chosen player dies; the Chinese conditions (the player is alive, can be killed by the Imp, and the Imp is not drunk or poisoned) are what already follows from the general rules on death, drunkenness and poisoning, and from the Soldier and Monk. / 对齐合并：小恶魔选择的玩家死亡；中文的条件（该玩家存活、能被小恶魔杀死、小恶魔未醉酒或中毒）本来就由关于死亡、醉酒与中毒的通则以及士兵和僧侣的规则得出。

**imp.2** · only in chinese · could change play: unsure

- English: absent
- Chinese: "移除时机：在黎明时宣布死亡玩家后，说书人可以任由自己方便来进行移除。"
- Chinese states the DEAD reminder may be removed at the Storyteller's convenience after the dawn announcement; English gives no removal timing.
- Second reading (D25): English inferred in `en-inferred-imp`, under imp.2.

## Bad Moon Rising

### grandmother (Grandmother / 祖母)

**grandmother.1** · how to run · could change play: possibly

- English: "When preparing the first night, choose a Grandchild by marking any good character with the '''GRANDCHILD''' reminder."
- Chinese: "放置条件：放置在一个善良角色或能被当作善良角色的角色标记旁边。"
- The Chinese reminder rules allow the Grandchild marker on a good character or a character that can be treated (register) as a good character; the English only says "any good character". (The Chinese "how to run" paragraph itself also says only "任意一个善良角色".)
- Ruling: 2026-12-12, the session under D52. Align: the Grandchild is a player who is good or who registers as good to the Grandmother, the Storyteller deciding registration as ruled for spy.4; as ruled for investigator.5. / 对齐合并：孙子是善良玩家或被祖母当作善良的玩家，是否被当作由说书人决定（与 spy.4 的裁定一致）；与 investigator.5 的裁定一致。

**grandmother.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "在绝大多数情况下，祖母得知的角色都应该是善良角色。"
- The Chinese adds a rule detail that the character shown to the Grandmother should be a good character "in the vast majority of cases", with a rationale about what an evil character would reveal; this wording leaves room for exceptions. The English has no such statement and only describes the Grandchild as a good Townsfolk or Outsider.
- Second reading (D25): English inferred (a recommendation to the Storyteller) in `en-inferred-grandmother`, under grandmother.2.

### sailor (Sailor / 水手)

**sailor.1** · how to run · could change play: unsure

- English: "Each night, wake the Sailor. They point at any player."
- Chinese: "让水手指向任意一名存活玩家。"
- The English "How to Run" says the Sailor points at any player; the Chinese says any alive player. (Both ability texts say an alive player.)
- Ruling: 2026-12-12, the session under D52. Align: the Sailor chooses an alive player, as both ability lines say; prompting a new choice when the Sailor points at a dead player only enforces that, as ruled for chambermaid.1. / 对齐合并：水手选择一名存活的玩家，两边的能力都如此；指向已死亡的玩家时提醒重新选择只是执行这一限制，与 chambermaid.1 的裁定一致。

**sailor.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "若此时水手醉酒中毒，不放置该标记。"
- The Chinese states that if the Sailor is drunk or poisoned when choosing, no DRUNK reminder is placed (nobody becomes drunk). The English page does not state this.
- Second reading (D25): English inferred in `en-inferred-sailor`, under sailor.2.

**sailor.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "移除时机：在黄昏时，或水手死亡或离场时。"
- The Chinese says the Sailor's DRUNK reminder is removed at dusk or when the Sailor dies or leaves play. The English page gives only "until dusk" and does not say the drunkenness ends when the Sailor dies or leaves.
- Second reading (D25): English inferred in `en-inferred-sailor`, under sailor.3.

### chambermaid (Chambermaid / 侍女)

**chambermaid.1** · clarification · could change play: possibly

- English: "If the Chambermaid chooses a dead player accidentally, the Storyteller prompts them to choose again."
- Chinese: "如果侍女不小心选择了已死亡的玩家或是自己，说书人应提醒她重新选择。"
- The Chinese says the Storyteller prompts a new choice when the Chambermaid chooses a dead player or herself; the English mentions only a dead player. The Chinese also points to a separate page (互动干扰) for details, which is not among the compared files.
- Ruling: 2026-12-12, the session under D52. Align: the Chambermaid chooses 2 alive players other than herself, as both ability lines say; prompting a new choice when she picks a dead player or herself only enforces that. / 对齐合并：侍女选择除自己以外的两名存活玩家，两边的能力都如此；选择了死亡玩家或自己时提醒重新选择只是执行这一限制。

**chambermaid.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "[[引路人]]：侍女会得知引路人是否醒来，即使她是在引路人之前醒来。"
- The Chinese lists an extra jinx with a character (引路人, from the Chinese-only 华灯 series) that the English page does not list. The Mathematician jinx is in both.
- Second reading (D25): English inferred in `en-inferred-chambermaid`, under chambermaid.2.

**chambermaid.3** · example · could change play: unsure

- English: "Later, Chambermaid chooses the {{Evil|Shabaloth}} and the {{Good|Fool}}."
- Chinese: "同一晚，[[侍女]]选择了[[沙巴洛斯]]和[[弄臣]]。"
- The English example says "Later"; the Chinese says "the same night". The result (a "0") is the same in both, but the English wording does not fix which night the second choice happens on.
- Ruling: 2026-12-12, the session under D52. Align: the second choice is on the same night, as the English example's sequence shows; the result and the rule are the same. / 对齐合并：第二次选择在同一晚，英文例子的顺序也表明如此；结果与规则相同。

### innkeeper (Innkeeper / 旅店老板)

**innkeeper.1** · clarification · could change play: possibly

- English: "If the Leviathan nominates and executes an Innkeeper-protected player, good wins."
- Chinese: "如果利维坦提名并处决了旅店老板上个夜晚保护的其中一名玩家，善良阵营获胜。"
- In the Leviathan jinx (and identically in the Riot jinx) the English says "an Innkeeper-protected player"; the Chinese says "one of the players the Innkeeper protected the previous night". The English does not say which night's protection counts, while both pages say the protection marker is removed at dawn.
- 中文说明: 在利维坦的相克规则中（暴乱的相克规则也相同），英文说“受旅店老板保护的玩家”；中文说“旅店老板上个夜晚保护的其中一名玩家”。英文没有说明哪一晚的保护算数，而两边的页面都说保护标记在黎明时移除。
- Ruling: 2026-12-12, the owner, in chat. Follow Chinese: in the Leviathan and Riot jinxes, good wins if the Leviathan nominates and executes one of the players the Innkeeper protected the previous night. / 依照中文：在利维坦和暴乱的相克规则中，如果利维坦提名并处决了旅店老板上个夜晚保护的其中一名玩家，善良阵营获胜。

**innkeeper.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "若此时旅店老板醉酒中毒，不放置该标记。"
- The Chinese states that if the Innkeeper is drunk or poisoned when choosing, the "cannot die" reminders are not placed. The English page has no explicit instruction for this (it only describes the case of the Innkeeper being made drunk by their own choice).
- Second reading (D25): English inferred in `en-inferred-innkeeper`, under innkeeper.2.

**innkeeper.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "放置时机：在成功放置了旅店老板的“不会死亡”提示标记后。"
- The Chinese says the DRUNK reminder is placed only after the "cannot die" reminders were successfully placed, so a drunk or poisoned Innkeeper makes nobody drunk. The English does not say whether a malfunctioning Innkeeper still makes one chosen player drunk.
- Second reading (D25): English inferred in `en-inferred-innkeeper`, under innkeeper.3.

**innkeeper.4** · only in chinese · could change play: possibly

- English: "At dawn, remove the '''SAFE''' reminders."
- Chinese: "移除时机：在黎明时，或旅店老板死亡或离场时。"
- The Chinese says the "cannot die" reminders are removed at dawn or when the Innkeeper dies or leaves play, and likewise the DRUNK reminder at dusk or when the Innkeeper dies or leaves ("移除时机：在黄昏时，或旅店老板死亡或离场时。"). The English gives only dawn and dusk.
- 中文说明: 中文说“不会死亡”提示标记在黎明时、或旅店老板死亡或离场时移除，“醉酒”提示标记同样在黄昏时、或旅店老板死亡或离场时移除。英文只给出黎明和黄昏。
- Ruling: 2026-12-12, the session under D52. Align: the protection ends at dawn and the drunkenness at dusk, and both also end when the Innkeeper dies or leaves play, as ruled for poisoner.2. / 对齐合并：保护在黎明结束，醉酒在黄昏结束；旅店老板死亡或离场时两者也都结束，与 poisoner.2 的裁定一致。

**innkeeper.5** · clarification · could change play: unsure

- English: "They are also safe from death caused by Outsiders, Minions, Townsfolk, and Travellers."
- Chinese: "受保护的玩家也不会因为外来者、爪牙、镇民和旅行者的能力而死亡。"
- The English says protected players are safe from death "caused by" those character types; the Chinese says they do not die "because of the abilities of" those character types. The Chinese wording is narrower if a death can be caused by such a character other than through an ability.
- 中文说明: 英文说受保护的玩家不会因这些类型的角色“造成”的死亡而死亡；中文说他们不会因这些类型角色的“能力”而死亡。如果这类角色能以能力之外的方式造成死亡，中文的说法范围更窄。
- Ruling: 2026-12-12, the session under D52. Align: the protected players cannot die that night, whatever the cause; the sentence naming the character types only gives examples. / 对齐合并：受保护的玩家当晚不会死亡，无论死因为何；列举角色类型的那句话只是举例。

### gambler (Gambler / 赌徒)

**gambler.1** · only in chinese · could change play: possibly

- English: absent
- Chinese: "若此时赌徒醉酒中毒，则无论猜测正确与否，均不放置该标记。"
- The Chinese states that a drunk or poisoned Gambler does not die whether the guess is right or wrong (and that the death marker is placed only if the Gambler "can die"). The English page says nothing about a drunk or poisoned Gambler.
- Second reading (D25): English inferred in `en-inferred-gambler`, under gambler.1.

### exorcist (Exorcist / 驱魔人)

**exorcist.1** · ability · could change play: yes

- English: "the Demon, if chosen, learns who you are then doesn't wake tonight."
- Chinese: "如果你选中了恶魔，他会得知你是驱魔人，但他当晚不会因其自身能力而被唤醒。"
- The English ability text says the chosen Demon "doesn't wake tonight" without qualification; the Chinese ability text says the Demon does not wake tonight "due to their own ability". (The English "How to Run" section separately says the Demon still wakes for other characters' abilities.)
- Ruling: 2026-12-12, the session under D52. Align: a Demon chosen by the Exorcist learns who the Exorcist is and is not woken that night to use its own ability; it is still woken if another character's ability needs it, as both pages' How to Run say. / 对齐合并：被驱魔人选中的恶魔会得知谁是驱魔人，并且当晚不会因其自身能力而被唤醒；如果其他角色的能力需要，仍会被唤醒，两边页面的运行说明都如此。

**exorcist.2** · how to run · could change play: possibly

- English: "Later tonight, do not wake the Demon."
- Chinese: "当晚的后续时段中，不要因为恶魔的自身能力唤醒恶魔。"
- The English instruction is an unqualified "do not wake the Demon"; the Chinese instruction is "do not wake the Demon for the Demon's own ability". Both pages follow this with a paragraph saying the Demon may still be woken by other characters' abilities.
- Ruling: 2026-12-12, the session under D52. Align: later that night the Storyteller does not wake the chosen Demon for its own ability but may wake it for other characters' abilities, as ruled for exorcist.1. / 对齐合并：当晚后续时段中，说书人不因恶魔的自身能力唤醒被选中的恶魔，但可以因其他角色的能力唤醒它，与 exorcist.1 的裁定一致。

**exorcist.3** · clarification · could change play: unsure

- English: "Each night, the Exorcist chooses a player."
- Chinese: "除首个夜晚以外的每个夜晚，驱魔人都需要选择一名玩家。"
- The English summary bullet says "Each night"; the Chinese bullet says "each night except the first". (Both ability texts carry the asterisk and both "How to Run" sections say except the first night.)
- Ruling: 2026-12-12, the session under D52. Align: the Exorcist chooses a player each night except the first, as both ability lines (night*) and both How to Run sections say; the English summary's "Each night" is shorthand. / 对齐合并：驱魔人在除首个夜晚以外的每个夜晚选择一名玩家，两边的能力（夜晚*）和两边的运行说明都如此；英文概要中的“每个夜晚”只是简写。

**exorcist.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "（如果驱魔人指向上一夜选择过的玩家，摇头表示否定，并让他指向另一名玩家。）"
- The Chinese "how to run" tells the Storyteller to shake their head and have the Exorcist choose again if they point at last night's player. The English states the restriction but gives no instruction for an invalid choice.
- Second reading (D25): English inferred in `en-inferred-exorcist`, under exorcist.4.

**exorcist.5** · only in chinese · could change play: possibly

- English: absent
- Chinese: "不论驱魔人是否醉酒中毒，都要放置该标记。"
- The Chinese says the CHOSEN reminder is placed even when the Exorcist is drunk or poisoned (so the "different to last night" restriction is tracked regardless). The English does not say whether a drunk or poisoned Exorcist's choice is marked.
- Second reading (D25): English inferred in `en-inferred-exorcist`, under exorcist.5.

**exorcist.6** · only in chinese · could change play: possibly

- English: absent
- Chinese: "移除时机：在驱魔人选择了下一个目标后，或驱魔人死亡或离场时。"
- The Chinese says the CHOSEN reminder stays until the Exorcist chooses the next target, or the Exorcist dies or leaves play. The English never says when the CHOSEN reminder is removed (relevant to how long a player counts as "Exorcist-chosen").
- Second reading (D25): English inferred in `en-inferred-exorcist`, under exorcist.6.

**exorcist.7** · only in chinese · could change play: possibly

- English: absent
- Chinese: "[[姑获鸟]]：一名已获得过爪牙能力的姑获鸟被驱魔人选中，他能够因为爪牙的能力被唤醒。"
- The Chinese lists an extra jinx with a character (姑获鸟, from the Chinese-only 华灯 series) that the English page does not list. The Leviathan, Riot and Yaggababble jinxes are in both.
- Second reading (D25): English inferred in `en-inferred-exorcist`, under exorcist.7.

### gossip (Gossip / 造谣者)

**gossip.1** · only in chinese · could change play: yes

- English: absent
- Chinese: "因此如果造谣者在游戏中途产生，仍然要根据当前情况补放标记（如果那个玩家在白天进行了公开声明且为真）"
- The Chinese says that if a Gossip comes into being mid-game, the ability still applies retroactively: if that player made a true public statement that day, a player still dies that night. The English page says nothing about a Gossip created mid-game.
- Second reading (D25): English inferred in `en-inferred-gossip`, under gossip.1.

**gossip.2** · only in chinese · could change play: possibly

- English: "They lose their ability, so their statement does not kill anyone tonight."
- Chinese: "若此时造谣者醉酒中毒，或造谣者死亡或离场，则直接移除该标记。"
- The Chinese says that if the Gossip is drunk or poisoned (or dead, or has left play) when their turn comes at night, the marker is removed and nobody dies. The English covers only the dead Gossip (in an example) and the opposite case of drunk by day but sober at night; it does not state what happens when the Gossip is drunk or poisoned at night.
- Ruling: 2026-12-12, the session under D52. Adopt: a Gossip who is drunk, poisoned, dead or out of play when their night turn comes kills nobody, as the general rules on abilities already give; drunkenness and poisoning are judged at the night turn, not at the statement. / 采纳：如果造谣者在夜晚轮到其行动时醉酒、中毒、死亡或已离场，则无人死亡，这本就是一般能力规则的结果；醉酒和中毒按夜晚行动时判断，而不是按发表言论时。

### courtier (Courtier / 侍臣)

**courtier.1** · ability · could change play: possibly

- English: "Once per game, at night, choose a character: they are drunk for 3 nights & 3 days."
- Chinese: "每局游戏限一次，在夜晚时，你可以选择一个角色：如果该角色在场，该角色之一从当晚开始醉酒三天三夜。"
- The Chinese ability text adds "you may" (optional), "if that character is in play", "one of that character" and "starting tonight"; the English ability text has none of these words. (The English summary and "How to Run" sections do say the Courtier may decline, that it starts immediately, and that only one copy is made drunk.)
- 中文说明: 中文的能力描述多了“你可以”（可选择不使用）、“如果该角色在场”、“该角色之一”和“从当晚开始”；英文的能力描述没有这些字眼。（英文的角色简介和运作方式确实说侍臣可以不使用能力、效果立即开始，且只让其中一个该角色醉酒。）
- Ruling: 2026-12-13, the owner, on the dashboard. Follow Chinese: once per game, at night, the Courtier may choose a character; choosing is optional. If that character is in play, one player of that character is drunk for three nights and three days, starting that night. / 依照中文：每局游戏限一次，在夜晚时，侍臣可以选择一个角色，选择不是必须的；如果该角色在场，该角色之一从当晚开始醉酒三天三夜。

**courtier.2** · clarification · could change play: possibly

- English: "The Courtier only makes one of them drunk."
- Chinese: "如果此时有多个该角色在场，由说书人选择其中一个角色并在这个角色标记旁放置。"
- For several copies of the chosen character in play, the Chinese says the Storyteller chooses which one becomes drunk. The English says only one becomes drunk but does not say who chooses.
- 中文说明: 当所选角色有多个在场时，中文说由说书人选择其中哪一个醉酒；英文只说只有其中一个醉酒，没有说由谁选择。
- Ruling: 2026-12-13, the owner, on the dashboard. Follow Chinese: when several players of the chosen character are in play, the Storyteller chooses which one of them becomes drunk. / 依照中文：如果所选角色有多个在场，由说书人选择其中哪一个醉酒。

**courtier.3** · only in chinese · could change play: yes

- English: absent
- Chinese: "如果侍臣死亡或离场，则改为移除标记。"
- The Chinese says the Courtier's DRUNK reminders are removed if the Courtier dies or leaves play, ending the drunkenness early. The English page describes the drunkenness pausing while the Courtier is drunk or poisoned but says nothing about the Courtier dying or leaving.
- Second reading (D25): English inferred in `en-inferred-courtier`, under courtier.3.

**courtier.4** · how to run · could change play: unsure

- English: "The next night, replace the '''DRUNK 1''' reminder with the '''DRUNK 2''' reminder."
- Chinese: "移除时机：在黄昏时，将醉酒1替换成醉酒2，不论此时侍臣是否醉酒中毒。"
- The Chinese reminder rules fix the advance of the counter at dusk and say it advances whether or not the Courtier is drunk or poisoned at that time. The English says only "the next night" and does not explicitly say the counter keeps advancing while the Courtier is drunk or poisoned.
- 中文说明: 中文的提示标记规则规定计数在黄昏时推进，并说无论侍臣此时是否醉酒中毒都会推进；英文只说“下一个夜晚”，也没有明确说在侍臣醉酒中毒期间计数照常推进。
- Ruling: 2026-12-13, the owner, on the dashboard. Follow Chinese: the Courtier's DRUNK reminders advance at dusk (DRUNK 1 becomes DRUNK 2, DRUNK 2 becomes DRUNK 3, and DRUNK 3 is removed and the Courtier gets NO ABILITY), whether or not the Courtier is drunk or poisoned at that time. / 依照中文：侍臣的醉酒标记在黄昏时推进（醉酒1替换为醉酒2，醉酒2替换为醉酒3，醉酒3被移除并为侍臣放置失去能力标记），不论此时侍臣是否醉酒中毒。

**courtier.5** · how to run · could change play: unsure

- English: "The Courtier uses their ability while drunk. Nothing happens, but they are not woken again."
- Chinese: "放置时机：当醉酒3放置且到达下一次黄昏时，或侍臣在醉酒中毒期间选择使用自己的能力时。"
- The Chinese says the NO ABILITY reminder is placed either at the dusk after DRUNK 3, or immediately when the Courtier uses the ability while drunk or poisoned. The English places NO ABILITY only at the end of the three nights and, for the drunk case, says only that the Courtier is not woken again.
- 中文说明: 中文说“无能力”提示标记在两种时机放置：放置“醉酒3”后的下一个黄昏，或侍臣在醉酒中毒期间使用能力时立即放置；英文只在三个夜晚结束时放置“无能力”，对于醉酒的情况只说侍臣不会再被唤醒。
- Ruling: 2026-12-13, the owner, on the dashboard. Follow Chinese: the NO ABILITY reminder is placed on the Courtier either at the dusk after DRUNK 3 was placed, or as soon as the Courtier uses the ability while drunk or poisoned. / 依照中文：“失去能力”标记在两种时机之一放置在侍臣旁：放置醉酒3后的下一个黄昏，或侍臣在醉酒中毒期间使用能力时立即放置。

**courtier.6** · example · could change play: unsure

- English: "For the next three nights, the {{Evil|Shabaloth}} acts but cannot kill anybody."
- Chinese: "从今晚起的三个夜晚，[[沙巴洛斯]]能够行动，但是无法杀死任何人。"
- The English example says "the next three nights"; the Chinese says "three nights starting from tonight". The English wording could be read as the three nights after the night of the choice.
- 中文说明: 英文的例子说“接下来的三个夜晚”，中文说“从今晚起的三个夜晚”。英文的措辞可能被理解为作出选择当晚之后的三个夜晚。
- Ruling: 2026-12-13, the owner, on the dashboard. Follow Chinese: the three nights of drunkenness start on the night the Courtier makes the choice. / 依照中文：醉酒的三个夜晚从侍臣作出选择的当晚开始计算。

**courtier.7** · clarification · could change play: unsure

- English: "a drunk {{Good|Tinker}} can no longer die randomly"
- Chinese: "醉酒的[[造谣者]]不能再随机死亡"
- In the tips section, where the English names the Tinker as the character that can no longer die randomly when drunk, the Chinese names the Gossip (造谣者). Reported because it is a statement of what drunkenness does to a named character, not only strategy.
- 中文说明: 在玩家提示中，英文说醉酒后不能再随机死亡的是修补匠，中文说的却是造谣者。之所以列出，是因为这是在说醉酒对某个具体角色的影响，而不只是策略建议。
- Ruling: 2026-12-13, the owner, on the dashboard. Follow Chinese: the player tip's example names the Gossip (造谣者), not the Tinker. The tip is strategy advice and sets no rule beyond the general rule that a drunk character's ability does not work. / 依照中文：玩家提示中的例子是造谣者，而不是修补匠。该提示是策略建议，除“醉酒角色的能力不生效”这一一般规则外，不另设规则。

### professor (Professor / 教授)

**professor.1** · ability · could change play: unsure

- English: "Once per game, at night*, choose a dead player: if they are a Townsfolk, they are resurrected."
- Chinese: "每局游戏限一次，在夜晚时*，你可以选择一名死亡的玩家：如果他是镇民，你会将他起死回生。"
- The Chinese ability text says "you may choose" (optional); the English ability text says "choose" with no "may". (The English summary says the Professor "can choose" and the "How to Run" lets them shake their head no.)
- Ruling: 2026-12-12, the session under D52. Follow Chinese, consistent with the earlier rulings on optional choices: once per game, at night*, the Professor may choose a dead player; choosing is optional. / 依照中文，与此前关于可选选择的裁定一致：每局游戏限一次，在夜晚时*，教授可以选择一名死亡的玩家；选择不是必须的。

**professor.2** · only in chinese · could change play: yes

- English: absent
- Chinese: "如果在城镇广场上没有死亡玩家，则无需唤醒教授（即使可能已经有人死亡，但还未被说书人告知）。"
- The Chinese says the Professor need not be woken when no player is shown as dead in the town square, even if someone has already died but has not yet been announced. The English says to wake the Professor each night except the first, with no such exception.
- Second reading (D25): English inferred in `en-inferred-professor`, under professor.2.

**professor.3** · only in chinese · could change play: yes

- English: absent
- Chinese: "[[侍女]]也不会因此检测到教授因为自身能力被唤醒。"
- The Chinese adds an interaction: in the situation of finding 2, the Chambermaid does not detect the Professor as having woken due to their ability. The English page has no such interaction.
- Second reading (D25): English inferred in `en-inferred-professor`, under professor.3.

**professor.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "[[狸猫]]：如果狸猫与使用过能力的教授交换角色，新教授仍然失去能力。"
- The Chinese lists a jinx with a character (狸猫, from the Chinese-only 华灯 series); the English page lists no jinxes for the Professor.
- Second reading (D25): English inferred in `en-inferred-professor`, under professor.4.

**professor.5** · clarification · could change play: unsure

- English: "If they had a "first night only" or "you start knowing" ability, they immediately wake to use it again, as soon as the Professor goes to sleep."
- Chinese: "如果复活的镇民有“在你的首个夜晚”的能力，则会在教授重新入睡后立即被唤醒来使用这类能力。"
- The English names two kinds of ability ("first night only" and "you start knowing"); the Chinese bullet names one ("on your first night", the Chinese glossary's rendering of "start knowing"). Whether the Chinese phrase is meant to cover both kinds is not stated in the bullet (the Chinese "how to run" speaks of characters woken only on the first night).
- Ruling: 2026-12-12, the session under D52. Align: a resurrected Townsfolk whose ability works only on the first night ("You start knowing" in English, 在你的首个夜晚 in Chinese) wakes as soon as the Professor goes to sleep to use it again. Every pinned such ability is worded both ways. / 对齐合并：被复活的镇民若其能力只在首个夜晚生效（英文为 "You start knowing"，中文为“在你的首个夜晚”），会在教授入睡后立即被唤醒再次使用该能力。所有已固定的此类能力两种表述都对应。

### minstrel (Minstrel / 吟游诗人)

**minstrel.1** · clarification · could change play: unsure

- English: "If Legion died by execution today, Legion keeps their ability, but the Minstrel might learn they are Legion."
- Chinese: "如果军团死于处决，所有军团保留能力，但吟游诗人可能会在当晚得知今天白天死于处决的玩家是军团。"
- In the Legion jinx the Chinese specifies that all Legion keep their ability, and that the Minstrel might learn "that night" that "the player executed today" is Legion. The English says "Legion keeps their ability" and "might learn they are Legion" without saying when or exactly what is learned.
- 中文说明: 在与军团的相克规则中，中文明确说所有军团都保留能力，并说吟游诗人可能在“当晚”得知“今天白天死于处决的玩家”是军团；英文只说“军团保留能力”和“可能得知他们是军团”，没有说明何时得知，也没有说明具体得知什么。
- Ruling: 2026-12-13, the owner, on the dashboard. Follow Chinese: under the Legion jinx, if Legion died by execution, every Legion keeps their ability, and the Minstrel might learn that night that the player who died by execution today is Legion. / 依照中文：在与军团的相克规则下，如果军团死于处决，所有军团都保留能力，且吟游诗人可能会在当晚得知今天白天死于处决的玩家是军团。

**minstrel.2** · only in chinese · could change play: yes

- English: absent
- Chinese: "吟游诗人死亡或离场时，也要移除此标记。"
- The Chinese says the EVERYONE IS DRUNK reminder is also removed when the Minstrel dies or leaves play, ending the drunkenness early. The English only says the reminder is removed at dusk tomorrow.
- Second reading (D25): English inferred in `en-inferred-minstrel`, under minstrel.2.

### tealady (Tea Lady / 茶艺师)

**tealady.1** · only in chinese · could change play: unsure

- English: absent
- Chinese: "移除时机：茶艺师死亡或离场时，或由于动态检测条件不满足时。"
- The Chinese states explicitly that the "cannot die" reminders are removed when the Tea Lady dies or leaves play. The English page only describes removing them when a neighbour is evil and does not mention the Tea Lady dying or leaving.
- Second reading (D25): English inferred in `en-inferred-tealady`, under tealady.1.

### fool (Fool / 弄臣)

No difference found.

### pacifist (Pacifist / 和平主义者)

No difference found.

### goon (Goon / 莽夫)

**goon.1** · how to run · could change play: yes

- English: "The next dusk, the player that the Goon made drunk becomes '''sober'''—remove the Goon's '''DRUNK''' reminder."
- Chinese: "移除时机：在黄昏时，或莽夫死亡或离场时。"
- The Chinese reminder section says the Goon's DRUNK reminder is also removed when the Goon dies or leaves play. The English text only gives the next dusk as the end of the drunkenness.
- Ruling: 2026-12-14, the session under D52. Align: the player the Goon made drunk becomes sober at the next dusk, and also when the Goon dies or leaves play, as ruled for poisoner.2; the general rules already end a dead player's persistent effects (glossary, both languages). / 对齐合并：被莽夫致醉的玩家在下一个黄昏恢复清醒，莽夫死亡或离场时也恢复清醒，与 poisoner.2 的裁定一致；一般规则本就规定玩家死亡时其能力的持续效果立即结束（两种语言的术语表）。

**goon.2** · example · could change play: possibly

- English: "The {{Evil|Shabaloth}} attacks the Goon, then the {{Good|Gossip}}."
- Chinese: "[[沙巴洛斯]]攻击了[[莽夫]]和[[造谣者]]。"
- English states the order of the two attacks (Goon first, then Gossip; next night "the {{Good|Gambler}} then the Goon"), and the stated outcome depends on that order. Chinese says "the Goon and the Gossip" and "[[赌徒]]和[[莽夫]]" without stating an order.
- Ruling: 2026-12-14, the session under D52. Align: the Shabaloth chooses the Goon, then the Gossip, and the next night the Gambler, then the Goon. The Chinese example lists them in that order, and its stated outcome holds only in that order. / 对齐合并：沙巴洛斯先选择莽夫再选择造谣者，下一个夜晚先选择赌徒再选择莽夫。中文范例按同样顺序列出，其所述结果也只有按此顺序才成立。

**goon.3** · only in chinese · could change play: unsure

- English: absent
- Chinese: "（此范例假设了侍女是当夜首个使用能力选择莽夫的角色，且莽夫仍为善良，因此在本该得知0的基础上因为醉酒所以得知了1）"
- Chinese adds the assumptions behind the Chambermaid example (Chambermaid is the first to choose the Goon that night, the Goon is still good, the true answer would have been 0). English gives the example with no assumptions stated.
- Second reading (D25): English inferred in `en-inferred-goon`, under goon.3.

**goon.4** · example · could change play: unsure

- English: "The next day, the Goon is evil."
- Chinese: "在下一个白天，[[莽夫]]转变为邪恶阵营。"
- English says the Goon is (already) evil the next day. The Chinese sentence reads as the Goon turning evil on the next day. The rest of the example (Tinker executed again and dies) is the same.
- Ruling: 2026-12-14, the session under D52. Align: the Goon changes alignment at night, when chosen. The English example states only that the Goon is evil on the next day; the Chinese 转变为 is read as that resulting state, not as a change made during the day. / 对齐合并：莽夫在夜晚被选择时改变阵营。英文范例只说莽夫在下一个白天是邪恶阵营；中文的“转变为”按此结果状态理解，不表示在白天发生转变。

**goon.5** · only in chinese · could change play: unsure

- English: absent
- Chinese: "放置时机：每个夜晚，莽夫第一次被其他玩家使用自身能力（不论该能力是否会产生任何效果，是否该玩家在选择时醉酒中毒）选择时。"
- Chinese says the Goon triggers regardless of whether the choosing player's ability would have any effect. English only covers the case where the choosing player was already drunk or poisoned.
- Second reading (D25): English inferred in `en-inferred-goon`, under goon.5.

### lunatic (Lunatic / 疯子)

**lunatic.1** · only in chinese · could change play: possibly

- English: absent
- Chinese: "在线上游戏中，你可以不依照实体的初始设置规则进行游戏设置，而是在任何情况下（疯子以为的恶魔与真恶魔同一种类或不同种类皆可）都向疯子和真恶魔发送恶魔角色标记。"
- Chinese adds an alternative setup procedure for online games (send a Demon token to both the Lunatic and the real Demon, and tell all players the distribution differs from the physical rules). English has no such instruction.
- Second reading (D25): English inferred in `en-inferred-lunatic`, under lunatic.1.

**lunatic.2** · how to run · could change play: possibly

- English: "Wake the real Demon, point at the Lunatic, show the Lunatic token to the real Demon, and point at the players that the Lunatic chose."
- Chinese: "移除时机：在黎明时。（由于可能在中途会有新的恶魔产生，而疯子的能力是持续暴露型能力，为了保证所有的恶魔都能在当晚正确地接受到信息，最好是在黎明时再进行移除。）"
- Chinese says the CHOSEN reminders stay until dawn so that a new Demon created during the night also receives the Lunatic's choices that night. English only describes showing the choices to the real Demon before it acts and says nothing about a Demon created mid-night.
- Ruling: 2026-12-14, the owner, in chat. Follow Chinese: the Lunatic's CHOSEN reminders stay until dawn, and a Demon created later in the night also learns that night which players the Lunatic chose. / 依照中文：疯子的“被选择”标记保留到黎明，当晚稍后（中途）产生的恶魔也会在当晚得知疯子选择了哪些玩家。

**lunatic.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "** [[戏子（改）]]：疯子不会因为戏子（改）能力参与互认，也不会因为戏子（改）的能力醉酒。"
- Chinese lists an extra jinx with a character (戏子（改）) that does not appear on the English page. English lists only the Mathematician jinx.
- Second reading (D25): English inferred in `en-inferred-lunatic`, under lunatic.3.

### tinker (Tinker / 修补匠)

No difference found.

### moonchild (Moonchild / 月之子)

**moonchild.1** · example · could change play: possibly

- English: "The {{Evil|Shabaloth}} regurgitates the Moonchild."
- Chinese: "[[沙巴洛斯]]当晚再次吞食了[[月之子]]，并在下一夜将其反刍。"
- In Chinese the Shabaloth eats the Moonchild again that same night and regurgitates it the following night. English only says the Shabaloth regurgitates the Moonchild, with no second attack and no stated night.
- 中文说明: 中文里沙巴洛斯在当晚再次吞食了月之子，并在下一夜将其反刍。英文只说沙巴洛斯反刍了月之子，没有第二次攻击，也没有说是哪一夜。
- Ruling: 2026-12-12, the session under D52. Align: the two versions of the example differ only in how the Shabaloth acts; when and how the Shabaloth regurgitates is the Shabaloth's own rule, and the Moonchild's rule is the same in both. / 对齐合并：两个版本的例子只是沙巴洛斯的行动不同；沙巴洛斯何时、如何反刍是沙巴洛斯自己的规则，月之子的规则两边相同。

**moonchild.2** · clarification · could change play: possibly

- English: "If the Moonchild is drunk or poisoned at night but was sober and healthy when they chose a player today, that player doesn't die."
- Chinese: "或者在夜晚行动轮到月之子的行动时月之子醉酒中毒，或月之子离场，则移除此标记。"
- Chinese fixes the check at the moment the Moonchild's turn comes in the night order, and also cancels the kill (removes the DEAD reminder) if the Moonchild has left play. English only says "at night" and does not mention the Moonchild leaving play.
- 中文说明: 中文把判断时刻定在夜晚行动顺序轮到月之子时，并且在月之子离场时也取消这次死亡（移除“死亡”提示标记）。英文只说“在夜晚”，没有提到月之子离场。
- Ruling: 2026-12-12, the session under D52. Follow Chinese, consistent with the ruling on sweetheart.3 and the night order (D57): whether the Moonchild is drunk or poisoned is judged when the Moonchild's turn comes in the night order, and the kill is cancelled if the Moonchild has left play (not merely died). / 依照中文，与 sweetheart.3 的裁定及夜晚顺序（D57）一致：月之子是否醉酒中毒，在夜晚行动顺序轮到月之子时判断；如果月之子已离场（而不仅是死亡），则取消这次死亡。

### godfather (Godfather / 教父)

**godfather.1** · only in chinese · could change play: yes

- English: absent
- Chinese: "特殊说明：由于教父的能力为回溯型能力，因此如果教父在游戏中途产生，仍然要根据当前情况补放标记，而不是因为没有放置标记便不在夜晚唤醒教父。"
- Chinese says a Godfather created mid-game still wakes to kill tonight if an Outsider died earlier that day. English says nothing about a Godfather created mid-game.
- Second reading (D25): English inferred in `en-inferred-godfather`, under godfather.1.

**godfather.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "放置条件：在死亡的外来者角色标记旁放置，而不论此时教父是否醉酒中毒。"
- Chinese says the DIED TODAY reminder is placed whether or not the Godfather is drunk or poisoned at the time of the Outsider's death. English does not address a Godfather who is drunk or poisoned during the day.
- Second reading (D25): English inferred in `en-inferred-godfather`, under godfather.2.

**godfather.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "**[[戏子]]：互为克星的角色在同一时间里只能有其中一个角色在场。"
- Chinese lists an extra jinx with a character (戏子) that does not appear on the English page. English lists only the Heretic jinx.
- Second reading (D25): English inferred in `en-inferred-godfather`, under godfather.3.

### devilsadvocate (Devil's Advocate / 魔鬼代言人)

**devilsadvocate.1** · only in chinese · could change play: yes

- English: absent
- Chinese: "移除时机：在魔鬼代言人选择了下一个目标后，或魔鬼代言人死亡或离场时。"
- Chinese says the SURVIVES EXECUTION reminder is removed when the Devil's Advocate dies or leaves play (and otherwise stays until the next target is chosen). English does not say what happens to the protection if the Devil's Advocate dies or leaves play before the execution.
- Second reading (D25): English inferred in `en-inferred-devilsadvocate`, under devilsadvocate.1.

**devilsadvocate.2** · how to run · could change play: possibly

- English: "Each night, wake the Devil's Advocate. They point at any player. Put the Devil's Advocate to sleep."
- Chinese: "如果魔鬼代言人选择了他上一夜曾选择的玩家或已死亡的玩家，提醒他更换目标。"
- Chinese instructs the Storyteller to make the Devil's Advocate choose again if they pick last night's player or a dead player. The English How to Run section has no such step (the restriction itself appears in the English summary).
- Ruling: 2026-12-12, the session under D52. Align: the Devil's Advocate chooses a living player other than last night's, as both ability lines say; prompting a new choice when they pick last night's player or a dead player only enforces that, as ruled for chambermaid.1. / 对齐合并：魔鬼代言人选择一名存活且与上个夜晚不同的玩家，两边的能力都如此；选择了上一夜选过的玩家或已死亡的玩家时提醒更换目标只是执行这一限制，与 chambermaid.1 的裁定一致。

**devilsadvocate.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "如果魔鬼代言人醉酒中毒，该标记不会有任何效果，但你仍然需要放置该标记，用于提示在下一夜让魔鬼代言人不能选择今夜选择的这名玩家。"
- Chinese says a choice made while drunk or poisoned gives no protection but still counts as "last night's choice" for the different-player restriction. English does not address a drunk or poisoned Devil's Advocate.
- Second reading (D25): English inferred in `en-inferred-devilsadvocate`, under devilsadvocate.3.

**devilsadvocate.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "（注：此时说书人宣布的是修补匠被处决，然后死亡，但并没有说明死亡原因，因此可能会被其他玩家误以为修补匠是死于处决）"
- Chinese adds how the Storyteller announces the protected Tinker's death in the example (executed, then died, cause not stated). English gives the example without this instruction.
- Second reading (D25): English inferred in `en-inferred-devilsadvocate`, under devilsadvocate.4.

**devilsadvocate.5** · example · could change play: unsure

- English: "The Devil's Advocate protects the {{Good|Grandmother}}."
- Chinese: "[[魔鬼代言人]]保护了[[教父]]。"
- The protected character in the example is the Grandmother in English and the Godfather (教父) in Chinese. The stated outcome (executed but remains alive) is the same.
- Ruling: 2026-12-12, the session under D52. Follow English, as the owner ruled poisoner.5: the player the Devil's Advocate protects in the example is the Grandmother; that player is executed but remains alive, the same outcome as in the Chinese. / 依照英文，与所有者对 poisoner.5 的裁定一致：例子中魔鬼代言人保护的玩家是祖母；该玩家被处决但依然存活，与中文的结果相同。

### assassin (Assassin / 刺客)

**assassin.1** · only in chinese · could change play: yes

- English: absent
- Chinese: "* 如果刺客攻击了尚未触发能力的僵怖（不论因为什么理由），僵怖会死去，但在死后触发能力且仍存活。"
- Chinese has a rule for the Assassin attacking a Zombuul that has not yet used its ability: the Zombuul dies, then its ability triggers and it remains alive. English has no statement on Assassin versus Zombuul.
- Second reading (D25): English inferred in `en-inferred-assassin`, under assassin.1.

**assassin.2** · ability · could change play: possibly

- English: "Once per game, at night*, choose a player: they die, even if for some reason they could not."
- Chinese: "每局游戏限一次，在夜晚时*，你可以选择一名玩家：他死亡，即使因为任何原因让他不会死亡。"
- The Chinese ability text says "you may choose" (你可以选择); the English ability text has no "may". Both How to Run sections let the Assassin decline by shaking their head.
- Ruling: 2026-12-12, the session under D52. Follow Chinese, consistent with the earlier rulings on optional choices: once per game, at night*, the Assassin may choose a player, who dies even if for some reason they could not; choosing is optional. / 依照中文，与此前关于可选选择的裁定一致：每局游戏限一次，在夜晚时*，刺客可以选择一名玩家，该玩家死亡，即使因为任何原因他本不会死亡；选择不是必须的。

**assassin.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "放置条件：只要刺客选择了玩家，不论刺客是否醉酒中毒，都会将此标记放置在刺客角色标记旁。"
- Chinese states explicitly that the NO ABILITY reminder is placed whenever the Assassin chooses a player, even if the Assassin was drunk or poisoned. English does not state explicitly whether a drunk or poisoned Assassin's choice uses up the ability.
- Second reading (D25): English inferred in `en-inferred-assassin`, under assassin.3.

**assassin.4** · example · could change play: unsure

- English: "The {{Evil|Mastermind}} dies by execution."
- Chinese: "[[主谋]]被处决。"
- English says the Mastermind dies by execution; Chinese only says the Mastermind is executed, without saying it died. The rest of the example (Assassin drunk due to the Minstrel) is the same.
- Ruling: 2026-12-12, the session under D52. Align: in the example the Mastermind is executed; that the Mastermind dies is what an execution normally leads to under the general rules, as ruled for virgin.1. / 对齐合并：例子中主谋被处决；主谋死亡是通则下处决通常带来的结果，与 virgin.1 的裁定一致。

### mastermind (Mastermind / 主谋)

**mastermind.1** · clarification · could change play: possibly

- English: "If the Demon dies by execution, the game continues."
- Chinese: "如果最后一名存活的恶魔死于处决，游戏继续。"
- Chinese says "the last living Demon"; English says "the Demon".
- 中文说明: 中文说“最后一名存活的恶魔”；英文说“恶魔”。
- Ruling: 2026-12-12, the owner, on the dashboard. Follow Chinese: the game continues if the last living Demon dies by execution. / 依照中文：如果最后一名存活的恶魔死于处决，游戏继续。

**mastermind.2** · ability · could change play: unsure

- English: "If the Demon dies by execution (ending the game), play for 1 more day."
- Chinese: "如果恶魔因为死于处决而因此导致游戏结束时，再额外进行一个夜晚和一个白天。"
- English ability says "1 more day"; Chinese ability says "one more night and one more day". (The English summary elsewhere speaks of "this extra night and day".)
- 中文说明: 英文的能力说“再进行1个白天”；中文的能力说“再额外进行一个夜晚和一个白天”。（英文在别处的概述中说的是“这个额外的夜晚和白天”。）
- Ruling: 2026-12-12, the owner, on the dashboard. Follow Chinese: if the Demon's death by execution would end the game, play for one more night and one more day. / 依照中文：如果恶魔因死于处决而导致游戏结束，再额外进行一个夜晚和一个白天。

**mastermind.3** · clarification · could change play: unsure

- English: "A Mastermind that has their ability keeps it if the Vigormortis dies."
- Chinese: "**[[亡骨魔]]：如果亡骨魔死亡，被亡骨魔杀死的主谋依然保留能力。"
- The Vigormortis jinx applies in English to "a Mastermind that has their ability", and in Chinese to a Mastermind "killed by the Vigormortis".
- 中文说明: 在亡骨魔的相克规则中，英文适用于“拥有能力的主谋”，中文适用于“被亡骨魔杀死的”主谋。
- Ruling: 2026-12-12, the owner, on the dashboard. Follow Chinese: in the Vigormortis jinx, a Mastermind killed by the Vigormortis keeps the ability if the Vigormortis dies. / 依照中文：在亡骨魔的相克规则中，如果亡骨魔死亡，被亡骨魔杀死的主谋依然保留能力。

**mastermind.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "**[[梼杌]]：主谋在梼杌的能力判断中被当作“不具有能力”。"
- Chinese lists two extra jinxes with characters (梼杌 and 姑获鸟) that do not appear on the English page. English lists four jinxes (Al-Hadikhia, Alchemist, Lleech, Vigormortis).
- Second reading (D25): English inferred in `en-inferred-mastermind`, under mastermind.4.

### pukka (Pukka / 普卡)

**pukka.1** · only in chinese · could change play: possibly

- English: absent
- Chinese: "移除时机：当普卡的能力满足让被中毒标记的角色死亡时，在结算完该角色的“死亡触发能力”后移除，或普卡死亡或离场时移除。"
- Chinese says the Pukka's POISONED reminder is removed when the Pukka dies or leaves play. English does not say what happens to the poisoned player when the Pukka dies or leaves play.
- Second reading (D25): English inferred in `en-inferred-pukka`, under pukka.1.
- Owner note: 2026-12-17, asked in session: the victim becomes healthy at once after dying; the removal after a death-triggered ability applies only to characters from other editions, as the English How to Run says (D-rule-pukka-victim-healthy-at-once).

**pukka.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "若该玩家已死亡或无法被普卡杀死，直接移除“中毒”标记。"
- Chinese gives a general rule: if the previously poisoned player is already dead or cannot be killed by the Pukka, the poison is simply removed. English states this only for the Innkeeper case and is silent on an already dead poisoned player.
- Second reading (D25): English inferred in `en-inferred-pukka`, under pukka.2.

**pukka.3** · clarification · could change play: possibly

- English: "But when the Pukka sobers up, the poison resumes and kills the player at night."
- Chinese: "在普卡醉酒期间，虽然造谣者不再中毒，但不会因此移除造谣者的中毒标记，并在普卡恢复清醒的时候立刻让原本选择的造谣者重新中毒。"
- Chinese adds, in a note to the second example, that the earlier victim is not poisoned while the Pukka is drunk, is poisoned again the moment the Pukka sobers up, and that the player chosen while drunk is skipped because the kill only looks at the last successfully poisoned player. English only says the poison "resumes".
- 中文说明: 中文在第二个例子的注释中补充：普卡醉酒期间，之前的目标不再中毒；普卡恢复清醒的那一刻，该玩家立刻重新中毒；普卡醉酒时选择的玩家会被跳过，因为致死只看最后一个成功中毒的玩家。英文只说中毒“恢复”。
- Ruling: 2026-12-12, the session under D52. Align: while the Pukka is drunk, its earlier victim is not poisoned but stays marked, and is poisoned again the moment the Pukka sobers up; the kill looks only at the last player the Pukka successfully poisoned. / 对齐合并：普卡醉酒期间，之前的目标不中毒但保留标记，普卡恢复清醒时立即重新中毒；致死只看普卡最后一个成功中毒的玩家。

**pukka.4** · how to run · could change play: unsure

- English: "Each night except the first, the other player marked '''POISONED dies'''"
- Chinese: "除了首个夜晚以外的每个夜晚，其他标有普卡的“中毒”提示标记的玩家死亡——将“死亡”提示标记放置到这些玩家的角色标记旁"
- English speaks of "the other player" (singular); Chinese says "these players" (这些玩家, plural) and specifies the Pukka's own POISONED reminder.
- 中文说明: 英文说“另一名玩家”（单数）；中文说“这些玩家”（复数），并指明是普卡自己的“中毒”提示标记。
- Ruling: 2026-12-12, the owner, on the dashboard. Follow Chinese: each night except the first, the players marked with the Pukka's own POISONED reminder die. / 依照中文：除首个夜晚外的每个夜晚，标有普卡自己的“中毒”提示标记的玩家死亡。

**pukka.5** · ability · could change play: unsure

- English: "The previously poisoned player dies then becomes healthy."
- Chinese: "'''上个因你的能力中毒的玩家会死亡并恢复健康。'''"
- Chinese specifies the previous player poisoned "by your ability"; English says "the previously poisoned player" without that qualifier.
- 中文说明: 中文指明是上一个“因你的能力”中毒的玩家；英文说“之前中毒的玩家”，没有这个限定。
- Ruling: 2026-12-12, the session under D52. Align: the player who dies is the previous player poisoned by the Pukka's ability; poisoning from other sources does not count. / 对齐合并：死亡的是上一个因普卡能力中毒的玩家；其他来源的中毒不算。

**pukka.6** · only in chinese · could change play: possibly

- English: absent
- Chinese: "**[[戏子]]：在戏子存在于剧本中时，普卡可以在游戏中任意时候向说书人示意自己“想要死亡”。说书人会在当晚杀死这名玩家。"
- Chinese lists extra jinxes with characters (戏子 and 戏子（改）) that do not appear on the English page. English lists only the Summoner jinx.
- Second reading (D25): English inferred in `en-inferred-pukka`, under pukka.6.

### shabaloth (Shabaloth / 沙巴洛斯)

**shabaloth.1** · how to run · could change play: yes

- English: "If they wake on the first night only, they wake now to use their ability."
- Chinese: "所以在大部分情况下，你可以让反刍的角色在沙巴洛斯的行动结束后立即行动。"
- English wakes a regurgitated first-night-only character "now", at the regurgitation step, which is just before the Shabaloth wakes. The Chinese rules-detail section says that in most cases the regurgitated character can act immediately after the Shabaloth's action ends, and that mixed scripts need separate consideration. (The Chinese How to Run section itself has the same "now" wording as English.)
- 中文说明: 英文说，只在首个夜晚行动的角色被反刍后“现在”醒来，即在反刍步骤、沙巴洛斯醒来之前；中文的规则细节说，大部分情况下可以让反刍的角色在沙巴洛斯的行动结束后立即行动，混合剧本需另行考虑（中文运作方式本身与英文一样写“现在”）。
- Ruling: 2026-12-13, the owner, on the dashboard. Align: a regurgitated player regains a first-night ability and may use it again (for example, a Grandmother learns a grandchild again), and the night order is honoured: both How to Run texts wake such a player at the regurgitation step, just before the Shabaloth, and the Chinese rules-detail passage is read as saying only that the ability is regained, not as setting another time. Owner's note: "Honour the night order. it just says the \"re-born\" characters can re-own the first-night ability (because the rule says \"on your first night\"), for example grandma can know another grandchild." / 对齐合并：被反刍的玩家重新获得首个夜晚的能力，并可再次使用（例如祖母再次得知一名孙子），且遵守夜晚顺序：两种语言的运作方式都在反刍步骤、即沙巴洛斯醒来之前唤醒该玩家；中文规则细节的那段话只理解为能力被重新获得，而不是另定时机。所有者的说明（原文为英文）：“遵守夜晚顺序。它只是说“重生”的角色可以重新拥有首个夜晚的能力（因为规则写的是“在你的首个夜晚”），例如祖母可以再得知另一名孙子。”

**shabaloth.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "如果沙巴洛斯当前醉酒中毒，无人复活，跳过此标记的放置步骤。"
- Chinese states that nobody is regurgitated while the Shabaloth is drunk or poisoned. English does not address regurgitation by a drunk or poisoned Shabaloth.
- Second reading (D25): English inferred in `en-inferred-shabaloth`, under shabaloth.2.

**shabaloth.3** · clarification · could change play: possibly

- English: "This can be an alive player that was killed, or a dead player that was attacked."
- Chinese: "（因为沙巴洛斯的能力是回溯型能力，需要判断上一个夜晚选择的玩家，而不判断该玩家是否由于受到了沙巴洛斯的攻击而导致死亡）"
- Chinese says a chosen player is marked even when the kill failed (reminder placed upside down), and that eligibility for regurgitation depends only on having been chosen last night and being dead now, not on whether the Shabaloth's attack caused the death. English names only two cases and its How to Run marks DEAD only on players who die from the attack.
- 中文说明: 中文说，即使击杀失败，被选择的玩家也要标记（标记倒放），能否被反刍只看上一个夜晚是否被选择以及现在是否死亡，不看死亡是否由沙巴洛斯的攻击造成；英文只列出两种情况，且其运作方式只给因攻击而死亡的玩家放“死亡”标记。
- Ruling: 2026-12-13, the owner, on the dashboard. Follow Chinese: a player the Shabaloth chose last night who is dead now may be regurgitated, whether or not the Shabaloth's attack caused the death; a chosen player whose kill failed is still marked as chosen. / 依照中文：沙巴洛斯上个夜晚选择过且当前死亡的玩家可以被反刍，无论其死亡是否由沙巴洛斯的攻击造成；击杀失败的被选玩家仍被标记为被选择过。

**shabaloth.4** · clarification · could change play: unsure

- English: "If they had a "first night only" or "start knowing" ability, they may use it again."
- Chinese: "如果有“在你的首个夜晚”的能力，玩家可以再次使用该能力。"
- English names two kinds of ability ("first night only" and "start knowing"); Chinese names one ("在你的首个夜晚", which the Chinese glossary gives as the rendering of "start knowing").
- 中文说明: 英文列出两类能力（“仅首个夜晚”和“开局得知”）；中文只列一类（“在你的首个夜晚”，中文术语表把它作为“开局得知”的译法）。
- Ruling: 2026-12-13, the owner, on the dashboard. Follow Chinese: a regurgitated player may use again an ability that works "on your first night" (在你的首个夜晚); the Chinese glossary (zh-wiki/glossary.wiki:27) also says that an ability working only on the first night works again on the night of the resurrection. / 依照中文：被反刍的玩家可以再次使用“在你的首个夜晚”的能力；中文术语表（zh-wiki/glossary.wiki:27）也说，仅在首个夜晚生效的能力会在复活的当晚再次生效。

### po (Po / 珀)

No difference found.

### zombuul (Zombuul / 僵怖)

**zombuul.1** · only in chinese · could change play: possibly

- English: absent
- Chinese: "特殊说明：由于僵怖的能力为回溯型能力，因此如果僵怖在游戏中途产生，仍然要根据当前情况补放标记，而不是因为没有放置标记便在夜晚唤醒僵怖。"
- Chinese says a Zombuul created mid-game does not wake tonight if a player died earlier that day. English says nothing about a Zombuul created mid-game.
- Second reading (D25): English inferred in `en-inferred-zombuul`, under zombuul.1.

**zombuul.2** · only in chinese · could change play: unsure

- English: absent
- Chinese: "放置条件：在死亡的玩家角色标记旁放置，而不论此时僵怖是否醉酒中毒。"
- Chinese says the DIED TODAY reminder is placed whether or not the Zombuul is drunk or poisoned at the time of the death. English does not address a Zombuul that is drunk or poisoned during the day.
- Second reading (D25): English inferred in `en-inferred-zombuul`, under zombuul.2.

**zombuul.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "**[[戏子]]：在戏子存在于剧本中时，僵怖可以在游戏中任意时候向说书人示意自己“想要死亡”。无论僵怖是否触发过“假死”，当晚僵怖会变为死亡状态。"
- Chinese lists extra jinxes with characters (戏子 and 戏子（改）) that do not appear on the English page. English lists only the Summoner jinx.
- Second reading (D25): English inferred in `en-inferred-zombuul`, under zombuul.3.

## Sects & Violets

### clockmaker (Clockmaker / 钟表匠)

**clockmaker.1** · ability · could change play: possibly

- English: "You start knowing how many steps from the Demon to its nearest Minion."
- Chinese: "在你的首个夜晚，你会得知恶魔与爪牙之间最近的距离。（邻座的玩家距离为1）"
- English says "You start knowing" and measures from "the Demon to its nearest Minion"; Chinese says "on your first night" and "the nearest distance between Demon and Minion", and adds in the ability itself that neighbouring players are at distance 1. The timing words and the reference point (one Demon's nearest Minion versus the smallest Demon-Minion distance) are not the same wording.
- Ruling: 2026-12-12, the owner, in chat. Follow Chinese: on their first night the Clockmaker learns the smallest distance between any Demon and any Minion, neighbours being at distance 1. / 依照中文：在首个夜晚，钟表匠得知恶魔与爪牙之间最近的距离，邻座的玩家距离为1。

**clockmaker.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "当[[钟表匠]]即将被唤醒之前，说书人会根据当前场上的情况给出实时的信息。"
- Chinese states the number is computed from the state of the game at the moment just before the Clockmaker is woken, and may differ from the starting setup if characters have changed. English has no such statement.
- Second reading (D25): English inferred in `en-inferred-clockmaker`, under clockmaker.2.

**clockmaker.3** · only in chinese · could change play: yes

- English: absent
- Chinese: "某些角色可能会在不同的玩家组合中被当作为不同的结果"
- Chinese describes a procedure: evaluate every Demon-Minion pair of two different players separately, let characters that can misregister register differently in different pairs, then give the minimum. English gives no procedure for several Demons or for misregistration.
- Second reading (D25): English inferred in `en-inferred-clockmaker`, under clockmaker.3.

**clockmaker.4** · only in chinese · could change play: yes

- English: absent
- Chinese: "如果场上缺乏某种类型的角色，如无恶魔或无爪牙的时候，钟表匠会得知“0”。"
- Chinese says the Clockmaker learns 0 when there is no Demon or no Minion, and otherwise the smallest possible number is 1. English does not say what is learned in that case.
- Second reading (D25): English inferred in `en-inferred-clockmaker`, under clockmaker.4.

**clockmaker.5** · only in chinese · could change play: yes

- English: absent
- Chinese: "在抽取两名玩家的组合时，即使是已死亡的玩家也依然会被[[钟表匠]]进行探查。"
- Chinese states that dead players are still counted as Demon or Minion when the pairs are formed. English does not mention dead players.
- Second reading (D25): English inferred in `en-inferred-clockmaker`, under clockmaker.5.

### snakecharmer (Snake Charmer / 舞蛇人)

**snakecharmer.1** · how to run · could change play: possibly

- English: "Each night, wake the Snake Charmer. They point at any player."
- Chinese: "每个夜晚，唤醒舞蛇人。让他指向任意一名存活玩家。"
- The English run instruction (and the English summary bullet "they choose a player") says any player; the Chinese run instruction and summary bullet say any alive player. Both ability lines say an alive player.
- 中文说明: 英文的运作方式（以及英文角色简介中的“选择一名玩家”）说任意玩家；中文的运作方式和角色简介说任意一名存活玩家。两种语言的能力描述都写的是存活玩家。
- Ruling: 2026-12-13, the owner, on the dashboard. Follow Chinese: each night, the Snake Charmer points at any alive player, as both ability lines also say. / 依照中文：每个夜晚，舞蛇人指向任意一名存活玩家，与两种语言的能力描述一致。

**snakecharmer.2** · only in chinese · could change play: unsure

- English: absent
- Chinese: "即使是通过其他角色能力获取的舞蛇人的能力，依然要放置舞蛇人的中毒标记"
- Chinese instructs that the poisoned reminder is placed also when the Snake Charmer ability was gained through another character's ability, and that the poisoning then comes from that character. English has no such instruction.
- Second reading (D25): English inferred in `en-inferred-snakecharmer`, under snakecharmer.2.

**snakecharmer.3** · only in chinese · could change play: unsure

- English: absent
- Chinese: "移除时机：放置有此标记的角色死亡或离场时。"
- Chinese gives a removal time for the poisoned reminder (when the marked character dies or leaves play). English gives no removal time and only says the old Demon is "poisoned permanently" (Chinese summary also says permanently).
- 中文说明: 中文给出了“中毒”提示标记的移除时机（被标记的角色死亡或离场时）；英文没有给出移除时机，只说原来的恶魔“永久中毒”（中文角色简介也说永久）。英文说永久中毒且不移除，而中文在被标记的角色死亡或离场时移除该标记，而离场也可能发生在存活玩家身上（例如角色发生变化），因此按字面二者互不相容。
- Second reading (D25): **a conflict for the owner** (D17); no English inferred. The English text does speak: "the Demon becomes good and poisoned permanently". English says the old Demon is poisoned permanently with no removal, while the Chinese removes the poison reminder when the marked character dies or leaves play, which can happen to a living player (for example by a character change), so the two are not compatible as written.
- Ruling: 2026-12-13, the owner, on the dashboard. Adopt: the POISONED reminder the Snake Charmer gives the old Demon is removed when the character it marks dies or leaves play, so that poisoning lasts until then. / 采纳：舞蛇人给原恶魔的“中毒”提示标记在被标记的角色死亡或离场时移除，该中毒效果持续到那时为止。

**snakecharmer.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "如果梼杌的角色发生了交换，因为梼杌失去能力的爪牙依然失去能力。"
- Chinese lists a jinx with the character 梼杌 (a Chinese-edition character): Minions that lost their ability because of it stay without ability after the swap. The English page lists no jinx for the Snake Charmer.
- Second reading (D25): English inferred in `en-inferred-snakecharmer`, under snakecharmer.4.

### mathematician (Mathematician / 数学家)

**mathematician.1** · ability · could change play: unsure

- English: "Each night, you learn how many players' abilities worked abnormally (since dawn) due to another character's ability."
- Chinese: "每个夜晚，你会得知有多少名玩家的能力因为其他角色的能力而未正常生效。（从上个黎明到你被唤醒时）"
- English gives the window as "since dawn"; Chinese gives it as "from the last dawn until you are woken", stating the end of the window explicitly.
- Ruling: 2026-12-12, the session under D52. Align: the window runs from the last dawn until the Mathematician wakes; a night ability's information can only reach the moment of waking. / 对齐合并：时间范围是从上个黎明到数学家被唤醒时；夜晚能力的信息只能截至被唤醒的那一刻。

**mathematician.2** · clarification · could change play: yes

- English: "The Mathematician does not learn which players this happened to, only how many times it happened."
- Chinese: "数学家不会得知异常发生在哪名玩家身上，只会得知异常在多少名玩家身上发生了。"
- English says the Mathematician learns how many times it happened; Chinese says how many players it happened to.
- Ruling: 2026-12-12, the owner, in chat. Follow Chinese: the Mathematician learns how many players' abilities worked abnormally, so a player whose ability malfunctions twice counts once. / 依照中文：数学家得知有多少名玩家的能力未正常生效，因此能力两次异常的玩家只计一次。

**mathematician.3** · only in chinese · could change play: yes

- English: absent
- Chinese: "均只会在一名玩家的角色标记旁最多放置1枚“未正常生效”标记"
- Chinese states one player gets at most one reminder per day however many times their ability malfunctioned, including when they changed character and malfunctioned under each character. English only says to mark the character each time an ability works abnormally and to count the characters with reminders.
- Second reading (D25): English inferred in `en-inferred-mathematician`, under mathematician.3.

**mathematician.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "则不论数学家是否在场，都应该及时记录各种未正常生效的情况"
- Chinese instructs the Storyteller to record malfunctions even when no Mathematician is in play, if the script has one that could be created or whose ability could be gained, and to report them when one appears. English has no such instruction.
- Second reading (D25): English inferred in `en-inferred-mathematician`, under mathematician.4.

**mathematician.5** · how to run · could change play: unsure

- English: "Put the Mathematician to sleep. Remove all '''ABNORMAL''' reminders."
- Chinese: "移除时机：在数学家获取信息后，说书人可以任由自己方便来进行移除。或在黎明时移除。"
- English removes all reminders right after the Mathematician is put to sleep. The Chinese reminder section allows removal at the Storyteller's convenience after the information is given, or at dawn (the Chinese run paragraph itself matches English).
- Ruling: 2026-12-12, the session under D52. Align: what is counted is set by the window in both ability lines, from the last dawn; when the ABNORMAL reminders are physically removed is Grimoire bookkeeping and adds or removes nothing from the count. / 对齐合并：计数的范围由两边能力所述的时间范围决定，即从上个黎明开始；“异常”提示标记何时实际移除只是魔典记录，不会增减计数。

**mathematician.6** · only in chinese · could change play: possibly

- English: absent
- Chinese: "[[引路人]]：引路人会得知数学家是否被影响，即使他是在数学家之前醒来。"
- Chinese lists two extra jinxes with Chinese-edition characters (悟道者 and 引路人) that the English page does not list. The four jinxes on the English page (Chambermaid, Drunk, Lunatic, Marionette) are all present in Chinese.
- Second reading (D25): English inferred in `en-inferred-mathematician`, under mathematician.6.

### dreamer (Dreamer / 筑梦师)

**dreamer.1** · how to run · could change play: unsure

- English: "Each night, wake the Dreamer. They point at any player."
- Chinese: "让他指向除自己和旅行者外的任意一名玩家。"
- The English run instruction says any player; the Chinese run instruction says any player except themself and Travellers. Both ability lines and both summaries exclude the Dreamer and Travellers.
- Ruling: 2026-12-12, the session under D52. Align: the Dreamer chooses a player other than themself and not a Traveller, as both ability lines say; the English run line is shorthand. / 对齐合并：筑梦师选择除自己和旅行者以外的一名玩家，两边的能力都如此；英文的运行说明只是简写。

### flowergirl (Flowergirl / 卖花女孩)

**flowergirl.1** · only in chinese · could change play: possibly

- English: absent
- Chinese: "则不论卖花女孩是否在场，都应该及时记录恶魔是否投票的情况"
- Chinese instructs the Storyteller to track whether a Demon voted even when no Flowergirl is in play (reminder kept in the centre of the Grimoire), if the script has one that could be created or whose ability could be gained. English only describes marking an in-play Flowergirl.
- Second reading (D25): English inferred in `en-inferred-flowergirl`, under flowergirl.1.

**flowergirl.2** · how to run · could change play: unsure

- English: "Each day, if the Demon votes for any execution, replace the '''DEMON NOT VOTED''' reminder with the '''DEMON VOTED''' reminder."
- Chinese: "放置时机：有任何恶魔玩家在处决投票中举手并被计票时。"
- English triggers on the Demon voting for any execution; the Chinese reminder section triggers when a Demon raises their hand in an execution vote and the vote is counted. The "and is counted" condition is not in English.
- Ruling: 2026-12-12, the session under D52. Align: a vote is a raised hand counted by the Storyteller, as both glossaries define it, so "the Demon votes" and "a Demon's raised hand is counted" are the same trigger. / 对齐合并：两边的术语表都把投票定义为被说书人计入的举手，因此“恶魔投票”与“恶魔举手并被计票”是同一触发条件。

### towncrier (Town Crier / 城镇公告员)

**towncrier.1** · only in chinese · could change play: possibly

- English: absent
- Chinese: "则不论城镇公告员是否在场，都应该及时记录爪牙是否提名的情况"
- Chinese instructs the Storyteller to track Minion nominations even when no Town Crier is in play (reminder kept in the centre of the Grimoire), if the script has one that could be created or whose ability could be gained. English only describes marking an in-play Town Crier.
- Second reading (D25): English inferred in `en-inferred-towncrier`, under towncrier.1.

**towncrier.2** · how to run · could change play: unsure

- English: "Each day, if any Minion makes a nomination, replace the '''MINIONS NOT NOMINATED''' reminder with the '''MINION NOMINATED''' reminder."
- Chinese: "放置时机：有任何爪牙玩家在提名流程中提名了一名玩家并被说书人成功受理时。"
- English triggers when any Minion makes a nomination; the Chinese reminder section triggers when a Minion nominates a player during the nomination process and the Storyteller accepts the nomination. The acceptance condition is not in English.
- 中文说明: 英文在任一爪牙发起提名时触发；中文的提示标记部分在爪牙于提名环节提名一名玩家并被说书人成功受理时触发。英文没有“被受理”这一条件。
- Ruling: 2026-12-12, the owner, on the dashboard. Follow English: each day, if any Minion makes a nomination, the MINIONS NOT NOMINATED reminder is replaced with MINION NOMINATED; there is no separate condition that the Storyteller accepts the nomination. / 依照英文：每个白天，如果有任何爪牙发起提名，就把“没有爪牙提名”提示标记替换为“有爪牙提名”；没有另外的“被说书人受理”条件。

**towncrier.3** · how to run · could change play: unsure

- English: "Then, put the Town Crier to sleep. Remove the '''MINION NOMINATED''' reminder, if any."
- Chinese: "移除条件：在黎明时。"
- English removes the "Minion nominated" reminder right after the Town Crier is put to sleep. The Chinese reminder section removes it at dawn (the Chinese run paragraph itself matches English).
- 中文说明: 英文在公告员入睡后立即移除“有爪牙提名”提示标记；中文的提示标记部分在黎明时移除（中文的运行说明本身与英文一致）。
- Ruling: 2026-12-12, the owner, on the dashboard. Follow Chinese: the MINION NOMINATED reminder is removed at dawn. / 依照中文：“有爪牙提名”提示标记在黎明时移除。

### oracle (Oracle / 神谕者)

No difference found.

### savant (Savant / 博学者)

**savant.1** · only in chinese · could change play: possibly

- English: absent
- Chinese: "从规则上来讲，给出这样的信息是不允许的，因为这种含糊不清的内容并不能算是‘正确’或是‘错误’的信息。"
- Chinese adds a rules-detail section on "riddle"-style Savant information, quoting a designer reply: by the rules such vague statements are not allowed because they are neither true nor false, but it is fine if the Storyteller chooses to give them; it also advises the Storyteller how to do so. English has nothing on riddle-style information.
- Second reading (D25): **a conflict for the owner** (D17); no English inferred. The English text does speak: "One must be true, and one must be false, and the Savant won't know which is which.". The English page requires one true and one false piece of information, while the Chinese passage allows the Storyteller to give riddle-style information that it itself says is neither true nor false.
- Ruling: 2026-12-12, the owner, in chat. Reject: the Savant gets one true and one false statement; riddle-style statements that are neither true nor false are not part of the rules the engine runs. / 拒绝：博学者得到一条正确和一条错误的信息；既不正确也不错误的谜语式信息不属于引擎执行的规则。

### seamstress (Seamstress / 女裁缝)

**seamstress.1** · ability · could change play: unsure

- English: "Once per game, at night, choose 2 players (not yourself): you learn if they are the same alignment."
- Chinese: "每局游戏限一次，在夜晚时，你可以选择除你以外的两名玩家：你会得知他们是否为同一阵营。"
- The Chinese ability line says "you may choose" (你可以选择); the English ability line says "choose" with no "may". Both run sections let the Seamstress decline on a given night.
- 中文说明: 中文的能力说“你可以选择”；英文的能力说“选择”，没有“可以”。两边的运行说明都允许女裁缝在某个夜晚放弃选择。
- Ruling: 2026-12-12, the owner, on the dashboard. Follow Chinese: the Seamstress may choose 2 players (not themself); choosing is optional. Owner's note: "it's really the same." / 依照中文：女裁缝可以选择除自己以外的两名玩家；选择不是必须的。

**seamstress.2** · only in chinese · could change play: yes

- English: absent
- Chinese: "只要女裁缝选择了除自己外的两名玩家，不论女裁缝是否醉酒中毒，都会将此标记放置在女裁缝角色标记旁。"
- Chinese states the "no ability" reminder is placed once two players are chosen whether or not the Seamstress is drunk or poisoned. English says the Seamstress loses the ability after pointing at two players but does not mention the drunk or poisoned case.
- Second reading (D25): English inferred in `en-inferred-seamstress`, under seamstress.2.

### philosopher (Philosopher / 哲学家)

**philosopher.1** · ability · could change play: unsure

- English: "Once per game, at night, choose a good character: gain that ability. If this character is in play, they are drunk."
- Chinese: "每局游戏限一次，在夜晚时，你可以选择一个善良角色：你获得该角色的能力。"
- The Chinese ability line says "you may choose" (你可以选择); the English ability line says "choose" with no "may". Both run sections let the Philosopher decline on a given night.
- 中文说明: 中文的能力说“你可以选择”；英文的能力说“选择”，没有“可以”。两边的运行说明都允许哲学家在某个夜晚放弃选择。
- Ruling: 2026-12-12, the owner, on the dashboard. Follow Chinese: the Philosopher may choose a good character; choosing is optional. / 依照中文：哲学家可以选择一个善良角色；选择不是必须的。

**philosopher.2** · only in chinese · could change play: yes

- English: absent
- Chinese: "如果此时哲学家中毒或醉酒，则不放置。"
- Chinese states the drunk reminder is not placed on the chosen character's player if the Philosopher is poisoned or drunk at the moment of choosing. English does not address a Philosopher who is drunk or poisoned when choosing (it only says the player becomes sober again if the Philosopher later becomes drunk or poisoned).
- Second reading (D25): English inferred in `en-inferred-philosopher`, under philosopher.2.

**philosopher.3** · only in chinese · could change play: yes

- English: absent
- Chinese: "如果哲学家所选择的角色的在场数量超过1人，那么哲学家的能力只会使得其中一名玩家醉酒。但通常来说，说书人应该倾向于优先让存活的玩家醉酒。"
- Chinese states that if more than one player is the chosen character, only one of them is made drunk, and the Storyteller should usually prefer a living player. English does not cover several copies of the chosen character.
- Second reading (D25): English inferred in `en-inferred-philosopher`, under philosopher.3.

**philosopher.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "或者这个善良角色所属的玩家角色发生变化，就需要移动醉酒标记到合适的位置。"
- Chinese states the drunkenness is checked continuously, so the drunk reminder moves when the player holding the chosen character changes character as well as when the chosen character is created later. English only states the case of a character that was not in play when chosen and is in play now.
- Second reading (D25): English inferred in `en-inferred-philosopher`, under philosopher.4.

**philosopher.5** · only in chinese · could change play: unsure

- English: absent
- Chinese: "移除时机：哲学家死亡或离场时。"
- The Chinese reminder section removes both the drunk reminder and the "is the Philosopher" reminder when the Philosopher dies or leaves play. English removes the drunk reminder on the Philosopher's death, gives no removal time for the "is the Philosopher" reminder, and (like the Chinese summary) says a gained ability that works while dead still works when the Philosopher is dead.
- Second reading (D25): English inferred in `en-inferred-philosopher`, under philosopher.5.

**philosopher.6** · only in chinese · could change play: unsure

- English: absent
- Chinese: "如果对应角色在场，互换哲学家和那个角色的标记，并在哲学家角色标记旁标记醉酒，在换来的角色标记旁标记“是哲学家”。"
- Chinese offers an alternative Grimoire bookkeeping method for the in-play case (swap the two character tokens and mark them), on top of the method both languages describe. English has only the one method.
- Second reading (D25): English inferred (a recommendation to the Storyteller) in `en-inferred-philosopher`, under philosopher.6.

### artist (Artist / 艺术家)

**artist.1** · ability · could change play: unsure

- English: "Once per game, during the day, privately ask the Storyteller any yes/no question."
- Chinese: "每局游戏限一次，在白天时，你可以私下询问说书人一个是非问题，你会得知该问题的答案。"
- The Chinese ability line says "you may ask" and adds "you learn the answer to the question"; the English ability line has neither phrase (the English summary does say the Artist "may ask" and that the Storyteller answers honestly).
- Ruling: 2026-12-12, the session under D52. Follow Chinese, consistent with the earlier rulings on optional choices: once per game, during the day, the Artist may privately ask the Storyteller one yes/no question and learns the answer; asking is optional. / 依照中文，与此前关于可选选择的裁定一致：每局游戏限一次，艺术家可以在白天私下询问说书人一个是非问题，并得知答案；提问不是必须的。

**artist.2** · only in chinese · could change play: yes

- English: absent
- Chinese: "不论艺术家是否醉酒中毒，都要放置该标记。"
- Chinese states the "no ability" reminder is placed after the question whether or not the Artist is drunk or poisoned. English says the Artist loses the ability but does not mention the drunk or poisoned case.
- Second reading (D25): English inferred in `en-inferred-artist`, under artist.2.

**artist.3** · clarification · could change play: yes

- English: "or if you cannot answer in one of these ways, prompt the Artist to ask again in a different way"
- Chinese: "请注意说书人有权回答“我不知道”，且这样会使得艺术家的能力被浪费掉。"
- Chinese adds that the Storyteller may answer "I don't know" to vague questions, to several questions nested into one, or when asking the Artist to re-ask would itself give a hint, and that this answer uses up the ability. English only tells the Storyteller to prompt the Artist to ask again when the question cannot be answered yes, no or I don't know (the Chinese run paragraph also has this instruction).
- Ruling: 2026-12-12, the session under D52. Follow Chinese, which gives its reason (asking again could itself hint at the answer): the Storyteller may answer "I don't know" to a vague question, to several questions nested into one, or when prompting a new question would give a hint, and that answer uses up the ability. Otherwise, a question that cannot be answered yes, no or I don't know is asked again. Ruled by the session at the owner's direction of 2026-12-12 to rule wording findings without asking. / 依照中文（中文给出了理由：让艺术家重新提问本身可能透露答案）：对于含糊的问题、把多个问题嵌套成一个的问题，或者让艺术家重新提问会给出提示时，说书人可以回答“我不知道”，这样会用掉该能力。其他无法用是、否或“我不知道”回答的问题，则让艺术家重新提问。本裁定由本次会话按所有者 2026-12-12 的指示（措辞类差异无需询问）作出。

### juggler (Juggler / 杂耍艺人)

**juggler.1** · ability · could change play: unsure

- English: "On your 1st day, publicly guess up to 5 players' characters. That night, you learn how many you got correct."
- Chinese: "在你的首个白天，你可以公开猜测任意玩家的角色最多五次。在当晚，你会得知猜测正确的角色数量。"
- The Chinese ability line says "you may guess" and "up to five times", and that the Juggler learns "the number of correctly guessed characters"; the English ability line has no "may" and says "how many you got correct". Both summaries say the Juggler may guess and learns how many guesses were right.
- Ruling: 2026-12-12, the session under D52. Follow Chinese, consistent with seamstress.1 and philosopher.1: on their first day the Juggler may publicly make up to 5 guesses of any players' characters; guessing is optional. That night they learn how many guesses were correct. / 依照中文，与 seamstress.1 和 philosopher.1 一致：杂耍艺人在自己的首个白天可以公开猜测任意玩家的角色最多五次；猜测不是必须的。当晚他会得知猜对了几个。

**juggler.2** · only in chinese · could change play: yes

- English: absent
- Chinese: "那名玩家必须要公开声明自己是杂耍艺人之后，才能够在夜晚获得信息（即使他公开声明之后不进行任何猜测，也一样能够获得信息）。"
- Chinese states when a Juggler who made no guesses is woken: a new player who forgot may be woken anyway and shown 0 (which counts as correct information), while an experienced player gets information that night only after publicly declaring themself the Juggler, even with zero guesses. English says to wake the Juggler "That night" and does not say what happens if the Juggler never declared.
- Second reading (D25): English inferred in `en-inferred-juggler`, under juggler.2.

**juggler.3** · only in chinese · could change play: unsure

- English: absent
- Chinese: "不建议杂耍艺人在进行猜测时，多次进行所选玩家与角色的猜测组合完全相同的猜测。"
- Chinese says repeating the exact same player-and-character guess several times is not recommended, while guessing one player as different characters or several players as the same character is allowed. English says only that the characters and players "may be different or the same".
- Second reading (D25): English inferred (a recommendation to the Storyteller) in `en-inferred-juggler`, under juggler.3.

**juggler.4** · clarification · could change play: unsure

- English: "If the Juggler guesses on their first day and dies by execution, tonight the living Cannibal learns how many guesses the Juggler got correct."
- Chinese: "如果杂耍艺人在自己的首个白天猜测后在当天死于处决，当晚食人族会替杂耍艺人得知对应的信息。"
- In the Cannibal jinx, English says "the living Cannibal"; Chinese says only "the Cannibal" with no "living", and says the Juggler dies by execution "that same day" and the Cannibal learns the information "in place of the Juggler".
- Ruling: 2026-12-12, the session under D52. Align: in the Cannibal jinx, if the Juggler guesses on their first day and dies by execution that day, that night the Cannibal learns how many guesses were correct, in place of the Juggler. A dead Cannibal has no ability under the general rules, so "living" changes nothing. / 对齐合并：在食人族的相克规则中，如果杂耍艺人在首个白天猜测后当天死于处决，当晚食人族代替杂耍艺人得知猜对了几个。按通则，死亡的食人族没有能力，所以“存活的”不改变任何结果。

### sage (Sage / 贤者)

**sage.1** · ability · could change play: unsure

- English: "If the Demon kills you, you learn that it is 1 of 2 players."
- Chinese: "如果恶魔杀死了你，在当晚你会被唤醒并得知两名玩家，其中一名是杀死你的那个恶魔。"
- The Chinese ability line adds that the Sage is woken "that night" and that one of the two players is "the Demon that killed you"; the English ability line has no timing word and says "it". The English run section does say "the Demon that killed the Sage".
- 中文说明: 中文的能力补充说，贤者会在“当晚”被唤醒，并且两名玩家之一是“杀死你的那个恶魔”；英文的能力没有时间词，只说“它”。英文的运行说明确实说的是“杀死贤者的那个恶魔”。
- Ruling: 2026-12-12, the session under D52. Align: if the Demon kills the Sage, that night the Sage wakes and learns two players, one of whom is the Demon that killed them, as the English How to Run also says. / 对齐合并：如果恶魔杀死了贤者，贤者在当晚被唤醒并得知两名玩家，其中一名是杀死他的那个恶魔，英文的运行说明也是如此。

**sage.2** · example · could change play: unsure

- English: "The Storyteller points at a dead player and one of the remaining three alive players. This information is incorrect."
- Chinese: "说书人为[[贤者]]指出了一名死亡玩家和剩下的一名存活善良玩家，没有给他正确信息。"
- In the drunk-Sage example, English has the Storyteller point at a dead player and "one of the remaining three alive players"; Chinese has a dead player and "a remaining alive good player". Both say the information is incorrect.
- 中文说明: 在贤者醉酒的例子中，英文是说书人指出一名死亡玩家和“剩下三名存活玩家中的一名”；中文是一名死亡玩家和“剩下的一名存活善良玩家”。两边都说这是错误信息。
- Ruling: 2026-12-12, the session under D52. Align: the two examples differ only in which wrong pair is shown; a drunk Sage may be given any false information under the general rules, and in both the information is incorrect. / 对齐合并：两个例子只是展示的错误组合不同；按通则，醉酒的贤者可以得到任何错误信息，两边的信息都是错误的。

**sage.3** · example · could change play: possibly

- English: "Because the Sage died due to the {{Evil|Pit-Hag}}, not the Demon, the Sage does not wake to learn anything tonight."
- Chinese: "说书人决定旧恶魔死亡，[[贤者]]也死亡，且当晚这些恶魔选择攻击的目标中没有[[贤者]]。"
- In the Pit-Hag example, Chinese adds the condition that none of the Demons chose the Sage as their attack target that night; English has no such condition and attributes the death to the Pit-Hag only.
- 中文说明: 在麻脸巫婆的例子中，中文补充了一个条件：当晚没有任何恶魔选择攻击贤者；英文没有这个条件，只把贤者的死亡归因于麻脸巫婆。
- Ruling: 2026-12-12, the session under D52. Align: the Sage wakes only if the Demon killed them; in the example the Sage dies because of the Pit-Hag and no Demon attacked the Sage, so the Sage learns nothing. / 对齐合并：贤者只有被恶魔杀死时才会被唤醒；在这个例子中，贤者因麻脸巫婆而死亡，没有恶魔攻击贤者，所以贤者不会得知任何信息。

### sweetheart (Sweetheart / 心上人)

**sweetheart.1** · clarification · could change play: possibly

- English: "This ability works while the Sweetheart is dead."
- Chinese: "这项能力当心上人死亡时才会被触发。"
- The English bullet says the ability keeps working while the Sweetheart is dead. The Chinese bullet says the ability is only triggered when the Sweetheart dies, and does not say it keeps working afterwards.
- 中文说明: 英文说心上人死亡后这项能力仍然有效。中文说这项能力在心上人死亡时才会被触发，没有说之后是否持续有效。
- Ruling: 2026-12-12, the session under D52. Align: the ability triggers when the Sweetheart dies, and its effect goes on although the Sweetheart is then dead, as the general rules allow for abilities that happen when their character dies. / 对齐合并：这项能力在心上人死亡时触发，其效果在心上人死亡后仍然持续，通则允许“在角色死亡时发生”的能力如此。

**sweetheart.2** · ability · could change play: unsure

- English: "When you die, 1 player is drunk from now on."
- Chinese: "当你死亡时，会有一名玩家开始醉酒。"
- The English ability line gives a duration ("from now on"). The Chinese ability line says a player "starts to be drunk" and gives no duration (the Chinese summary line below it does say "for the remaining game time").
- 中文说明: 英文的能力给出了持续时间（“从现在起”）。中文的能力只说一名玩家“开始醉酒”，没有给出持续时间（下面的中文概要确实说的是“在剩余的游戏时间里”）。
- Ruling: 2026-12-12, the session under D52. Align: when the Sweetheart dies, one player is drunk from then on, as the Chinese summary also says ("for the remaining game time"); when that ends is sweetheart.3. / 对齐合并：心上人死亡时，一名玩家从此醉酒，中文概要也是如此（“在剩余的游戏时间里”）；醉酒何时结束见 sweetheart.3。

**sweetheart.3** · how to run · could change play: possibly

- English: "The Sweetheart, when they die, makes someone drunk for the rest of the game."
- Chinese: "移除时机：心上人离场时。"
- The Chinese reminder-token section says the DRUNK marker is removed when the Sweetheart leaves play. The English page gives no removal condition and says the drunkenness lasts for the rest of the game.
- 中文说明: 中文的提示标记部分说，心上人离场时移除“醉酒”标记。英文页面没有给出移除条件，并说醉酒持续到游戏结束。
- Ruling: 2026-12-12, the owner, in chat. Follow Chinese: the DRUNK reminder is removed when the Sweetheart leaves play, so the player the Sweetheart made drunk is no longer drunk from then on; this agrees with the general rule that a changed character's persistent effects end. / 依照中文：心上人离场时移除“醉酒”提示标记，被心上人致醉的玩家从此不再醉酒；这与“角色变化后其持续效果结束”的通则一致。

**sweetheart.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "放置条件：心上人死亡，且此时心上人未醉酒中毒，由说书人选择任意一名玩家"
- The Chinese page states that the DRUNK marker is placed only if the Sweetheart is not drunk or poisoned at the moment of death. The English page does not state this condition.
- Second reading (D25): English inferred in `en-inferred-sweetheart`, under sweetheart.4.

### klutz (Klutz / 呆瓜)

**klutz.1** · how to run · could change play: possibly

- English: "they must declare that they are the Klutz and then point at any player"
- Chinese: "他必须宣布他是呆瓜，然后选择一名存活玩家"
- The English "How to Run" says the Klutz points at any player. The Chinese "运作方式" says the Klutz chooses an alive player. (Both ability lines say "alive player"; the difference is in the how-to-run text only.)
- 中文说明: 英文的“运作方式”说呆瓜指向任意一名玩家。中文的“运作方式”说呆瓜选择一名存活玩家。（两边的能力都说“存活玩家”；差异只在运行说明中。）
- Ruling: 2026-12-12, the session under D52. Align: the Klutz chooses an alive player, as both ability lines say; "point at any player" in the English How to Run is the gesture of that choice. / 对齐合并：呆瓜选择一名存活玩家，两边的能力都是这样说的；英文运行说明中的“指向任意一名玩家”是做出这个选择的动作。

### barber (Barber / 理发师)

**barber.1** · ability · could change play: unsure

- English: "If you died today or tonight, the Demon may choose 2 players (not another Demon) to swap characters."
- Chinese: "如果你死亡，在当晚恶魔可以选择两名玩家（不能选择其他恶魔）交换角色。"
- The English condition is "if you died today or tonight". The Chinese reads "if you die, on that night the Demon may choose...", without the words "today or tonight".
- Ruling: 2026-12-12, the session under D52. Align: if the Barber dies, by day or by night, the Demon may choose that night; "today or tonight" only spells out both cases. / 对齐合并：理发师无论在白天还是夜晚死亡，恶魔都可以在当晚进行选择；“今天或今晚”只是把两种情况写明。

**barber.2** · clarification · could change play: unsure

- English: "even if it was a "you start knowing" ability or a "once per game" ability that the original character already used"
- Chinese: "包括“在你的首个夜晚”的能力或已经被使用的“每局游戏限一次”的能力"
- The English names "you start knowing" abilities. The Chinese names "on your first night" abilities. These are two different ability wordings.
- Ruling: 2026-12-12, the session under D52. Align: "在你的首个夜晚" is the Chinese rendering of "you start knowing" (glossary), so both name the same class of ability. / 对齐合并：“在你的首个夜晚”是“you start knowing”的中文译法（术语表），两者指同一类能力。

**barber.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "放置条件：理发师死亡，且此时理发师未醉酒中毒，在理发师角色标记旁放置此提示标记。"
- The Chinese page states that the HAIRCUTS TONIGHT marker is placed only if the Barber is not drunk or poisoned at the moment of death. The English page says only "If the Barber dies, mark them".
- Second reading (D25): English inferred in `en-inferred-barber`, under barber.3.

**barber.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "如果梼杌的角色发生了交换，因为梼杌失去能力的爪牙依然失去能力。"
- The Chinese page has a jinx with the character 梼杌 (a character of the Chinese "华灯" series). The English Barber page has no jinx section at all.
- Second reading (D25): English inferred in `en-inferred-barber`, under barber.4.

### mutant (Mutant / 畸形秀演员)

**mutant.1** · clarification · could change play: unsure

- English: "If you do, no other executions may happen today by normal means, since there is only one execution per day."
- Chinese: "如果你这样做，正常情况下这意味今天白天不会再有其他人被处决，因为每个白天只有一次处决。"
- The English says no other execution may happen "by normal means". The Chinese says that "under normal circumstances" nobody else is executed today. The qualifier attaches to different things (the means of execution versus the circumstances).
- 中文说明: 英文说“通过正常方式”今天不会再有其他处决；中文说“正常情况下”今天白天不会再有其他人被处决。限定语修饰的对象不同（处决的方式与所处的情况）。
- Ruling: 2026-12-14, the session under D52. Align: both say only that there is one execution a day, so after the Mutant's execution there is normally no other that day; neither text names an exception and none is added. / 对齐合并：两者都只是说每个白天只有一次处决，因此畸形秀演员被处决后，当天通常不会再有其他处决；两种文本都没有指出例外，这里也不添加。

**mutant.2** · how to run · could change play: unsure

- English: "They '''die'''—mark them with a shroud."
- Chinese: "向所有人宣布他被处决。并在魔典中为他放置帷幕标记。"
- The English how-to-run states explicitly that the executed Mutant dies. The Chinese how-to-run says to announce the execution and place the shroud marker, without a sentence saying that the player dies.
- 中文说明: 英文的运作方式明确说被处决的畸形秀演员死亡；中文的运作方式说向所有人宣布他被处决，并在魔典中为他放置帷幕标记，但没有一句话说明该玩家死亡。
- Ruling: 2026-12-14, the session under D52. Align: the Mutant's execution kills as any execution does under the general rules; the Chinese page says so in its summary ("宣布他的死亡"), and the shroud marks a dead player. / 对齐合并：畸形秀演员被处决时，与通则下的任何处决一样死亡；中文页面在角色简介中已写明（“宣布他的死亡”），帷幕标记也表示玩家已死亡。

### witch (Witch / 女巫)

**witch.1** · only in chinese · could change play: yes

- English: absent
- Chinese: "移除时机：在黄昏时，或女巫死亡或离场时。"
- The Chinese page says the CURSED marker is removed at dusk, or when the Witch dies or leaves play. The English page says the curse lasts one day and is removed when three players are alive; it does not say the curse ends when the Witch dies or leaves play.
- Second reading (D25): English inferred in `en-inferred-witch`, under witch.1.

**witch.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "若此时女巫醉酒中毒，不放置该标记。"
- The Chinese page states that the CURSED marker is not placed if the Witch is drunk or poisoned when she chooses. The English page does not state this.
- Second reading (D25): English inferred in `en-inferred-witch`, under witch.2.

**witch.3** · example · could change play: unsure

- English: "because abilities do not affect exiles"
- Chinese: "因为[[女巫]]的诅咒不影响发起流放"
- The outcome of the example is the same, but the stated reason differs. English gives a general rule (abilities do not affect exiles). Chinese says only that the Witch's curse does not affect calling for an exile.
- Ruling: 2026-12-14, the session under D52. Align: abilities cannot affect an exile in any way (glossary, both languages); the Witch's curse not affecting a call for an exile is one instance of that rule. / 对齐合并：角色能力不能以任何形式影响流放（两种语言的术语表）；女巫的诅咒不影响发起流放，只是这条规则的一个例子。

### cerenovus (Cerenovus / 洗脑师)

**cerenovus.1** · ability · could change play: possibly

- English: "they are "mad" they are this character tomorrow, or might be executed."
- Chinese: "他明天白天和夜晚需要“疯狂”地证明自己是这个角色，不然他可能被处决。"
- The English ability line says "tomorrow". The Chinese ability line says "tomorrow during the day and the night". (The English how-to-run text does say "During the next day or night".)
- Ruling: 2026-12-12, the session under D52. Align: the mad player must be mad tomorrow, day and night, and the Storyteller may execute them during the next day or night, as both how-to-run texts say. When the madness ends is left to cerenovus.2. / 对齐合并：被选中的玩家明天白天和夜晚都需要“疯狂”，说书人可以在下一个白天或夜晚处决他，两边的运行说明都如此。疯狂何时结束留给 cerenovus.2。

**cerenovus.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "移除时机：在下一个夜晚的黎明时，或洗脑师死亡或离场时。"
- The Chinese page says the MAD marker is removed at the dawn that ends the next night, or when the Cerenovus dies or leaves play. The English page does not say when madness ends beyond "the next day or night", and does not mention the Cerenovus dying or leaving play.
- Second reading (D25): English inferred in `en-inferred-cerenovus`, under cerenovus.2.

**cerenovus.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "上一夜洗脑师选择的玩家仍然还处于疯狂状态，并且可能会因为不够疯狂而被处决"
- The Chinese page states that after the Cerenovus chooses a new player on the following night, the previously chosen player is still mad until dawn and can still be executed (so two players can be mad at once, while the physical game has one marker). The English page does not say this.
- Second reading (D25): English inferred in `en-inferred-cerenovus`, under cerenovus.3.

**cerenovus.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "若此时洗脑师醉酒中毒，不放置该标记。"
- The Chinese page states that the MAD marker is not placed if the Cerenovus is drunk or poisoned when choosing. The English page does not state this.
- Second reading (D25): English inferred in `en-inferred-cerenovus`, under cerenovus.4.

### pithag (Pit-Hag / 麻脸巫婆)

**pithag.1** · how to run · could change play: yes

- English: "you may choose any players to kill or to protect throughout the night to balance the game"
- Chinese: "你能在当晚杀死任意数量的玩家或阻止被恶魔攻击的玩家死亡来平衡游戏"
- The English lets the Storyteller protect "any players". The Chinese limits the protection to preventing the death of players attacked by the Demon.
- Ruling: 2026-12-12, the owner, in chat. Follow Chinese: the Storyteller may kill any players that night, but may protect only players attacked by the Demon. / 依照中文：说书人可以在当晚杀死任意玩家，但只能阻止被恶魔攻击的玩家死亡。

**pithag.2** · only in chinese · could change play: yes

- English: absent
- Chinese: "说书人只能阻止恶魔造成的死亡，由非恶魔玩家造成的死亡无法阻止。"
- The Chinese rule details state that only deaths caused by a Demon can be prevented, and deaths caused by non-Demon players cannot. The English page has no such limit (see finding 1).
- Second reading (D25): **a conflict for the owner** (D17); no English inferred. The English text does speak: "If a Demon is created, you may choose any players to kill or to protect throughout the night to balance the game.". The English page lets the Storyteller choose any players to protect throughout the night, while the Chinese text allows preventing only deaths caused by a Demon, so the scope of protection differs.
- Ruling: 2026-12-12, the owner, in chat. Adopt: the Storyteller can prevent only deaths caused by a Demon; deaths caused by non-Demon players cannot be prevented. / 采纳：说书人只能阻止恶魔造成的死亡，非恶魔玩家造成的死亡无法阻止。

**pithag.3** · only in chinese · could change play: yes

- English: absent
- Chinese: "说书人造成的死亡视为麻脸巫婆造成，因此不会触发[[贤者]]、[[唱诗男孩]]等角色的能力，也能够成功杀死[[士兵]]"
- The Chinese page states consequences of the extra deaths counting as caused by the Pit-Hag: they do not trigger abilities such as the Sage's or Choirboy's, and they can kill the Soldier. The English page says only that additional deaths are considered attacks from the Pit-Hag and states none of these consequences.
- Second reading (D25): English inferred in `en-inferred-pithag`, under pithag.3.

**pithag.4** · how to run · could change play: unsure

- English: "Additional deaths are considered attacks from the Pit-Hag."
- Chinese: "由你选择且未被恶魔选择的玩家的死亡视为被麻脸巫婆杀死。"
- The English says "additional deaths" are considered attacks from the Pit-Hag. The Chinese says the deaths of players chosen by the Storyteller and not chosen by the Demon are considered kills by the Pit-Hag. The set of deaths covered is worded differently, and "attack" versus "killed by" differ.
- Ruling: 2026-12-12, the owner, in chat. Follow Chinese: the deaths of players the Storyteller chose and the Demon did not choose count as killed by the Pit-Hag. / 依照中文：由说书人选择且未被恶魔选择的玩家的死亡视为被麻脸巫婆杀死。

**pithag.5** · only in chinese · could change play: possibly

- English: absent
- Chinese: "麻脸巫婆造成死亡的时间范围为当前剧本中首个能够造成死亡的恶魔行动开始前，到最后一个能够造成死亡的恶魔行动结束后。"
- The Chinese page defines a time window for these deaths (from before the first death-causing Demon on the script acts until after the last one acts), and says the Storyteller may act several times within it. The English page says only "throughout the night".
- Second reading (D25): **a conflict for the owner** (D17); no English inferred. The English text does speak: "If a Demon is created, you may choose any players to kill or to protect throughout the night to balance the game.". The English page lets the Storyteller kill or protect 'throughout the night', while the Chinese text bounds the window by the actions of the death-causing Demons on the script, so both speak on the timing and differ.
- Ruling: 2026-12-12, the owner, in chat. Adopt: the Storyteller may cause or prevent these deaths, possibly several times, from before the first death-causing Demon on the script acts until after the last one acts. / 采纳：说书人可以在当前剧本中首个能够造成死亡的恶魔行动开始前，到最后一个能够造成死亡的恶魔行动结束后这段时间内（可多次）造成或阻止这些死亡。

**pithag.6** · only in chinese · could change play: yes

- English: absent
- Chinese: "一旦说书人决定杀死某个还未唤醒的恶魔，这名恶魔玩家当晚就不会被唤醒。否则，就需要唤醒这名玩家。"
- The Chinese page states that a Demon the Storyteller decides to kill before it has woken is not woken that night, and otherwise it must be woken. The English page does not say this.
- Second reading (D25): English inferred in `en-inferred-pithag`, under pithag.6.

**pithag.7** · only in chinese · could change play: possibly

- English: absent
- Chinese: "说书人只能造成更多的死亡或阻止原本要发生的死亡，其他类型的恶魔能力无法阻止"
- The Chinese page states the Storyteller can only add deaths or prevent deaths, and cannot prevent other Demon effects (it names poisoning and resurrection as examples). The English page does not say this.
- Second reading (D25): English inferred in `en-inferred-pithag`, under pithag.7.

**pithag.8** · only in chinese · could change play: possibly

- English: absent
- Chinese: "只要麻脸巫婆创造了恶魔，即使在那之后麻脸巫婆离场、失去能力或死亡，当晚说书人仍然可以决定造成或阻止死亡。"
- The Chinese page states that the Storyteller's power over deaths that night continues even if the Pit-Hag afterwards leaves play, loses the ability or dies. The English page does not say this.
- Second reading (D25): English inferred in `en-inferred-pithag`, under pithag.8.

**pithag.9** · only in chinese · could change play: possibly

- English: absent
- Chinese: "不建议说书人阻止恶魔成功攻击的玩家的死亡，并再自己决定让这名玩家死亡，因为这会造成更多的混乱。"
- The Chinese page advises the Storyteller not to prevent a Demon's successful kill and then kill the same player by their own decision. The English page has no such instruction.
- Second reading (D25): English inferred (a recommendation to the Storyteller) in `en-inferred-pithag`, under pithag.9.

**pithag.10** · ability · could change play: unsure

- English: "If a Demon is made, deaths tonight are arbitrary."
- Chinese: "如果因此创造了一个恶魔，当晚的死亡由说书人决定。"
- The English ability line says deaths are "arbitrary" and does not name who decides. The Chinese ability line says the deaths that night are decided by the Storyteller.
- Ruling: 2026-12-12, the session under D52. Align: the deaths that night are the Storyteller's to decide; the English how-to-run says the Storyteller chooses them. / 对齐合并：当晚的死亡由说书人决定；英文运行说明写明由说书人选择。

**pithag.11** · clarification · could change play: unsure

- English: "Each night, the Pit-Hag chooses a player and a character to turn that player into."
- Chinese: "除首个夜晚以外的每个夜晚，麻脸巫婆需要选择一名玩家和一个角色，那名玩家变为她选择的角色。"
- The English summary bullet says "Each night" with no exception. The Chinese bullet says "each night except the first". (Both ability lines carry the asterisk and both how-to-run texts say except the first night; the difference is in this bullet only.)
- Ruling: 2026-12-12, the session under D52. Align: each night except the first, as both ability lines and both how-to-run texts say. / 对齐合并：除首个夜晚以外的每个夜晚，两边的能力和运行说明都如此。

**pithag.12** · clarification · could change play: possibly

- English: "If there is a spare token, the Pit-Hag can create an extra Village Idiot."
- Chinese: "如果村夫在场数量不足3人，麻脸巫婆可以创造新的村夫。"
- Jinx with the Village Idiot. The English condition is that a spare token exists. The Chinese condition is that fewer than 3 Village Idiots are in play.
- Ruling: 2026-12-12, the owner, in chat. Follow Chinese: the Pit-Hag may create a new Village Idiot while fewer than 3 Village Idiots are in play. Owner's note: "The Chinese rule indicates village idiot's ability '+0~2 village idiots'" (the Village Idiot page is not pinned; the pinned script tool's roles.json also gives "+0 to +2 Village Idiots"). / 依照中文：如果村夫在场数量不足3人，麻脸巫婆可以创造新的村夫。所有者的说明（原文为英文）：中文规则写明村夫的能力为“+0~2 个村夫”（村夫页面未固定；已固定的剧本工具 roles.json 同样写作“+0 to +2 Village Idiots”）。

**pithag.13** · only in chinese · could change play: possibly

- English: absent
- Chinese: "如果梼杌变成了其他角色，因为梼杌而失去能力的爪牙会立即死亡。"
- The Chinese page has a jinx with the character 梼杌 (Chinese "华灯" series). The English jinx list has no such entry.
- Second reading (D25): English inferred in `en-inferred-pithag`, under pithag.13.

**pithag.14** · only in chinese · could change play: possibly

- English: absent
- Chinese: "麻脸巫婆无法创造戏子（改），麻脸巫婆创造的邪恶玩家无法获得戏子（改）的能力。"
- The Chinese page has a jinx with the character 戏子（改） (Chinese "华灯" series). The English jinx list has no such entry.
- Second reading (D25): English inferred in `en-inferred-pithag`, under pithag.14.

**pithag.15** · only in chinese · could change play: possibly

- English: absent
- Chinese: "**[[戏子]]：互为克星的角色在同一时间里只能有其中一个角色在场。"
- The Chinese page has a jinx with the character 戏子 (Chinese "华灯" series): only one of the jinxed characters can be in play at a time. The English jinx list has no such entry.
- Second reading (D25): English inferred in `en-inferred-pithag`, under pithag.15.

**pithag.16** · only in english · could change play: possibly

- English: "You ''can'' transform Travellers... maybe. It's an optional rule that your Storyteller may allow."
- Chinese: absent
- The English tips section says transforming Travellers is an optional rule the Storyteller may allow, and that a Traveller changed into a non-Traveller has their Town Square token changed. The Chinese page has no statement about the Pit-Hag and Travellers.

### eviltwin (Evil Twin / 镜像双子)

**eviltwin.1** · clarification · could change play: possibly

- English: "The Evil Twin is paired with a good player, chosen by the Storyteller, called the Good Twin."
- Chinese: "由说书人来选择镜像双子与一名对立阵营玩家配对，被选择的玩家是对立双子。"
- The English bullet says the Evil Twin is paired with a good player (the "Good Twin"). The Chinese bullet says the Evil Twin is paired with a player of the opposing alignment (the "opposing twin"). These differ when the Evil Twin player is good.
- 中文说明: 英文的角色简介说镜像双子与一名善良玩家（“善良双子”）配对；中文说镜像双子与一名对立阵营的玩家（“对立双子”）配对。当镜像双子玩家是善良阵营时，两者不同。
- Ruling: 2026-12-14, the session under D52. Follow Chinese: the twin is a player of the opposing alignment, as the ability line says in both languages ("an opposing player"). The English bullet's "good player" is the usual case of an evil Evil Twin, and the English page itself describes a good Evil Twin paired with an evil player. / 依照中文：双子是一名对立阵营的玩家，两种语言的能力描述都如此说明（“一名对立阵营的玩家”）。英文简介中的“善良玩家”是镜像双子为邪恶时的通常情况，英文页面本身也描述了善良的镜像双子与一名邪恶玩家配对的情形。

**eviltwin.2** · how to run · could change play: possibly

- English: "During the first night, wake both Twins. Let them make eye contact."
- Chinese: "我们建议说书人在熟悉镜像双子的角色能力逻辑之后，分别单独唤醒镜像双子和其对立双子，并用原本的提示方式对两名玩家单独进行提示，而不是让他们进行眼神接触来确认。"
- The English tells the Storyteller to wake both twins together and let them make eye contact. The Chinese how-to-run text wakes both together but leaves out the eye contact, and the Chinese rule details recommend waking the two twins separately instead of eye contact (it says the joint method can cause problems on mixed scripts).
- 中文说明: 英文让说书人同时唤醒两名双子，并让他们进行眼神接触；中文的运作方式同样同时唤醒两人，但没有提到眼神接触，而中文的规则细节建议分别单独唤醒两名双子，而不是让他们通过眼神接触确认（并说在混合剧本中同时唤醒的方式可能引发问题）。
- Ruling: 2026-12-14, the session under D52. Align: each twin learns who the other is and the other's character, whichever way the Storyteller wakes them; waking them together or separately is table procedure, and the engine records only that each was told. The Chinese recommendation to wake them separately is the Storyteller's to follow. / 对齐合并：无论说书人以哪种方式唤醒，两名双子都各自得知对方是谁以及对方的角色；同时唤醒还是分别唤醒属于桌面流程，引擎只记录每名双子已被告知。中文建议分别唤醒，是否照做由说书人决定。

**eviltwin.3** · example · could change play: possibly

- English: "The Demon dies. The game continues, with no death at night from now on. Two days later, the Evil Twin dies. Good wins."
- Chinese: "善良玩家稀里糊涂地处决了恶魔。游戏继续，从现在开始，夜晚没有人死亡。"
- The English example continues until the Evil Twin dies and good wins. The Chinese example stops at "the game continues" and never shows the good win after the Evil Twin's later death (it also adds a detail about both twins claiming to be the Artist).
- 中文说明: 英文的范例一直写到镜像双子死亡、善良阵营获胜；中文的范例停在“游戏继续”，没有写出镜像双子之后死亡时善良阵营获胜（中文还多了两名双子都声称自己是艺术家的细节）。
- Ruling: 2026-12-14, the session under D52. Align: the examples differ only in length and detail; the Chinese page says elsewhere that the game continues after the Demon dies and that the Evil Twin must also die for good to win. / 对齐合并：两个范例只在长度和细节上不同；中文页面在别处同样说明恶魔死亡后游戏继续，善良阵营还需要镜像双子死亡才能获胜。

**eviltwin.4** · how to run · could change play: unsure

- English: "either make the other Twin the Demon player or a dead player, so that the good team is still able to win"
- Chinese: "你可以选择恶魔或一名死亡的玩家作为对立双子，这样的话，善良玩家仍然有机会获胜。"
- For an Evil Twin created by the Pit-Hag on the final night, the English is written as an instruction (make the other twin the Demon or a dead player). The Chinese is written as a permission ("you can choose").
- 中文说明: 对于麻脸巫婆在最后一个夜晚创造的镜像双子，英文写成指示（让另一名双子是恶魔玩家或一名死亡玩家）；中文写成许可（“你可以选择”）。
- Ruling: 2026-12-14, the session under D52. Align: both are advice on the Storyteller's choice of twin for an Evil Twin the Pit-Hag creates on the final night, given so that good can still win; neither forbids another choice, so the engine offers every legal twin and the Storyteller decides. / 对齐合并：两者都是针对麻脸巫婆在最后一个夜晚创造镜像双子时，说书人如何选择对立双子的建议，目的都是让善良阵营仍有机会获胜；两者都不禁止其他选择，因此引擎给出所有合法的对立双子，由说书人决定。

**eviltwin.5** · clarification · could change play: unsure

- English: "Good will need to kill the Evil Twin as well as the Demon to win."
- Chinese: "善良阵营要杀死镜像双子以取得胜利。"
- The English says good must kill the Evil Twin as well as the Demon. The Chinese sentence says good must kill the Evil Twin to win and does not mention the Demon in that sentence.
- 中文说明: 英文说善良阵营需要杀死镜像双子以及恶魔才能获胜；中文的这句话说善良阵营要杀死镜像双子以取得胜利，没有在这句话中提到恶魔。
- Ruling: 2026-12-14, the session under D52. Align: good still needs the Demon dead under the general rules, and while both twins live also needs the Evil Twin dead; the Chinese sentence before this one and its tips say the same. / 对齐合并：按通则，善良阵营仍然需要恶魔死亡；在两名双子都存活时，还需要镜像双子死亡。中文在这句话的前一句以及提示部分说的也是同样的意思。

**eviltwin.6** · ability · could change play: unsure

- English: "You & an opposing player know each other."
- Chinese: "你与一名对立阵营的玩家互相知道对方是什么角色。"
- The English ability line says the two players "know each other". The Chinese ability line says they know what character the other is.
- 中文说明: 英文的能力描述说两名玩家“互相知道对方”；中文的能力描述说他们互相知道对方是什么角色。
- Ruling: 2026-12-14, the session under D52. Align: each twin learns the other's character; the English ability line is terse, but the English summary ("learn each other's character") and how to run (each is shown the other's character token) say the same as the Chinese. / 对齐合并：两名双子各自得知对方的角色；英文的能力描述较为简略，但英文的角色简介（“得知对方的角色”）和运作方式（向每人展示对方的角色标记）与中文说的一致。

**eviltwin.7** · only in chinese · could change play: unsure

- English: absent
- Chinese: "移除时机：镜像双子死亡或离场时。"
- The Chinese reminder-token section says the twin marker is removed when the Evil Twin dies or leaves play, and lists when it is placed again (twins of the same alignment, or a new Evil Twin created). The English page gives no marker removal rule (it does say a dead Evil Twin has no ability).
- Second reading (D25): English inferred in `en-inferred-eviltwin`, under eviltwin.7.

**eviltwin.8** · only in chinese · could change play: possibly

- English: absent
- Chinese: "镜像双子在梼杌的能力判断中被当作“不具有能力”。"
- The Chinese page has a jinx with the character 梼杌 (Chinese "华灯" series). The English jinx list has only the Plague Doctor.
- Second reading (D25): English inferred in `en-inferred-eviltwin`, under eviltwin.8.

**eviltwin.9** · only in chinese · could change play: possibly

- English: absent
- Chinese: "如果姑获鸟获得了镜像双子的能力，新对立双子会知道“姑获鸟在场”，但不会知道姑获鸟是谁。"
- The Chinese page has a jinx with the character 姑获鸟 (Chinese "华灯" series). The English jinx list has no such entry.
- Second reading (D25): English inferred in `en-inferred-eviltwin`, under eviltwin.9.

**eviltwin.10** · only in chinese · could change play: possibly

- English: absent
- Chinese: "**[[戏子（改）]]：互为克星的角色在同一时间里只能有其中一个角色在场。"
- The Chinese page has jinxes with the characters 戏子 and 戏子（改） (Chinese "华灯" series), both saying only one of the jinxed characters can be in play at a time. The English jinx list has no such entries.
- Second reading (D25): English inferred in `en-inferred-eviltwin`, under eviltwin.10.

### nodashii (No Dashii / 诺-达鲺)

**nodashii.1** · clarification · could change play: unsure

- English: "as neighboring Outsiders, Minions, or Travellers are skipped"
- Chinese: "诺-达鲺的效果会跳过与他相邻的非镇民角色"
- The English lists the skipped neighbours as Outsiders, Minions and Travellers. The Chinese says all non-Townsfolk characters are skipped, which also covers a neighbouring Demon.
- 中文说明: 英文列出被跳过的邻座是外来者、爪牙和旅行者；中文说跳过所有非镇民角色，因此也包括相邻的恶魔。
- Ruling: 2026-12-13, the owner, on the dashboard. Follow Chinese: the No Dashii's poisoning skips every neighbouring non-Townsfolk character, a neighbouring Demon included. / 依照中文：诺-达鲺的中毒效果跳过所有相邻的非镇民角色，包括相邻的恶魔。

**nodashii.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "一旦诺-达鲺及其邻近的玩家角色的座次或角色发生变化，就需要移动“中毒”标记至满足条件的玩家角色标记旁。"
- The Chinese page says the POISONED markers move when either the seating or the characters of the No Dashii and its neighbours change. The English page lists only character changes (a Townsfolk becoming a non-Townsfolk, the No Dashii changing character, a new No Dashii) and does not mention seating changes.
- Second reading (D25): English inferred in `en-inferred-nodashii`, under nodashii.2.

**nodashii.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "放置条件：诺-达鲺选择的玩家当前存活，且能被诺-达鲺杀死，且诺-达鲺未醉酒中毒"
- The Chinese page states the conditions for placing the DEAD marker: the chosen player is alive, can be killed by the No Dashii, and the No Dashii is not drunk or poisoned. The English page says only "That player dies".
- Second reading (D25): English inferred in `en-inferred-nodashii`, under nodashii.3.

**nodashii.4** · how to run · could change play: unsure

- English: "move the No Dashii's '''POISONED''' reminders immediately if needed"
- Chinese: "如有需要，立即移除诺-达鲺的“中毒”提示标记"
- The English says to move the POISONED reminders. The Chinese how-to-run sentence says to remove them (the Chinese reminder-token section, by contrast, says to move them).
- 中文说明: 英文说要移动诺-达鲺的“中毒”提示标记；中文的运作方式说要移除这些标记（而中文的提示标记一节说的是移动）。
- Ruling: 2026-12-13, the owner, on the dashboard. Follow English: when needed, the No Dashii's POISONED reminders are moved to the players who now qualify, as the Chinese reminder-token section also says, not only removed. / 依照英文：如有需要，诺-达鲺的“中毒”提示标记被移动到当前满足条件的玩家旁（中文提示标记一节也是如此），而不只是移除。

### vigormortis (Vigormortis / 亡骨魔)

**vigormortis.1** · only in chinese · could change play: yes

- English: absent
- Chinese: "就需要移动“中毒”标记至与“保留能力”的爪牙玩家同一侧的满足条件的玩家角色标记旁（不会因此将“中毒”标记替换到爪牙玩家的另一侧去）"
- The Chinese page states that when the poisoned player stops being the nearest Townsfolk to the dead Minion, the poison moves to the qualifying player on the same side of that Minion and never to the other side. The English page does not say what happens in that case.
- Second reading (D25): English inferred in `en-inferred-vigormortis`, under vigormortis.1.

**vigormortis.2** · clarification · could change play: possibly

- English: "A Mastermind that has their ability keeps it if the Vigormortis dies."
- Chinese: "如果亡骨魔死亡，被亡骨魔杀死的主谋依然保留能力。"
- Jinx with the Mastermind. The English covers "a Mastermind that has their ability". The Chinese covers a Mastermind that was killed by the Vigormortis.
- 中文说明: 与主谋的相克规则：英文涵盖“拥有能力的主谋”；中文涵盖被亡骨魔杀死的主谋。
- Ruling: 2026-12-13, the owner, on the dashboard. Follow Chinese: in the Mastermind jinx, a Mastermind killed by the Vigormortis keeps their ability if the Vigormortis dies. / 依照中文：在与主谋的相克规则中，如果亡骨魔死亡，被亡骨魔杀死的主谋依然保留能力。

**vigormortis.3** · clarification · could change play: unsure

- English: "as neighboring Outsiders, Minions, or Travellers are skipped"
- Chinese: "在说书人选择中毒玩家时会跳过与爪牙相邻的非镇民角色"
- The English lists the skipped neighbours as Outsiders, Minions and Travellers. The Chinese says all non-Townsfolk characters are skipped, which also covers a neighbouring Demon.
- 中文说明: 英文列出被跳过的邻座是外来者、爪牙和旅行者；中文说跳过所有非镇民角色，因此也包括相邻的恶魔。
- Ruling: 2026-12-13, the owner, on the dashboard. Follow Chinese: when the Storyteller chooses the poisoned player, every non-Townsfolk neighbour of the Minion is skipped, a neighbouring Demon included. / 依照中文：说书人选择中毒玩家时，跳过爪牙所有相邻的非镇民角色，包括相邻的恶魔。

**vigormortis.4** · example · could change play: unsure

- English: "The Vigormortis kills the {{Evil|Witch}}, who curses and kills a player."
- Chinese: "[[女巫]]诅咒并杀死一名玩家之后，[[女巫]]被[[亡骨魔]]杀死。"
- The order of events differs. In English the new Witch is killed by the Vigormortis and then curses and kills a player. In Chinese the Witch curses and kills a player first and is killed by the Vigormortis afterwards.
- 中文说明: 事件顺序不同：英文中新的女巫被亡骨魔杀死后诅咒并杀死一名玩家；中文中女巫先诅咒并杀死一名玩家，之后才被亡骨魔杀死。
- Ruling: 2026-12-13, the owner, on the dashboard. Follow English: in the Pit-Hag example, the Vigormortis kills the new Witch, who keeps her ability and then curses and kills a player. Owner's note: "the curse is a \"token effect\" on a player.." / 依照英文：在麻脸巫婆的例子中，亡骨魔杀死新的女巫，女巫保留能力，之后诅咒并杀死一名玩家。所有者的说明（原文为英文）：“诅咒是作用在玩家身上的‘标记效果’。”

**vigormortis.5** · only in chinese · could change play: possibly

- English: absent
- Chinese: "放置条件：亡骨魔选择的玩家当前存活，且能被亡骨魔杀死，且亡骨魔未醉酒中毒"
- The Chinese page states the conditions for placing the DEAD marker: the chosen player is alive, can be killed by the Vigormortis, and the Vigormortis is not drunk or poisoned. The English page does not state these conditions.
- Second reading (D25): English inferred in `en-inferred-vigormortis`, under vigormortis.5.

### vortox (Vortox / 涡流)

**vortox.1** · clarification · could change play: possibly

- English: "If the Vortox kills the Banshee, all players learn that the Banshee has died."
- Chinese: "如果涡流杀死了报丧女妖，玩家仍然会得知正确信息。"
- Jinx with the Banshee. The English says all players learn that the Banshee has died. The Chinese says players still learn correct information, and adds a note that a "general simplification principle" on the Chinese wiki already covers this and the jinx is only explanatory; the English page has no such note.
- Ruling: 2026-12-12, the session under D52. Align: the Vortox does not falsify the Banshee's announcement; all players learn truly that the Banshee has died. / 对齐合并：涡流不会让报丧女妖的公告变为错误信息；所有玩家如实得知报丧女妖已死亡。

**vortox.2** · ability · could change play: unsure

- English: "Townsfolk abilities yield false info."
- Chinese: "镇民玩家的能力都会产生错误信息。"
- The English ability line speaks of "Townsfolk abilities". The Chinese ability line speaks of the abilities of Townsfolk players.
- Ruling: 2026-12-12, the session under D52. Align: a Townsfolk player who gets information from their ability gets false information; the English page's own detail bullet says "a Townsfolk player". / 对齐合并：镇民玩家从自己的能力中获得的信息都是错误的；英文页面自己的说明条目也写作“镇民玩家”。

**vortox.3** · example · could change play: unsure

- English: "because this information comes from the {{Evil|Pit-Hag}}'s ability, not a Townsfolk's ability"
- Chinese: "因为这个信息来自于玩家的角色变化，而非镇民的能力"
- The outcome of the example is the same, but the stated reason differs. English says the information comes from the Pit-Hag's ability. Chinese says it comes from the player's character change.
- Ruling: 2026-12-12, the session under D52. Align: the information is true because it comes from the player's character change, not from a Townsfolk ability; the English page also says the Vortox does not affect information from a character change. / 对齐合并：该信息为真，因为它来自玩家的角色变化，而不是镇民的能力；英文页面也说涡流不影响角色变化带来的信息。

**vortox.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "放置条件：涡流选择的玩家当前存活，且能被涡流杀死，且涡流未醉酒中毒"
- The Chinese page states the conditions for placing the DEAD marker: the chosen player is alive, can be killed by the Vortox, and the Vortox is not drunk or poisoned. The English page says only "That player dies".
- Second reading (D25): English inferred in `en-inferred-vortox`, under vortox.4.

### fanggu (Fang Gu / 方古)

**fanggu.1** · ability · could change play: possibly

- English: "The 1st Outsider this kills becomes an evil Fang Gu & you die instead."
- Chinese: "被该能力杀死的外来者改为变成邪恶的方古且你代替他死亡，但每局游戏仅能成功转化一次。"
- The English ties the effect to "the 1st Outsider this kills". The Chinese says an Outsider killed by this ability becomes the Fang Gu, limited to one successful conversion per game. The limit is expressed on different things (the first Outsider killed versus one successful conversion).

**fanggu.2** · how to run · could change play: unsure

- English: "Show them the '''YOU ARE''' info token, then the Fang Gu token, then the '''YOU ARE''' info token, then a thumbs-down."
- Chinese: "依次向他展示“你是”信息标记、向下的大拇指、方古角色标记。"
- The sequence shown to the new Fang Gu differs. English: YOU ARE, Fang Gu token, YOU ARE again, thumbs-down. Chinese: YOU ARE, thumbs-down, Fang Gu token (YOU ARE shown once, different order).

**fanggu.3** · clarification · could change play: unsure

- English: "If there would be two Demons, one of which was the Scarlet Woman, the Scarlet Woman remains the Scarlet Woman."
- Chinese: "如果即将出现两名存活的恶魔，其中之一是由红唇女郎转变的，红唇女郎不会变成恶魔。"
- Jinx with the Scarlet Woman. The English condition is "two Demons". The Chinese condition is "two living Demons".

**fanggu.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "放置条件：方古选择的玩家当前存活，且能被方古杀死，且方古未醉酒中毒"
- The Chinese page states the conditions for placing the DEAD marker: the chosen player is alive, can be killed by the Fang Gu, and the Fang Gu is not drunk or poisoned. The English page does not state these conditions.
- Second reading (D25): English inferred in `en-inferred-fanggu`, under fanggu.4.

## General rules

Notes from the comparison:

> Scope: the seven English files in en-wiki/ (rules-explanation, setup, abilities, states, alignment, character-types, glossary) against the four Chinese files in zh-wiki/ (rules-summary, important-details, glossary, rules-explanation). Findings only; nothing here says which text is right.
> Coverage notes:
> - Neither language's files contain the table of how many Townsfolk, Outsiders, Minions and Demons there are per player count. Both only point to a printed sheet, so the numbers could not be compared.
> - The English files have no page that walks through the night and day procedure. The Chinese rules-summary.wiki does. Many "only in Chinese" findings below come from that; "absent" means absent from the seven English files listed above, not necessarily from the English rules as a whole.

### Setup

**setup.1** · rule · could change play: unsure

- English: "if you are the Drunk, you drew a different character token out of the bag" (rules-explanation.wiki)
- Chinese: "如果你是酒鬼，你会从袋子里抽出一个镇民角色标记" (rules-explanation.wiki)
- English says the Drunk drew "a different character token"; Chinese says the Drunk draws a Townsfolk character token.
- Ruling: 2026-12-12, the session under D52. Align: the Drunk's player draws a Townsfolk token, as the English Drunk page says; "a different character token" is the same token in other words. / 对齐合并：酒鬼玩家抽到的是一个镇民角色标记，英文酒鬼页面也是这样说的；“另一个角色标记”指的是同一个标记。

**setup.2** · glossary term · could change play: unsure

- English: "It lists how many Townsfolk, Outsiders and Minions are in the current game" (glossary.wiki)
- Chinese: "列举出了当前游戏中会有多少名镇民、外来者、爪牙和恶魔" (glossary.wiki)
- The Chinese definition of the Traveller sheet says it also lists the number of Demons; the English one names only Townsfolk, Outsiders and Minions.
- Ruling: 2026-12-12, the session under D52. Align: the Traveller sheet is a printed reference to the setup counts; whether its definition also names the Demon count changes neither the counts nor any rule. / 对齐合并：旅行者列表只是配置人数的印刷参考；其定义是否也列出恶魔人数，既不改变人数，也不改变任何规则。

### Phases of a day and a night

**phases-of-a-day-and-a-night.1** · only in chinese · could change play: possibly

- English: absent
- Chinese: "在夜晚，玩家仍可自由发言，但是说书人应该禁止玩家聊到与当晚有关的任何事情" (rules-summary.wiki)
- Chinese says players may still talk at night but the Storyteller should forbid any talk about that night's events. The English files have no rule about talking at night beyond the general "You may say whatever you want at any time."
- Second reading (D25): a conflict; the project owner ruled on it (D28). English inferred in `en-inferred-rules-summary`, under phases-of-a-day-and-a-night.1.

**phases-of-a-day-and-a-night.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "(1)同时唤醒所有的爪牙，告诉他们谁是恶魔。" (rules-summary.wiki)
- Chinese gives a first-night procedure: wake all Minions together first and show them the Demon, then wake the Demon. The English files define what Minion info and Demon info contain but give no procedure or order for them.
- Second reading (D25): English inferred in `en-inferred-rules-summary`, under phases-of-a-day-and-a-night.2.

**phases-of-a-day-and-a-night.3** · rule · could change play: yes

- English: "they only learn which players died, not how" (abilities.wiki)
- Chinese: "并宣布这个夜晚死亡和复活的玩家（相对于黄昏而言生死状态发生了变化的玩家才会宣布）" (rules-summary.wiki)
- English says players learn which players died. Chinese says the Storyteller announces players who died and players who came back to life, and only those whose alive/dead state differs from what it was at dusk.
- Ruling: 2026-12-12, the session under D52. Follow English, as the owner directs when the Chinese passage gives no reason for its test: at dawn the Storyteller declares which players died in the night and which became alive again, never how; a player who died and was resurrected in the same night is declared both. The owner may overturn this. / 依照英文（中文段落没有说明其判断标准的理由，按所有者的指示依照英文）：黎明时说书人宣布当晚哪些玩家死亡、哪些玩家复活，但不说明原因；在同一夜晚死亡又复活的玩家，两者都要宣布。所有者可以推翻此裁定。

**phases-of-a-day-and-a-night.4** · only in chinese · could change play: possibly

- English: absent
- Chinese: "如果没有人在夜晚死亡，也需要告诉玩家，但是不要说为什么没有人死亡。" (rules-summary.wiki)
- Chinese requires the Storyteller to tell the players when nobody died in the night (without the reason), and to announce deaths immediately at dawn. The English files do not state this.
- Second reading (D25): English inferred in `en-inferred-rules-summary`, under phases-of-a-day-and-a-night.4.

**phases-of-a-day-and-a-night.5** · only in chinese · could change play: possibly

- English: absent
- Chinese: "因此如果需要进行私聊，需要告知所有人正在与某位玩家进行私聊。" (rules-summary.wiki)
- Chinese adds a rule for online games: a player who has a private chat must tell everyone that they are chatting privately with that player. The English files have no such rule.
- Second reading (D25): English inferred in `en-inferred-rules-summary`, under phases-of-a-day-and-a-night.5.

**phases-of-a-day-and-a-night.6** · only in chinese · could change play: unsure

- English: absent
- Chinese: "说书人不应该以任何形式参与到玩家的聊天行为中！！！" (rules-summary.wiki)
- Chinese forbids the Storyteller from taking part in players' chats in any form (its example is creating a group chat for the evil players). The English files do not state this.
- Second reading (D25): English inferred in `en-inferred-rules-summary`, under phases-of-a-day-and-a-night.6.

**phases-of-a-day-and-a-night.7** · rule · could change play: possibly

- English: "or you just need some strategy advice... whatever it is, please ask" (rules-explanation.wiki)
- Chinese: "寻求策略建议仅限新人玩家" (rules-summary.wiki)
- English invites any player to ask the Storyteller for strategy advice. Chinese limits asking for strategy advice to new players.
- Ruling: 2026-12-12, the session under D52. Follow English: any player may privately ask the Storyteller for strategy advice; this is table conduct that the engine does not model. / 依照英文：任何玩家都可以私下向说书人寻求策略建议；这属于桌面行为，引擎不对此建模。

### Nominations

**nominations.1** · only in chinese · could change play: possibly

- English: absent
- Chinese: "同一时间只能有一名玩家被提名。" (rules-summary.wiki)
- Chinese states that only one nomination can be open at a time: no new nomination until the vote on the current one has ended. The English files do not state this.
- Second reading (D25): English inferred in `en-inferred-rules-summary`, under nominations.1.

**nominations.2** · only in chinese · could change play: yes

- English: absent
- Chinese: "没错，玩家可以对自己发起提名。" (important-details.wiki)
- Chinese states explicitly that a player may nominate themself. The English files do not say whether self-nomination is allowed.
- Second reading (D25): English inferred in `en-inferred-important-details`, under nominations.2.

**nominations.3** · only in chinese · could change play: possibly

- English: absent
- Chinese: "即将被处决的玩家如果当天还没有发起过提名，也仍可以发起提名。" (rules-summary.wiki)
- Chinese states that the player currently about to be executed may still nominate if they have not nominated today. The English files do not address this.
- Second reading (D25): English inferred in `en-inferred-rules-summary`, under nominations.3.

**nominations.4** · only in chinese · could change play: unsure

- English: absent
- Chinese: "在投票之前，给被提名的玩家一个为自己辩护的机会" (rules-summary.wiki)
- Chinese inserts a step between nomination and vote: the nominated player is given a chance to defend themself. The English files have no such step.
- Second reading (D25): English inferred in `en-inferred-rules-summary`, under nominations.4.

**nominations.5** · only in chinese · could change play: possibly

- English: absent
- Chinese: "就给出当天的最后一次提名机会" (rules-summary.wiki)
- Chinese says the Storyteller decides when there have been enough nominations and closes them with a final call. The English files say the Storyteller calls for nominations but not who ends them or how.
- Second reading (D25): English inferred in `en-inferred-rules-summary`, under nominations.5.

### Voting

**voting.1** · rule · could change play: unsure

- English: "The votes are tallied clockwise, ending with the nominated player." (glossary.wiki)
- Chinese: "被提名的玩家可以投票给自己，如果他愿意的话——他的票会在最后被统计。" (rules-summary.wiki)
- Chinese states explicitly that the nominated player may vote on their own nomination. English only says the tally ends with the nominated player and never states that the nominee may vote.
- Ruling: 2026-12-12, the session under D52. Align: the nominee may vote on their own nomination; the English count ends with the nominee, so the nominee's raised hand is counted. / 对齐合并：被提名者可以对自己的提名投票；英文的计票以被提名者结束，其举起的手同样计入。

### Executions and exile

**executions-and-exile.1** · only in chinese · could change play: yes

- English: absent
- Chinese: "在处决结束后，白天阶段随即结束。" (rules-summary.wiki)
- Chinese puts the execution in an execution phase after nominations close and says the day ends immediately after the execution. The English files say there is at most one execution per day but not when it happens or that the day ends with it.
- Second reading (D25): English inferred in `en-inferred-rules-summary`, under executions-and-exile.1.

**executions-and-exile.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "或宣布这名玩家被处决但没有死亡，如果他因为任何效果导致不死的话" (rules-summary.wiki)
- Chinese says the Storyteller announces either that the executed player dies or that the player was executed but did not die. The English files say an executed player may remain alive but do not say what is announced.
- Second reading (D25): English inferred in `en-inferred-rules-summary`, under executions-and-exile.2.

**executions-and-exile.3** · glossary term · could change play: unsure

- English: "Any players may support an exile, even dead players without a vote token." (glossary.wiki)
- Chinese: "任何玩家都可以支持流放，已死亡玩家也可以不消耗投票标记进行支持。" (glossary.wiki)
- English says dead players who have no vote token may support an exile. Chinese says dead players may support without spending their vote token. Each states a point the other leaves implicit.
- Ruling: 2026-12-12, the session under D52. Align: any player may support an exile, including a dead player; supporting an exile neither needs nor spends a vote token. / 对齐合并：任何玩家都可以支持流放，包括已死亡玩家；支持流放既不需要也不消耗投票标记。

**executions-and-exile.4** · rule · could change play: unsure

- English: "They may be 'exiled' at any time, instead of executed." (character-types.wiki)
- Chinese: "在白天时玩家集体决定杀死一位旅行者玩家的行为。" (glossary.wiki)
- The English character-types page says Travellers may be exiled "at any time". The Chinese text (like the English glossary) describes exile as something done during the day.
- Ruling: 2026-12-12, the session under D52. Align: a Traveller may be exiled at any point during the day, and there may be any number of exiles each day; an exile is not an execution and does not replace one. / 对齐合并：旅行者可以在白天的任何时候被流放，每个白天可以进行任意次数的流放；流放不是处决，也不取代处决。

### Death and what a dead player can and cannot do

**death-and-what-a-dead-player-can-and-cannot-do.1** · only in chinese · could change play: possibly

- English: absent
- Chinese: "死亡玩家的角色不会公开。" (rules-summary.wiki)
- Chinese states that a dead player's character is not revealed. The English files do not state this explicitly.
- Second reading (D25): English inferred in `en-inferred-rules-summary`, under death-and-what-a-dead-player-can-and-cannot-do.1.

### Drunkenness and poisoning

**drunkenness-and-poisoning.1** · rule · could change play: unsure

- English: "Being drunk and being poisoned do the same thing." (states.wiki)
- Chinese: "醉酒状态与中毒状态实际上是相似的。" (important-details.wiki)
- English says drunk and poisoned "do the same thing". Chinese says the two states are "actually similar".
- Ruling: 2026-12-12, the session under D52. Align: drunk and poisoned are two separate states with the same effect: while in either, the player has no ability. / 对齐合并：醉酒和中毒是两种不同的状态，效果相同：处于其中任一状态时，玩家没有能力。

**drunkenness-and-poisoning.2** · rule · could change play: possibly

- English: "I am allowed to lie to you" (rules-explanation.wiki)
- Chinese: "说书人会给你假信息" (rules-explanation.wiki)
- In the text read to players, English says the Storyteller is allowed to give a drunk or poisoned player false information. Chinese says the Storyteller will give false information. (Elsewhere both languages say the Storyteller may.)
- Ruling: 2026-12-12, the session under D52. Align: the Storyteller may, but need not, give a drunk or poisoned player false information. / 对齐合并：说书人可以但不必须给醉酒或中毒的玩家错误信息。

**drunkenness-and-poisoning.3** · only in chinese · could change play: yes

- English: absent
- Chinese: "生死类互动干扰能力是例外，它包含了即时型效果和持续型效果两个部分，在醉酒中毒时只会让持续型效果部分失效" (important-details.wiki)
- Both languages say a persistent ability stops while its owner is drunk or poisoned and resumes afterwards. Chinese adds an exception for a class of abilities it calls life-and-death interaction-interference abilities: only their persistent part stops, and the instant part that already took effect stays in effect. The English files have no such exception.
- Second reading (D25): unclear; the project owner ruled on it (D30). English inferred in `en-inferred-important-details`, under drunkenness-and-poisoning.3.

**drunkenness-and-poisoning.4** · glossary term · could change play: unsure

- English: "or when a player is drunk or poisoned" (glossary.wiki)
- Chinese: "或使用能力的角色醉酒或中毒时" (glossary.wiki)
- In the definition of false info, English says the Storyteller may give it "when a player is drunk or poisoned". Chinese says when the character using the ability is drunk or poisoned.
- Ruling: 2026-12-12, the session under D52. Align: the Storyteller may give false information when the ability that gives it belongs to a drunk or poisoned character. / 对齐合并：当给出信息的能力属于醉酒或中毒的角色时，说书人可以给出错误信息。

### Madness

**madness.1** · rule · could change play: possibly

- English: "some players are instructed to not be mad about something" (states.wiki)
- Chinese: "（也就意味着他应该去努力说服其他玩家那件事情是假的）" (important-details.wiki)
- Chinese adds that being told not to be mad about something means the player should try to convince the others that the thing is false. English only says such a player is instructed not to be mad about it (not to try to convince the group it is true).

**madness.2** · rule · could change play: unsure

- English: "they should be mad about being a specific character or else they might be executed" (states.wiki)
- Chinese: "被洗脑的玩家如果没有表现出疯狂的行为，就会被处决" (important-details.wiki)
- In the same worked example, English says the player "might be executed" if not mad. This Chinese sentence says the player will be executed (later sentences of the Chinese example say the Storyteller may decide).

**madness.3** · rule · could change play: unsure

- English: "genuinely doing their best to convince the group (verbally) that they are the Sage" (states.wiki)
- Chinese: "正诚挚地尽最大可能来向其他玩家证明他是[[贤者]]" (important-details.wiki)
- English qualifies the convincing as verbal. Chinese has no such qualifier.

### Alignment, and changing alignment or character

**alignment-and-changing-alignment-or-character.1** · rule · could change play: possibly

- English: "If a player becomes a Minion or Demon character, they do not learn who the other evil players are." (abilities.wiki)
- Chinese: "也不会因为变成了恶魔角色而得知三个不在场的善良角色" (important-details.wiki)
- Both say a player who becomes a Minion or Demon mid-game does not learn the other evil players. Chinese adds that a player who becomes a Demon also does not learn three not-in-play good characters. English does not mention this.
- Ruling: 2026-12-12, the session under D52. Align: a player who becomes a Demon during the game learns no not-in-play characters; in English Demon info is first-night information, and a new Imp is shown only YOU ARE and the Imp token. / 对齐合并：游戏中途成为恶魔的玩家不会得知不在场的角色；英文中恶魔信息属于首个夜晚，新的小恶魔只会看到“你是”和小恶魔标记。

**alignment-and-changing-alignment-or-character.2** · only in english · could change play: possibly

- English: "This means when a character ability states "you win" or "you lose", they mean your entire team." (alignment.wiki)
- Chinese: absent
- English states that "you win" or "you lose" in an ability text refers to the player's whole team. The Chinese files say teams win and lose together but do not give this reading rule for ability text.

**alignment-and-changing-alignment-or-character.3** · only in english · could change play: unsure

- English: "Good players do not start knowing each other" (alignment.wiki)
- Chinese: absent
- English states that good players do not start knowing each other. The Chinese files do not state this.

### Character types

**character-types.1** · glossary term · could change play: possibly

- English: "A class of character—Townsfolk, Outsider, Minion, Demon, Traveller, or Fabled." (glossary.wiki)
- Chinese: "[[传奇角色]]或[[奇遇角色]]" (glossary.wiki)
- The Chinese definition of character type lists seven types: the six in English plus one more, 奇遇角色. That type is not defined or mentioned anywhere in the English files.
- Ruling: 2026-12-12, the session under D52. Align: the six types are the same in both; the extra Chinese type 奇遇角色 is in none of the three base scripts, so no Phase 1 outcome depends on it. / 对齐合并：两边的六种类型相同；中文多出的“奇遇角色”不在三个基础剧本中，第一阶段没有结果取决于它。

**character-types.2** · only in english · could change play: yes

- English: "If they are evil, they learn who the Demon is; they do not learn any additional evil characters or receive any bluffs." (character-types.wiki)
- Chinese: absent
- English states what an evil Traveller learns. The Chinese files say nothing about what a Traveller learns.

**character-types.3** · only in english · could change play: possibly

- English: "Their identity and ability are known to all players" (character-types.wiki)
- Chinese: absent
- English states that a Traveller's character and ability are public while their alignment is not. The Chinese files do not state this.

**character-types.4** · only in english · could change play: possibly

- English: "Only the Storyteller may be this character. No player will ever be a Fabled character." (character-types.wiki)
- Chinese: absent
- English gives rules for Fabled: no player is ever one, several may be in play at once, some may be introduced mid-game, and some may be added and removed at any time. The Chinese files only have the glossary line (neutral, chosen publicly by the Storyteller).

**character-types.5** · glossary term · could change play: unsure

- English: "A type of good character." (glossary.wiki)
- Chinese: "一种初始为善良阵营的角色类型。" (glossary.wiki)
- English defines Townsfolk as "a type of good character". Chinese defines it as a character type that starts in the good alignment.
- Ruling: 2026-12-12, the session under D52. Align: "good character" names the type, the Townsfolk, who start good; a Townsfolk whose alignment changes stays a Townsfolk in both. / 对齐合并：“善良角色”指的是类型，即初始为善良的镇民；阵营改变的镇民在两边都仍是镇民。

### How abilities work and when they stop working

**how-abilities-work-and-when-they-stop-working.1** · rule · could change play: possibly

- English: "The Storyteller should wake the Sage immediately, but forgets." (abilities.wiki)
- Chinese: "说书人可以按照最及时的顺序来结算角色死亡效果，但也能依照夜晚顺序表的顺序来执行效果" (important-details.wiki)
- For abilities that trigger on death, Chinese says the Storyteller may resolve them either at once or at the character's place on the night sheet, which it calls the latest moment. English describes resolving at once as what the Storyteller "should" do and the night sheet as a reminder so nothing is forgotten.
- Ruling: 2026-12-12, the owner, in chat. Follow Chinese: an ability that triggers on its character's death at night may be resolved at once or at that character's place in the night order, the latest moment; the choice is the Storyteller's, so the engine asks it each time. / 依照中文：在夜晚因角色死亡而触发的能力，可以立即结算，也可以在该角色的夜晚行动顺序位置（最晚时点）结算；由说书人选择，因此引擎每次都会询问。

**how-abilities-work-and-when-they-stop-working.2** · only in chinese · could change play: possibly

- English: absent
- Chinese: "但仍需注意，绝大部分获取信息的能力应该在所有会造成死亡的效果之后结算。" (important-details.wiki)
- Chinese says a first-night ability of a character created mid-game is resolved as soon as possible, but that most information abilities should be resolved after all effects that cause death. English only says such an ability "functions tonight".
- Second reading (D25): a conflict; the project owner ruled on it (D29). English inferred in `en-inferred-important-details`, under how-abilities-work-and-when-they-stop-working.2.

**how-abilities-work-and-when-they-stop-working.3** · only in chinese · could change play: yes

- English: absent
- Chinese: "角色能力与核心规则冲突时，以角色能力为准。" (important-details.wiki)
- Chinese states a precedence rule: when a character ability conflicts with the core rules, the ability wins. The English files do not state this rule.
- Second reading (D25): English inferred in `en-inferred-important-details`, under how-abilities-work-and-when-they-stop-working.3.

**how-abilities-work-and-when-they-stop-working.4** · only in chinese · could change play: yes

- English: absent
- Chinese: "如果规则书中没有提及 “你不能做某件事情”，那么你就可以做这件事情。" (important-details.wiki)
- Chinese states a general rule that anything the rulebook does not forbid is allowed, with a list of examples. The English files do not state this rule.
- Second reading (D25): English inferred in `en-inferred-important-details`, under how-abilities-work-and-when-they-stop-working.4.

**how-abilities-work-and-when-they-stop-working.5** · only in chinese · could change play: yes

- English: absent
- Chinese: "在夜晚选择“任意玩家”，意思就是可以选择自己或是选择已死亡的玩家" (important-details.wiki)
- Chinese states that choosing "any player" at night includes choosing yourself or a dead player. The English files give no general rule about who "any player" covers.
- Second reading (D25): English inferred in `en-inferred-important-details`, under how-abilities-work-and-when-they-stop-working.5.

**how-abilities-work-and-when-they-stop-working.6** · rule · could change play: unsure

- English: "follow the rules written in their character almanac" (abilities.wiki)
- Chinese: "这时就请查看角色详解中对应条目下的规则，或是在钟楼百科里进行搜索" (important-details.wiki)
- For conflicts between abilities, English points to the character almanac. Chinese points to the almanac or to a search of the Chinese wiki.
- Ruling: 2026-12-12, the session under D52. Align: both send the Storyteller to the character's own entry for conflicts between abilities; the added pointer to a wiki search sets no rule. / 对齐合并：两边都让说书人查看角色条目来处理能力之间的冲突；另外提到的百科搜索不构成规则。

### How the game ends and who wins

**how-the-game-ends-and-who-wins.1** · rule · could change play: yes

- English: "If the Demon dies, good wins." (rules-explanation.wiki)
- Chinese: "如果所有恶魔都死亡，善良阵营获胜。" (rules-explanation.wiki)
- English says good wins when the Demon dies. Chinese says good wins when all Demons are dead. The same difference repeats in rules-summary.wiki and in the goal sentence ("find and execute the Demon" against "所有恶魔").
- Ruling: 2026-12-12, the session under D52. Align: good wins when all Demons are dead, as the English Pit-Hag page also says ("all Demons must die for good to win"); with one Demon the two wordings are the same. / 对齐合并：所有恶魔都死亡时善良阵营获胜，英文麻脸巫婆页面也如此说明；只有一个恶魔时两种说法相同。

**how-the-game-ends-and-who-wins.2** · glossary term · could change play: yes

- English: "If the Demon dies, the good team wins." (glossary.wiki)
- Chinese: "如果所有的恶魔均已死亡，善良阵营获胜。" (glossary.wiki)
- The glossary entries for Demon, Good, Win and Lose all say "the Demon dies" in English and "all Demons are dead" in Chinese.
- Ruling: 2026-12-12, the session under D52. Align: good wins when all Demons are dead, as the English Pit-Hag page also says ("all Demons must die for good to win"); with one Demon the two wordings are the same. / 对齐合并：所有恶魔都死亡时善良阵营获胜，英文麻脸巫婆页面也如此说明；只有一个恶魔时两种说法相同。

**how-the-game-ends-and-who-wins.3** · glossary term · could change play: yes

- English: "In a game with multiple Demons, each alive Demon player counts as "the Demon"." (glossary.wiki)
- Chinese: "在一场有多个恶魔存在的游戏中，每名恶魔玩家存活与否都会被计入善良阵营获胜条件之中。" (glossary.wiki)
- The entry "Demon, The" (Chinese: 恶魔玩家) says different things. English: with several Demons, each living Demon player counts as "the Demon". Chinese: with several Demons, whether each Demon player is alive counts toward the good team's win condition.
- Ruling: 2026-12-12, the session under D52. Align: with several Demons every living Demon counts, and good wins only once none is alive, as ruled for .1. / 对齐合并：有多个恶魔时，每个存活的恶魔都计入，只有在没有恶魔存活时善良阵营才获胜，与 .1 的裁定一致。

**how-the-game-ends-and-who-wins.4** · only in chinese · could change play: yes

- English: absent
- Chinese: "无论游戏中恶魔出现的数量，他们是善良的还是邪恶的，善良阵营必须在所有恶魔都死亡时才能赢得游戏胜利。" (rules-summary.wiki)
- Chinese states that however many Demons there are and whether they are good or evil, good wins only when all of them are dead. The English files do not say how a good Demon or several Demons affect the win condition, beyond the glossary entry in the previous finding.
- Second reading (D25): English inferred in `en-inferred-rules-summary`, under how-the-game-ends-and-who-wins.4.

**how-the-game-ends-and-who-wins.5** · only in chinese · could change play: yes

- English: absent
- Chinese: "如果两个阵营同时达成胜利条件，善良阵营获胜。" (rules-summary.wiki)
- Chinese states that if both teams meet their win condition at the same time, good wins. The English files have no rule for a simultaneous win.
- Second reading (D25): English inferred in `en-inferred-rules-summary`, under how-the-game-ends-and-who-wins.5.

**how-the-game-ends-and-who-wins.6** · rule · could change play: unsure

- English: "Their goal is to reach a point where only two players are left alive (one of which is the demon)." (alignment.wiki)
- Chinese: "邪恶阵营在场上只剩下两名玩家存活时获胜。" (rules-summary.wiki)
- The English alignment page describes the evil goal as two players left alive, one of which is the Demon. Chinese (like the English glossary) states the evil win as two players left alive with no such condition, and settles the Demon-dead case with the simultaneous-win rule above.
- Ruling: 2026-12-12, the session under D52. Align: evil wins when two players are left alive; "one of which is the Demon" adds nothing, since if the Demon is dead good has already won (.1). / 对齐合并：仅剩两名玩家存活时邪恶阵营获胜；“其中一名是恶魔”不增加内容，因为恶魔若已死亡，善良阵营已经获胜（.1）。

**how-the-game-ends-and-who-wins.7** · glossary term · could change play: unsure

- English: "As long as three or more players are alive, the game continues." (glossary.wiki)
- Chinese: "有三人以上的玩家存活时，游戏就会持续进行。" (glossary.wiki)
- English says "three or more". Chinese says "三人以上", which can be read as including three or as more than three; elsewhere the same glossary writes "七人及以上" when it means seven or more.
- Ruling: 2026-12-12, the session under D52. Align: "three or more" (三人以上) includes three; evil wins only at exactly two alive, so with three alive the game goes on in both. / 对齐合并：“三人以上”包括三人；邪恶阵营只在仅剩两人存活时获胜，因此三人存活时两边的游戏都继续。

### Storyteller authority and general principles

**storyteller-authority-and-general-principles.1** · only in chinese · could change play: possibly

- English: absent
- Chinese: "定下你的规则，并在接下来的游戏中遵守它。" (important-details.wiki)
- Both languages give the Storyteller the final decision. Chinese adds that when unsure the Storyteller sets a ruling, keeps to it for the rest of the game, and tells the players how such details will be handled. The English files do not state this.
- Second reading (D25): English inferred in `en-inferred-important-details`, under storyteller-authority-and-general-principles.1.

### Other glossary definitions that differ

**other-glossary-definitions-that-differ.1** · glossary term · could change play: unsure

- English: "A player is always either drunk or sober, either poisoned or healthy, either alive or dead, and either mad or sane." (glossary.wiki)
- Chinese: "醉酒或清醒，中毒或健康，存活或死亡，善良或邪恶，疯狂或理智。" (glossary.wiki)
- The Chinese definition of state includes good or evil as one of the pairs. The English definition does not list alignment.

**other-glossary-definitions-that-differ.2** · glossary term · could change play: possibly

- English: "'''Info:'''  Information." (glossary.wiki)
- Chinese: "玩家从说书人处获得的内容，如（对游戏内事实的）陈述，手势，或角色标记。" (glossary.wiki)
- English defines info only as "Information". Chinese defines it as what a player receives from the Storyteller, such as a statement of an in-game fact, a gesture, or a character token.

**other-glossary-definitions-that-differ.3** · glossary term · could change play: unsure

- English: "About to die:" (glossary.wiki)
- Chinese: "即将被处决：" (glossary.wiki)
- The same definition is filed under different names: English calls the term "about to die", Chinese calls it "about to be executed".

### Glossary terms

Terms defined only in the English glossary:
- Team (the Chinese glossary has no separate entry; its sentence about "your team" appears inside the Chinese entry 阵营, which corresponds to Alignment)
Terms defined only in the Chinese glossary:
- none (all 80 Chinese entries correspond to an English entry; the English glossary has 81)
