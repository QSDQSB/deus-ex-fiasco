# Yes But Don't (YBD) / 可以但不要

A YBD is a Storyteller choice that the rules allow but that a good Storyteller does not make, because it spoils the game for the players: it decides the game on a technicality, or it tells a drunk or poisoned player for certain what they are. Both pinned Storyteller advice pages state the principle: "Just because you can do something doesn't mean you should" (en-wiki-storyteller-advice, Making Things Fun) and "有些事你可以做，但不意味着你应该去做" (zh-wiki-storyteller-advice, 让游戏内容妙趣横生, 11).

可以但不要：规则允许、但好的说书人不会做的选择，因为它会破坏玩家的体验：或靠技术细节决定胜负，或让醉酒或中毒的玩家确知自己的状态。

## How it maps to the code / 与代码的对应

D104 has the full policy.

- **Impossible, not discouraged.** The engine never offers a YBD choice in a prompt's options. An answer naming one is refused with `INVALID_INPUT`, no registration is asked for its sake (D65), and an outcome reachable only through a YBD choice is unreachable. Simulations (`apps/randsim`, simulated games) therefore never make one.
- **A house rule, never official.** Advice pages are `guidance` and justify no rule (D7). Each YBD is therefore an owner's ruling (or a session's call under D104), recorded as a decision and as a registry entry whose `source` is a `houseRule`. Each entry's `interactions` field names the official rule it narrows.
- **Narrows only.** A YBD removes options from a choice the rules leave open. It never removes the last option, and never changes an outcome the rules require.
- **Evidenced like any rule.** Each entry has independent fixtures that show the option absent and the answer refused.
- **Escape hatch.** A Storyteller who makes the choice anyway at the table records it as an override (D38). The trace and the ledger show it as an override.
- **Who adds one.** The owner can add any YBD, including on their own judgement of balance (D108). A session may record one itself (D51, after a subagent review) only if it passes one of these tests: (1) a pinned advice passage advises against that exact choice; (2) the choice would give a drunk or poisoned player information that no working holder of their ability could ever receive. Any other candidate goes to the owner.

## The catalogue / 清单

| # | Decision | Allowed by the rules | The engine instead | Registry entry | Test |
| --- | --- | --- | --- | --- | --- |
| 1 | D87 | When the Imp kills themself, treating the Recluse as a Minion and making a good Imp (zh-wiki-important-details; en-wiki-storyteller-advice warns against it) / 小恶魔自杀时把陌客当作爪牙，使其成为善良的小恶魔 | Only actual alive Minions are offered for ChooseNewImp; no Recluse registration is asked / 只提供真正存活的爪牙 | TB-IMP-SELF-KILL (interactions) | advice |
| 2 | D98 | Showing a drunk or poisoned Undertaker a token on a day with no execution / 无人被处决时给醉酒或中毒的送葬者看标记 | Woken and shown nothing, like a sober Undertaker / 与清醒者一样唤醒但不展示 | TB-UNDERTAKER-NOTHING-TO-LEARN | certain tell |
| 3 | D105 | The attacked Mayor's death redirected to a player whose death wins the game, e.g. the last evil player / 镇长被攻击时转移给死亡即决定胜负的玩家（如最后一名邪恶玩家） | Such a substitute is not offered / 不提供该替死者 | TB-MAYOR-YBD-NO-WINNING-SUBSTITUTE | advice |
| 4 | D106 | A drunk or poisoned Chef shown any number up to the player count / 醉酒或中毒的厨师得到不超过玩家数的任意数字 | Offered 0 to the most a working Chef could count at that table (2, 3 or 4) / 只提供正常厨师可能得到的数字 | TB-CHEF-YBD-POSSIBLE-NUMBER | certain tell |
| 5 | D108 | The Investigator, Librarian or Washerwoman shown themself as one of the two, e.g. "you or X is the Baron", which confirms X / 调查员、图书管理员或洗衣妇看到自己是两名玩家之一（如“你或 X 是男爵”），等于确认 X | The holder is never one of the two, marked or WRONG, drunk or sober; except the sober Washerwoman who is the only Townsfolk (TB-WASHERWOMAN-NEVER-NONE) / 持有者不会是两人之一；唯一镇民的清醒洗衣妇除外 | TB-INVESTIGATOR-YBD-NOT-IN-PAIR, TB-LIBRARIAN-YBD-NOT-IN-PAIR, TB-WASHERWOMAN-YBD-NOT-IN-PAIR | balance (owner) |
| 6 | D-rule-undertaker-never-shown-nothing | Showing a drunk or poisoned Undertaker nothing after a death by execution / 有人死于处决后不给醉酒或中毒的送葬者看任何标记 | Always shown a character token, any of the script (D84) / 总会展示一个角色标记（剧本中任一角色，D84） | TB-UNDERTAKER-DRUNK-AFTER-EXECUTION | certain tell |

D99 (the Drunk is never shown their own seat beside a character that is not a Townsfolk, TB-DRUNK-BELIEF-SCOPE) is superseded in scope by D108, which also forbids the holder's own seat beside a Townsfolk.

D107 was withdrawn: a drunk or poisoned Investigator or Librarian marked as themself sees nothing a working one could not, so it failed test (2).

`grep -rn YBD specs/ruleset-registry` lists the entries that are YBD by id. D87 and D98 predate the id convention and are found through this table.
