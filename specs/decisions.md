# Decisions

`architecture.md` is kept as it was written, as the v0.2 baseline. This file lists what has been decided since. Where the two differ, this file is current.

Each entry says what was decided and why. To change one, add a new entry that supersedes it; do not edit the old one away.

## 2026-12-11

**D1. The engine is written in Rust. / 引擎用 Rust 编写。**
The specification left the language open (§14). Rust was chosen over TypeScript and Python: exhaustive matching, ownership and `no_std` give by construction what the project's principles ask for (no silent default branch, state changed in one place, no I/O in the core). The accepted costs are more code per character and that a browser interface will need WebAssembly or generated types.

**D2. The workspace layout is `crates/` plus `apps/cli`. / 工作区布局为 `crates/` 加 `apps/cli`。**
Supersedes the illustrative `packages/` layout of §14. The crates and what each may depend on are listed in `CLAUDE.md`. `crates/runtime` is the Runtime API box of the §3 diagram.

**D3. A separate agent may promote a rule to `VERIFIED_AGAINST_CASES`. / 可由另一个智能体将规则提升为 `VERIFIED_AGAINST_CASES`。**
The specification asks for human review before release (§12) but does not say who verifies a rule. Promotion may be done by a human or by the `rule-reviewer` agent, never by whoever implemented the rule or wrote its fixtures. The entry records who reviewed it, and the ledger shows it, so a release decision can tell agent-reviewed rules from human-reviewed ones.

**D4. A forced Storyteller choice is still a pending decision. / 说书人只有一个合法选项时，仍是待决决定。**
When a rule gives the Storyteller a choice and only one option is legal, the engine still stops and asks. Behaviour stays uniform, and the Storyteller has to carry the choice out at the table anyway.

**D5. Corrections and overrides are designed first thing in M1. / 更正与覆盖在 M1 一开始设计。**
Until then a game the engine cannot continue has no way forward. The design should come from real stuck cases, alongside the first real characters.

**D6. The official sources are pages of the official wiki, pinned by revision. / 官方来源是官方百科的页面，按修订版本固定。**
The wiki refuses ordinary page requests but serves its MediaWiki API to a client that identifies itself, and every page revision has a permanent id. A source is pinned by page, revision id and content hash, and the text of the pinned revision is committed under `specs/sources/` so that every reader, including agents with no network access, reads exactly the same words.
The wiki declares no content licence, so that text is all rights reserved. This repository is private. Making it public would publish the committed text and needs this decision revisited first.

**D7. What is pinned, and with what authority. / 固定哪些来源，各自的权威等级。**
Character pages of the three base scripts, the core rules and glossary, and each script's night order are `official`: rules cite them. Storyteller advice is pinned as `guidance`: it is context for later decision assistance and can never justify a rule.

**D8. Each ruleset has a vocabulary file. / 每个规则集有一个词汇文件。**
The types a fixture is written in (events, prompts, answers, setup, outcome, view) live in one file per script with no logic. It is the only part of a ruleset a fixture author may read, which lets fixtures use the real names without their author seeing how a rule is implemented.
(Changed by D46: one vocabulary file per character.)

**D9. The community projects are surveyed, not adopted. / 社区项目只做调研，不采用。**
Supersedes the executable comparison of M0 (§13). They are in other languages; they are read for modelling ideas, known hard interactions and cases worth checking against the official source. None of them is a source for a rule.

**D10. The specification's count of 75 characters is left as written. / 规格书中 75 个角色的数字保留原文。**
It is to be checked against the pinned sources. Nothing in the code or the other documents states a count.

**D11. The Rust toolchain tracks stable. / Rust 工具链跟随 stable。**
No exact version is pinned. A new compiler release may add a lint that fails the build until it is fixed.

**D12. `.claude/settings.json` pre-approves the project's own commands. / `.claude/settings.json` 预先批准项目自身的命令。**
`scripts/check` and the `cargo` build, test, lint, format, ledger and play commands run without a permission prompt. Nothing else is pre-approved.

**D13. Release needs targeted human review of agent-verified rules. / 发布前需由人有针对性地审查经智能体验证的规则。**
Refines D3 for Phase 1 acceptance (§12). A human reviews every rule that involves an interaction between characters, every unresolved ruling and house rule, and a sample of the remaining rules. Agent review stands for simple single-character rules outside the sample.

**D14. The first M1 slice is the first three stress-test groups. / M1 第一个切片是前三组压力测试。**
Of the table in §6: Poisoner, Empath, Drunk; Spy, Recluse; Virgin, Scarlet Woman. That exercises scheduling, malfunction, perceived identity, contextual registration and triggered consequences before anything is generalised.

**D15. English rules are pinned from the wiki text and from the script tool's data. / 英文规则取自百科正文和剧本工具的数据。**
Refines D6. The official script tool (`script.bloodontheclocktower.com`) ships data files for every character: its id, ability line and night reminders, the jinxes and the night sheet. They are pinned as a second `official` source, for ids, ability lines, night order and jinxes; the wiki remains the source of the full rule text. The tool is an application without revision ids, so it is pinned by retrieval date and content hash, with the extracted data committed like the wiki text. No icons or artwork are taken. Nothing is pinned from the shop site `bloodontheclocktower.com`.
(Changed by D49: the character icons are kept for the owner's own pages.)

**D16. Chinese rules are cited from 钟楼百科, and ran.dogyupi.com is pinned as a cross-check. / 中文规则引用钟楼百科，ran.dogyupi.com 作为交叉核对固定。**
Extends D6 and D7, which named only the English wiki. 钟楼百科 (`clocktower-wiki.gstonegames.com`) describes itself as the official Chinese reference site, run by 集石. It is a MediaWiki and is pinned by revision in the same way, as `official`. 鱼皮血染钟楼助手 (`ran.dogyupi.com`) describes itself as an unofficial tool whose character text is compiled from 钟楼百科, with the original page prevailing. It is where the Chinese version of a character or script is looked up, and its text is pinned as `crosscheck`: compared with 钟楼百科, any difference recorded, and never cited by a rule.
Neither site declares a licence, so the caveat of D6 about a private repository covers their text too.

**D17. A difference between the Chinese and the English text is a conflict for the project owner. / 中英文本的差异是交给项目所有者的冲突。**
It should not happen. When it does, neither language wins by default and nobody picks the more plausible reading. The rule is recorded as `UNRESOLVED_RULING` naming both passages, so the engine asks the Storyteller in the meantime, and the conflict is raised with the project owner at once. The owner's ruling is recorded on the entry.
A difference between ran.dogyupi.com and 钟楼百科 is recorded and reported in the same way; the cited text is 钟楼百科.

**D18. Phase 1 stays the three base scripts, in both languages. / 第一阶段仍是三个基础剧本，中英双语。**
Trouble Brewing, Bad Moon Rising and Sects & Violets, as in the specification. Chinese text is pinned for those characters only. The Chinese-original sets (华灯初上, 山雨欲来), the other character sets and community homebrew listed on the Chinese sites are out of scope until a later phase is decided.

**D19. The hosts the cloud environment allows. / 云环境允许访问的主机。**
`wiki.bloodontheclocktower.com`, `script.bloodontheclocktower.com`, `bloodontheclocktower.com` and `www.bloodontheclocktower.com` for English; `clocktower-wiki.gstonegames.com` and `ran.dogyupi.com` for Chinese. Both wikis are read through their MediaWiki API by a client that identifies itself.

**D20. What is pinned. / 固定了哪些来源。**
The list is `specs/ruleset-registry/pin-plan.yaml`, and `cargo pin` pins exactly that: 240 sources on 2026-12-11 (241 since D30).
- The script tool's character data, jinxes and night order.
- From the English wiki: the 72 character pages, Rules Explanation, Setup, Abilities, States, Alignment, Character Types, Glossary, the three script pages, and Storyteller Advice as guidance.
- From 钟楼百科: the same 72 characters, 规则概要, 重要细节, 术语汇总, 规则解释, 夜晚行动顺序一览, 相克规则, the three script pages, and 给说书人的建议 as guidance.
- From ran.dogyupi.com: its 72 character pages, as cross-check copies.

Which characters belong to a script is read from the script tool's data, not from a wiki category. Travellers are left out, as the specification excludes them. So is "Qutler", a page created on 1 April 2026 in the English wiki's Trouble Brewing category that the script tool's data does not contain.

**D21. The three base scripts have 72 characters. / 三个基础剧本共有 72 个角色。**
Closes D10. The script tool's data gives 22 for Trouble Brewing, 25 for Bad Moon Rising and 25 for Sects & Violets, Travellers aside, and both wikis have a page for each. The specification's 75 (§2 and §12) is superseded.

**D22. A rule cites its English passage, and its Chinese passage once the two have been compared. / 规则引用英文段落，比对之后再引用中文段落。**
`source` must be an official English text or a house rule. `sourceZh` is added when someone has compared the Chinese passage with the English one, and must be an official Chinese text. The build refuses either in the wrong language, and the ledger shows which rules are still `en only`.

**D23. Every English and Chinese pair is compared right after pinning. / 每对中英文本在固定后立即比对。**
Before any rule is registered, an agent compares each character and rules page in the two languages, and each ran.dogyupi.com copy with 钟楼百科, and reports candidate differences in `specs/ruleset-registry/language-differences.md`. The agent flags and decides nothing; each difference is a conflict for the project owner under D17.

**D24. How the text is fetched and kept. / 文本如何获取和保存。**
`cargo pin` (`apps/pin`) fetches every source in the plan at its current version, checks it, and only then replaces `specs/sources/` and writes `sources.yaml`; a moved pin shows up as a diff to read. A wiki page is kept as the wikitext of its revision, checked against the hash the wiki gives. The helper site's pages are kept as their visible text. The night order is decoded from the script tool's application bundle, which carries it embedded. The title of a character's 钟楼百科 page comes from the helper site's link and is accepted only if that page names the character in English. The build recomputes the hash of every committed text, so an edited source fails it. `cargo pin` uses the network and is not among the pre-approved commands of D12.

**D25. Where the English text is silent, the rule cites English inferred from the Chinese passage. / 英文未提及之处，规则引用从中文段落推断的英文。**
Refines D22. The comparison of D23 found 347 candidate differences; in 170 of them only 钟楼百科 says anything, mostly in its rule-detail and reminder-token sections. The rules keep one English version all the same. Each such finding was checked again by a subagent against both pages, and where the Chinese passage is sound and nothing in the English contradicts it, the subagent wrote an English rendering of exactly that passage. The renderings are committed under `specs/sources/en-inferred/`, one file per Chinese page, each quoting its Chinese passage exactly and labelled as inferred, not official. `cargo pin inferred` checks every quote and the hash of the Chinese text each file was read from, and records the files in `sources.yaml` with authority `inferred` and the Chinese source they come from (`inferredFrom`). A rule may cite an inferred passage as `source` only together with the Chinese passage it renders as `sourceZh`; the build refuses anything else, and the ledger shows such a rule as `zh (en inferred)`. Every rule cites English, so a rule resting on Chinese text alone is refused. A finding the second reading judged a conflict or unclear gets no English; it is brought to the owner under D17. If a Chinese page is pinned again at another revision, the English inferred from it is inferred again before `cargo pin` accepts it.
(The owner first ruled that the Chinese text could justify a rule alone, then replaced that ruling with this one on the same day.)

**D26. The night order follows 钟楼百科. / 夜晚行动顺序以钟楼百科为准。**
An owner's ruling on a conflict under D17. On other nights the script tool and the 钟楼百科 page 夜晚行动顺序一览 order six characters differently: Butler and Undertaker in Trouble Brewing, Courtier, Innkeeper and Professor in Bad Moon Rising, Pit-Hag in Sects & Violets. The Chinese page says it moved them on purpose. The engine uses the Chinese page's recommended order, and rules about night order cite `zh-wiki-night-order`. The first night is the same in both.

**D27. Two-sided differences are ruled on per character, when its rules are registered. / 双方都有文本的差异，在登记各角色规则时逐个裁定。**
The 165 findings of `language-differences.md` that quote both texts, 30 of them about an ability line, are brought to the project owner character by character as that character's rules are written, starting with the first M1 slice (D14). Nothing is ruled on before it is needed.
(Changed by D44: findings are queued ahead of the work.)

**D28. Talking at night follows 钟楼百科. / 夜间交谈以钟楼百科为准。**
An owner's ruling on a conflict under D17 (finding `phases-of-a-day-and-a-night.1`). The Chinese rules summary says players may still talk at night but the Storyteller should forbid any talk about that night; the English rules say "You may say whatever you want at any time." The Chinese text applies. Rules about it cite the passage in `zh-wiki-rules-summary` and the English inferred from it, which is marked as following this ruling. The engine cannot observe talk, so any consequence reaches it as an adjudication.

**D29. Information is resolved after the effects that cause death, as 钟楼百科 says. / 按钟楼百科，信息在致死效果之后结算。**
An owner's ruling on a conflict under D17 (finding `how-abilities-work-and-when-they-stop-working.2`). The Chinese 重要细节 page says most information abilities should be resolved after every effect that causes death; the English glossary says a "start knowing" character created mid-game gains its knowledge at the moment it is created. The Chinese text applies. Rules about it cite the passage in `zh-wiki-important-details` and the English inferred from it, marked as following this ruling. "Most" leaves exceptions; each is a rule of its own with its own source.

**D30. The 互动干扰 page is pinned. / 固定“互动干扰”页面。**
The 重要细节 page makes an exception for "生死类互动干扰能力" and refers to the page 互动干扰 for what that is; no pinned page defined it (finding `drunkenness-and-poisoning.3`). The owner added that page to the pin plan as `zh-wiki-interference`, which makes 241 pinned sources. Its English, where the English text lacks it, is inferred as under D25.

**D31. The final product is bilingual, held to the same logic as the rules. / 最终产品中英双语，遵循与规则相同的逻辑。**
An owner's decision. Every text the product shows the Storyteller (prompts, decisions, diagnostics, the ledger, any interface, the dashboard of D32) exists in English and in Chinese from the start, in a catalogue keyed by id; neither language is primary and neither is a translation to be added later. The build fails if an entry lacks either language. Each new or changed pair is compared by a Sonnet or Opus subagent before it is committed, and a difference in meaning is raised with the owner like a conflict under D17. The text of the rules themselves stays governed by D17, D22 and D25.

**D32. Progress is tracked on a dashboard generated from the repository. / 项目进度由仓库生成的看板跟踪。**
An owner's decision. A bilingual page shows the milestones, the ledger, the open decision points and the language findings still to be ruled on. `cargo dashboard` generates it from the files that are the record (this file, the registry and ledger, `language-differences.md` and `specs/tracker.yaml`), and it is published as a private Claude artifact after each change; it is never edited by hand. The owner may answer an open decision in chat or on the dashboard. An answer given on the dashboard is stored by the artifact until it is recorded here or on the registry entry, after which the dashboard is regenerated, so the page and the repository say the same. The dashboard quotes no pinned source text (D6, D16); it links to the passage in the repository instead.
(Changed by D48: language differences are ruled in a window on the dashboard.)

**D33. Every decision has an English and a Chinese title. / 每条决定都有中英文标题。**
An owner's decision, for D32. The body of an entry stays in English. The titles of D1 to D30 were added on 2026-12-11.

**D34. A wrong entry is repaired by replay when that is safe, otherwise forward. / 录入有误时，能安全重放就重放，否则向前修正。**
An owner's ruling on question OV-1 of the overrides design (D5). A correction names an accepted input and its replacement. If replaying from that input would change nothing already told to a player or announced, the engine replays, and the history replaced is kept, marked superseded, never deleted. If something already told would change, the engine refuses to replay, lists what would change, and the Storyteller repairs forward with overrides (D35). Undoing the last input is the same correction.
(Superseded by D40 on the same day.)

**D35. Past a gap the Storyteller continues with overrides, and as a last resort a free edit. / 规则空缺处，说书人以覆盖继续，最后手段为自由修改。**
An owner's ruling on question OV-2. When no registered rule covers the situation, the Storyteller chooses from a closed set of override events: a death, a revival, poisoning or ending it, a change of character or alignment, a registration, information given, skipping a step. As a last resort the Storyteller may edit the state freely. Every override and every free edit needs a reason, and the log and the ledger show it as such, never as a rule's outcome; a free edit is marked separately from the closed set, so the gaps it covers can be registered as rules.

**D36. A deterministic outcome the rules require is not overridden at the table, for now. / 规则要求的确定结果暂不在牌桌上覆盖。**
An owner's ruling on question OV-3: deterministic outcomes are based on the rules first. The overrides of D35 serve gaps, and the correction of D34 serves wrong entries; neither is a way to replace an outcome a registered rule requires. A Storyteller who disagrees with such an outcome records the disagreement as a house rule. To be revisited if real games show the need.
(Superseded by D38 on the same day.)

**D37. A free edit changes only what the grimoire shows. / 自由修改只改变魔典所显示的内容。**
An owner's ruling on question OV-5. The free edit of D35 may change each player's character, alignment, life or death, and reminders, and nothing else. The engine's internal bookkeeping is out of its reach, so a recorded edit means the same thing after the code changes and replay stays deterministic.

**D38. The Storyteller may explicitly override any status in the grimoire, and the log says so. / 说书人可以明确地手动覆盖魔典中的任何状态，日志如实记录。**
An owner's ruling that supersedes D36 and answers OV-3 and OV-4. The engine applies the rules first and never overrides anything by itself. The Storyteller may, at any point and only by an explicit act, change a status the grimoire shows (D37: a player's character, alignment, life or death, reminders), including one a rule required. The change takes effect in the actual state of the game, not only in what is displayed. The log records an entry saying that at this point a manual override was made and what happened: each status changed, from what to what, and the reason (D35); the trace and the ledger name any rule whose outcome it replaced. In the engine such an event cites the accepted manual override in place of a rule, and an event that cites neither is still refused.

**D39. The dashboard follows the design language of the owner's website. / 看板遵循所有者网站的设计语言。**
An owner's decision. The dashboard of D32 takes its look from `_plan/DESIGN-LANGUAGE.md` in the owner's repository `qsdqsb.github.io`, and from the tokens of that site's command centre: a near-black ground (a warm paper ground in the light theme), three inks and a line, brass as the one accent and no block of colour; Playfair Display bold titles, Barlow for the interface, Didot for figures, Songti or Noto Serif SC for Chinese beside a serif; 10 px corners on cards and controls, 6 px on small marks, one short shadow; a brass hairline for what is chosen and a brass ring for focus. Its clock face is the dashboard's one signature. Whether the Storyteller's own interface, in a later phase, follows the same language is left until that interface is designed.

**D40. The grimoire keeps one strictly ordered timeline, and the Storyteller can branch from any point in it. / 魔典遵循严格有序的时间线，说书人可以从其中任一时刻分支。**
An owner's ruling that supersedes D34 and answers OV-1 again. Everything that happens in a game is one timeline of events in strict order. The Storyteller can go back to any point in that history and continue from there: the new branch shares every entry up to that point, and what came after it on the old branch is kept, marked as left, never deleted or rewritten. A wrong entry is repaired this way, and so is an undo. What the engine does about information that was already told to players on the branch that was left is still open.

**D41. The roadmap runs to a bilingual Storyteller interface. / 路线图的终点是双语说书人界面。**
An owner's decision. The finish line is a bilingual interface for running a live game, built on the Phase 1 engine. Phase 2, the advice of Phase 3 and Phase 4 are listed and not planned. The stages and their exits are in `specs/roadmap.yaml`; the design is `specs/designs/2026-12-11-coordination.md`.

**D42. The repository decides what a session works on next. / 由仓库决定会话下一步做什么。**
An owner's decision. The project runs only when the owner opens a session; nothing is scheduled. `cargo next` lists the work that is ready and the role that may do it, read from the repository; a session chooses among it in roadmap order, as `/next` describes. The choosing step is kept apart so that a lead agent can take it over later if the owner wants. The calls of that design (a rule's row is its file; the roles kept apart by the pipeline's order and by review only after a merge; kernel items done by the session itself) are listed in it. (Changed by D51: design questions are settled by the session after a subagent review.)

**D43. One pull request per session, continued while it is open. / 每个会话一个拉取请求，未关闭时继续沿用。**
An owner's decision. A pull request exists for version control and for parallel work, not for each change. A session pushes to the open pull request of an earlier session if there is one, and otherwise opens one. Merging stays the owner's.

**D44. Language findings are queued ahead of the work. / 语言差异提前排队等待裁定。**
An owner's decision that changes D27. The unruled findings of the current stage and of the next three characters in roadmap order are put on the dashboard and asked as multiple choice, so that work does not stop for a ruling. A ruling is recorded on its finding, as D17 asks; it becomes a numbered decision only when it sets a rule beyond that finding. "The next three characters" are the next three, in roadmap order after the current stage, that still have unruled findings (a session's reading under D51, 2026-12-12).

**D45. After the first slice, characters are batched by mechanism across the three scripts. / 第一个切片之后，角色按机制跨三个剧本分批。**
An owner's decision. The stress-test groups of `architecture.md` §6 come first; the batch list is in `specs/roadmap.yaml`.

**D46. Vocabulary is one file per character. / 词汇按角色各成一个文件。**
An owner's decision that refines D8. A script's vocabulary is one file per character, with its shared types in one more file, all re-exported by the script's `vocabulary.rs`, so that parallel work on two characters does not collide. A fixture author may read every vocabulary file.

**D47. A stage exit the repository cannot show is judged by the session. / 仓库无法体现的阶段出口由会话判断。**
An owner's decision. Exits that can be read from the repository are computed. The session judges the others, gives its reasons in the pull request and marks the stage done there; the owner's merge confirms it.

**D48. Language differences are ruled in a window on the dashboard, showing both passages. / 语言差异在看板的窗口中裁定，并列显示两种语言的段落。**
An owner's decision that changes D32. The dashboard, which only the owner can open and which is never shared, shows each queued language finding with the short excerpts its entry in `language-differences.md` already holds (English and Chinese side by side), what differs in plain words in both languages, and whether it could change play. A finding found in both languages offers four choices: follow English, follow Chinese, align (both apply, combined into one rule), or leave open (the engine asks the Storyteller, an `UNRESOLVED_RULING`). A finding found in only one language offers: adopt it, do not adopt it, or leave open. Each choice may carry a note. The next session records the choice as the finding's `- Ruling:` line (D17, D44). No whole page is shown, and the excerpts stay inside the owner's page.
(Changed by D50: "leave open" is not a ruling.)

**D49. The character icons are kept for the owner's own pages. / 角色图标留作所有者自己的页面使用。**
An owner's decision that changes D15's "No icons or artwork are taken". The full-size icons of the 72 characters of the three base scripts are taken from ran.dogyupi.com and kept in `assets/icons/`, outside the pinned sources that `cargo pin` rewrites, with the URL and hash of each in `MANIFEST.yaml`. Like the pinned text, they are a reason the repository stays private (D6). They are the game publisher's artwork, served by an unofficial tool, so they are for display on pages only the owner sees (the dashboard, and the Storyteller interface run on the owner's own machine). They are never published, shared or shipped. They are not a source for any rule.

**D50. "Leave open" means not yet: the difference stays in the owner's queue. / “暂不裁定”表示尚未决定：该差异留在所有者的待办中。**
An owner's decision that changes D48. Of the choices in the language-difference window, "leave open" is not a ruling: nothing is recorded as the finding's `- Ruling:` line, the finding stays in the owner's queue, and its character waits at "findings ruled" until the owner picks a reading. A note given with it is kept on the finding as an `- Owner note:` line, which does not count as a ruling. A rule is registered as `UNRESOLVED_RULING` only when the owner chooses that the engine should ask the Storyteller, which the window does not offer.

**D51. A session settles design questions itself after a subagent review, and asks the owner only on real doubt or conflict. / 会话经子智能体复核后自行决定设计问题，只在确实没有把握或存在冲突时才问所有者。**
An owner's decision that narrows D42 and the coordination design, which sent design questions to the owner. A session first has a subagent review its proposed answer, then decides and records the call where it belongs (the ledger, the pull request, or a decision here). It asks the owner, as multiple choice, only when it is still very unsure after that review, or when there is an actual conflict: two sources or two recorded decisions disagree, or the pinned text does not settle a rule. Rulings on language differences (D17, D48) and the tracker's open questions stay the owner's.

**D52. The work is decomposing the game into its concepts; wording differences between the two languages are settled by the session. / 工作重点是把游戏分解为概念；两种语言之间的措辞差异由会话自行裁定。**
An owner's decision, given in chat on 2026-12-12 after a session asked about findings whose readings made no difference in play. In the owner's words: the project's philosophy is simplicity and rigor, so where the options give the same result, take the consistent or the simpler one; the questions had become "too much of a word game"; the point is to decompose, and spending time on hundreds of English and Chinese inconsistencies has a low return. So:
- Rigor goes into keeping the game's concepts distinct. Being on the block, an execution and a death are three concepts. The Virgin's ability causes an execution; that an execution normally causes death is the logic of the general rules, not part of the Virgin.
- A language finding matters only if its two readings put a different concept or a different mechanical outcome into the rules. Wording that says the same thing, or that only states what normally follows under the general rules, does not. The session rules such a finding itself, as Align or as the reading consistent with earlier rulings, after a subagent check, with a `- Ruling:` line saying it is the session's under D52. The owner may overturn any of them.
- Only a finding whose readings differ in concept or outcome goes to the owner; D48 and D50 apply to those.
- Wherever the options give the same result, in design as in rulings, the session takes the consistent or simpler one without asking.
This narrows D44 and D48.

**D53. A branch is a log entry, and returns only to a point where the game rested. / 分支是一条日志条目，且只能回到游戏停驻过的时点。**
A session's design call under D51, reviewed by a subagent, building D40. The log stays one append-only list of every entry ever made; a `branch` entry records the return, and each entry's parent is the entry before it, or for a branch the entry it returns to. The active branch is the path from the last entry back; everything else is left and can be returned to. The state version stays the length of the log, so a branch makes earlier inputs stale, and decision ids never repeat, so a decision left behind cannot be answered. A branch may return only to a point where the game rested, an entry followed by an input or a branch: a point inside an automatic resolution was never a state the game waited in, and from any such point resolution would reach the same resting point anyway. An event's cause must lie on the active branch. Replay re-executes acts (inputs and branches) in log order, the path a manual override will also take. `execution-semantics.md` has the details.

**D54. A manual override is a log entry that withdraws what was pending and commits events citing it. / 手动覆盖是一条日志条目，撤回待定的决定，并提交引用它的事件。**
A session's design call under D51, reviewed by a subagent, building D35, D37 and D38. The Storyteller's override carries a state version, a reason, the rules it replaced, and a change in the ruleset's own words; the ruleset turns the change into events, told where the game stands so that D35's closed set can be limited to a gap. The kernel logs an `override` entry, withdraws every pending decision (each was asked of the state before the change), commits the events caused by the override and citing no rule, and resolves again from the changed state. An event must cite a rule or a manual override; an override that changes nothing is refused. It is a third kind of act, replayed like an input and a branch, and a branch can undo it. The ledger's count of overrides and the Blood on the Clocktower vocabulary of changes come with the first slice. `execution-semantics.md` has the details.

**D55. Player state is the ruleset's own state, built with the first slice, not a kernel item. / 玩家状态是规则集自己的状态，随第一个切片构建，不是内核项。**
A session's design call under D51, reviewed by a subagent, and a stage judgement under D47 that the owner's merge confirms. The `Ruleset` trait already leaves `State` to each ruleset, and the kernel needs nothing more from it; CLAUDE.md ("Grow from tested cases"), `execution-semantics.md` ("Not designed yet") and the domain crate's doc comment all say the types of player state, abilities and effects come out of the vertical slice. So player state is built in `crates/rulesets/src/tb` with the M1b characters, growing only as a tested character needs it, with actual, perceived and registered character, actual and registered alignment, and dead and apparently dead kept as separate types. The Trouble Brewing vocabulary of changes (D54) lands in the same work. Shared state types move out of `tb` only when a second script needs them (D45). The `player-state` item leaves M1a, whose exit (kernel tests for each item, and `execution-semantics.md` updated) is met by branching and manual override, so M1a is done; M1b's deliverables name player state.

**D56. The Townsfolk the Drunk thinks they are is never another player's character. / 酒鬼以为自己是的镇民，不会同时是其他玩家的角色。**
An owner's ruling, given in chat on 2026-12-12, on a gap the sources leave: the Drunk pages say only that a Townsfolk token is added in the Drunk's place, and nothing says a character can be in play at most once. In the owner's words, it is not forbidden by the rules, but we should not let it happen. So the engine refuses a setup in which the Drunk's Townsfolk is also another player's actual character. Recorded as a house rule on TB-DRUNK-TOWNSFOLK-ALSO-IN-PLAY, never presented as official.

**D57. The Empath's number follows the night order and stands as shown. / 共情者的数字遵循夜晚顺序，给出后即成立。**
An owner's ruling, given in chat on 2026-12-12, on a gap the sources leave: both texts say the Empath's information is accurate "at dawn, not at dusk", but the Empath acts before dawn, and neither says what holds when something later that night changes the count. In the owner's words, it does not matter: it strictly follows the night order. The number is resolved at the Empath's place in the night order, and a later death, resurrection or change of alignment or registration that night does not revise it. Recorded as a house rule on TB-EMPATH-CHANGE-AFTER-WAKING.

**D58. Work runs in parallel sessions, led by one coordinating session. / 工作由多个并行会话进行，由一个协调会话主导。**
An owner's decision, given in chat on 2026-12-12 when asked how work should keep moving until the main characters and logic are done; it was chosen over a single looping session and over one round per request. One session coordinates: it alone writes `decisions.md`, `tracker.yaml`, `roadmap.yaml` and the `- Ruling:` and `- Owner note:` lines, triages findings and asks the owner. It hands work to worker sessions, each doing one role on rows no other worker touches, in its own worktree, with its own pull request; the three roles stay in different sessions, and review is still offered only on code merged into `main`. When workers finish and the owner merges, the coordinator starts the next batch. This changes the coordination design's "one pull request per session, few pull requests" (each worker session has its own) and its non-goal of no unattended run, as far as worker sessions go on working without the owner between merges. Merging stays the owner's.

**D59. A row can be implemented as soon as some of its rules have fixtures. / 只要部分规则已有用例，该行即可进入实现。**
A session's design call under D51. `cargo next` offered implementation only once every rule of a row had an independent fixture, but the fixture authors of the Poisoner, Empath, Drunk and Spy could not write the rest: the vocabulary had no words for dawn, day or a death, and adding vocabulary is the implementer's step. Each step waited on the other. So a row whose rules are registered and partly covered by fixtures now gets an implementer item for the covered rules and the vocabulary the others need, alongside its fixture item. The roles stay apart: each rule still gets its fixture before its implementation, and the implementer writes no fixture. Under D58 the two items of one row go to different sessions, which share no file (fixtures against code). The item lasts only while a covered rule is unimplemented, so an implementer takes the vocabulary of the uncovered rules in the same piece of work.

**D60. A Trouble Brewing prototype comes before the other scripts. / 暗流涌动原型先于其他剧本。**
An owner's direction, given in chat on 2026-12-12: the aim is a workable prototype, at least for Trouble Brewing, that wraps up Phase 1 in some sense, today. So a stage M1c follows M1b in `specs/roadmap.yaml`, holding every other Trouble Brewing character and the general-rules topics a full game needs, moved out of M2 and M3. Its exit is a Trouble Brewing game run from setup to a win with `cargo play tb`, where every rule is either implemented with passing independent fixtures or registered so that the engine stops and asks the Storyteller; review may follow. Nothing of the evidence policy is relaxed: an unreviewed rule shows as `IMPLEMENTED_UNVERIFIED` on the ledger, and a rule not yet implemented stops the game honestly instead of guessing. M2 keeps its batches by mechanism for the other two scripts.

**D61. Clockwise is the order of increasing seat number. / 顺时针即座位号递增的方向。**
A session's design call under D52: the sources need a direction (the Empath's and Chef's neighbours, the order of a vote) but fix none, and it is a convention of how the Storyteller enters the table, not a rule. The next seat clockwise from a player is the one with the next higher `seat`, and the last seat is followed by the first. Every fixture so far assumes this.

**D62. An Imp who kills themself while no Minion is alive simply dies. / 没有存活爪牙时自杀的小恶魔直接死亡。**
An owner's ruling, given in chat on 2026-12-12 as a multiple-choice answer, on a gap the pinned sources leave: both texts say only that "an alive Minion becomes the Imp". With no alive Minion, nobody becomes the Imp, the Demon is dead, and the general rules of how the game ends apply. Recorded as a house rule on TB-IMP-SELF-KILL-NO-MINION.

**D63. A drunk or poisoned Investigator may be told that no Minions are in play. / 醉酒或中毒的调查员可能得知没有爪牙在场。**
An owner's ruling, given in chat on 2026-12-12 as a multiple-choice answer, on a gap the pinned sources leave: the Investigator's pages say nothing of it. The ruling on investigator.1 made "no Minions in play" an answer the Investigator can get, and a drunk Librarian may be shown "0" (librarian.3); so any answer an Investigator could get is allowed as false information. Recorded as a house rule on TB-INVESTIGATOR-MALFUNCTION-ZERO.

**D64. The Recluse registers only as itself, a Minion or a Demon. / 陌客只会被当作自己、爪牙或恶魔。**
An owner's ruling, given in chat on 2026-12-12 as a multiple-choice answer, on a gap the pinned sources leave: both ability lines name only "a Minion or Demon", while a summary bullet in both languages says "an Outsider, Minion, or Demon" without naming the Outsider. Following the ability line, the Outsider of the summary is the Recluse itself; the Recluse never registers as another Outsider. Recorded as a house rule on TB-RECLUSE-REGISTERS-MINION-OR-DEMON.

**D65. Registration is asked only when an ability's outcome depends on it. / 只有当能力的结果取决于登记时才询问登记。**
An owner's ruling, given in chat on 2026-12-12 as a multiple-choice answer, on a gap the pinned sources leave: the Spy and Recluse register falsely to abilities that "detect or affect" players, and the texts do not say whether an ability whose effect is the same on every player (the Poisoner's) counts. It does not: the Storyteller is asked how the Spy or Recluse registers only when the outcome of the ability depends on alignment or character. Recorded as a house rule on the Spy's and Recluse's registration rules.

**D66. A Poisoner who chooses themself is poisoned until dusk. / 选择自己的投毒者中毒直到黄昏。**
An owner's ruling, given in chat on 2026-12-12 as a multiple-choice answer, on a gap the pinned sources leave: "any player" includes the Poisoner, and a poisoned Poisoner loses the ability whose poison would then end, so the texts go round in a circle. The Poisoner is poisoned until dusk like any other target; losing the ability does not undo that poisoning, by the order of D68. Recorded as a house rule on the Poisoner's rules.

**D67. An Empath whose only alive neighbour is one player counts that player once. / 共情者两侧最近的存活玩家为同一人时，只计算一次。**
An owner's ruling, given in chat on 2026-12-12 as a multiple-choice answer, on a gap the pinned sources leave: with only one other player alive, the closest alive player in both directions is the same person. That player is counted once, so the Empath learns 0 or 1. Recorded as a house rule on TB-EMPATH-ALIVE-NEIGHBORS.

**D68. Resolution follows a strict order, and a consequence never undoes the step that caused it. / 结算严格按顺序进行，后果不会撤销引起它的那一步。**
An owner's principle, given in chat on 2026-12-12: "we should strictly follow an order of hierarchy and then many problems can be resolved". Using an ability and its effect are separate steps in order: the Poisoner first uses the ability, choosing a player; then that player is poisoned. Once a step is done, what follows from it cannot reach back and undo it, so a Poisoner who chooses themself is poisoned (D66). A later, separate act can still end an ongoing effect, as the sources say when a Poisoner who poisoned someone is poisoned in turn by another. The engine keeps the steps as separate events in order (a choice, then its effect), and where an apparent circle appears it resolves it by this order instead of stopping. D57 is an instance of the same order.

**D69. The coordinating session merges pull requests when it sees fit. / 协调会话在认为合适时合并拉取请求。**
An owner's decision, given in chat on 2026-12-12: "merge automatically when you see fit". This changes "merging is the owner's" in the coordination design, D58 and the session routine. The coordinating session merges a worker's pull request when its checks pass and its worker has finished, resolving conflicts between workers (most often the module lines of `vocabulary.rs`) without changing what either side meant. A merge is not a review: a rule's status still says what evidence it has, and review is still a separate role. The owner can take merging back at any time.

**D70. A game opens with the dusk of the first night; fixtures written before the phase words existed are revised by a fixture author. / 对局从首个夜晚的黄昏开始；在阶段词汇出现之前写成的用例由用例作者修订。**
A session's call under D51 and D52, on a conflict two fixture authors reported. GEN-PHASE-DUSK says every night, the first included, begins only when the Storyteller confirms that eyes are closed, which fits the principle that the engine knows only what it was told. The 22 fixtures written before the phase vocabulary existed open straight on the first character's wake, and their own assumptions say they did so only because no word for dusk existed. They are stale against the registry, not evidence against it. So the registry governs: a fixture author, never the implementer, revises their opening steps to the registered phases, from the source, keeping every other expectation, and the revision is recorded in each fixture's provenance. This is not editing an expectation to make a test pass: the revised fixtures will fail until the phases are implemented.

**D71. Mutually exclusive actions open at one time are one decision with several answers. / 同时开放、互斥的行动是一个带多个答案的决定。**
A session's design call under D51, after a subagent review of the game-loop implementer's kernel change (a `Ruleset::withdrawn` hook that dropped `Nominate` once `CloseNominations` was answered). Several pending decisions form a batch that is answered in full; opening and closing nominations are not a batch but one question with two answers. So they become one decision whose answers are a nomination or the close, and the ruleset's `step` asks it again with fresh options after each answer; later day actions (the Slayer's shot) join the same decision as further answers. The kernel needs no withdrawal hook, the pending set stays readable from the log, and no decision is left pending with stale options. The hook, landed with the game loop to keep the prototype moving, is removed in the same change that merges the prompts; the nominations fixtures written for two decisions are revised by a fixture author, as under D70.

**D72. A game ends as soon as a win condition is met. / 一旦满足获胜条件，游戏立即结束。**
An owner's ruling, given in chat on 2026-12-12 as a multiple-choice answer, on a gap the pinned sources leave: neither text says whether an effect still waiting from the same event resolves first. It does not: once a win condition is met, the game ends and waiting effects do not resolve. Recorded as a house rule on GEN-END-PENDING-AT-WIN.

**D73. Minion and Demon info show the actual Minions and Demon. / 爪牙信息和恶魔信息展示实际的爪牙和恶魔。**
An owner's ruling, given in chat on 2026-12-12 as a multiple-choice answer, on a gap the pinned sources leave: the Spy's and Recluse's false registration applies to abilities, and the first night's Minion and Demon info is not an ability. So that info always shows the actual characters. Recorded as a house rule on GEN-PHASE-MINION-INFO and GEN-PHASE-DEMON-INFO.

**D74. A character created during the game acts at its own place in the night order. / 游戏中途产生的角色在其夜晚顺序位置行动。**
An owner's ruling, given in chat on 2026-12-12 ("it strictly follows the night order"), on a gap the pinned sources leave: the Chinese says "the great majority" of information abilities of a new character resolve after the night's death-causing effects, naming no exceptions. The night order decides, as in D57 and D68: a new character's first-night ability resolves at that character's place in the night order. Recorded as a house rule on GEN-ABILITY-NEW-CHARACTER-FIRST-NIGHT-ORDER.

**D75. The setup counts come from the official script tool's sheet template, confirmed by the owner against the printed Chinese sheet. / 开局人数配置取自官方剧本工具的表单模板，并由项目负责人与印刷版中文表单核对确认。**
An owner's decision, given in chat on 2026-12-12: the counts of Townsfolk, Outsiders, Minions and Demons per player count are pinned rather than taken on trust. Neither wiki has the table as text (both point to the printed setup or Traveller sheet); the only text source found is the official script tool's print template, `https://script.bloodontheclocktower.com/typst/data.typ` (`playerCountTable`), which is pinned as an official source. It has no Chinese text, so the owner supplied a photo of the printed Chinese Traveller sheet (玩家数 / 镇民 / 外来者 / 爪牙 / 恶魔), which agrees with it in every cell from 5 to 15+ players. GEN-SETUP-TYPE-COUNTS cites the pinned template, with this decision as the Chinese-side confirmation; the counts are not recalled. Pinning this one new source moves no existing pin.

**D76. A registration that can change an information ability's answer is asked first, as its own decision. / 可能改变信息类能力结果的登记先作为独立的决定询问。**
A session's design call under D51, reviewed by a subagent, on a gap a fixture author reported. When an information ability (the Chef's, Empath's, Investigator's, Washerwoman's, Librarian's, and the like) shows players as alignments or characters, and a Spy or Recluse in play could register so that the information's options differ, the Storyteller is first asked the registration, as its own Storyteller decision citing the registration rule that applies (which may be the ability's own, as for the Investigator's SpyMinionRegistration) and carrying the context of that ability use. Only then is the information decision asked, its options following from the registered answer; the registration is committed as its own event before the information (D68). It is not asked when no possible answer changes the options (D65): when the information may be false anyway because the ability's owner is drunk or poisoned, or when no other candidate exists. A registration holds for that one ability use. The registration's options are what that player may register as under its own rule: for the Spy, a Townsfolk, an Outsider, or itself (TB-SPY-REGISTERS-TOWNSFOLK-OR-OUTSIDER); for the Recluse, itself, a Minion or a Demon (D64). So a Recluse may register as a Minion to the Librarian, who then learns "0", as the English Librarian page's example says. Registering as the actual character is committed like any other registration. Whether the characters offered are limited to the script is the registering character's own rule. This is the order the Chef and Investigator fixtures already assume.

**D77. A Slayer's shot may be made at any time of the day; anyone may claim one, and only a working Slayer's shot has an effect. / 猎手可在白天任意时刻开枪；任何人都可以宣称开枪，只有能力有效的猎手开枪才会生效。**
The owner's ruling, 2026-12-12, on a gap the Slayer implementer reported (en-wiki-slayer: "any time during the day"). A shot is accepted at any point between dawn and the day's end, including before nominations open, during a vote and after nominations close; if it kills the Demon and ends the game, nothing else follows (D72). Any player may announce a shot at any time of the day; it is recorded as a claim and nothing happens unless the shooter is the Slayer whose ability is working. The Drunk who thinks they are the Slayer makes a claim like anyone else: nothing happens and nothing is spent. A real Slayer who is drunk or poisoned still spends the ability (TB-SLAYER-SPENT).

**D78. A drunk or poisoned Spy registers as itself. / 醉酒或中毒的间谍按其本身登记。**
The owner's ruling, 2026-12-12, on a gap no pinned text settles. Registering as good, or as a Townsfolk or Outsider, is part of the Spy's ability; while the Spy is drunk or poisoned the ability does nothing, so the Spy registers as what it is, an evil Minion, the Spy, and no registration question is asked (D65).

**D79. To the Investigator, the Spy may register as a non-Minion even when another Minion is in play. / 对调查员而言，即使有其他爪牙在场，间谍也可以登记为非爪牙。**
The owner's ruling, 2026-12-12; investigator.2 covers only the Spy as the only Minion. The Storyteller may have the Spy register as a non-Minion whenever it matters (D76: asked first); the Investigator's options then follow from the other Minions, and from the Spy only if it registers as a Minion.

**D80. The Fortune Teller's Red Herring is chosen while preparing the first night, before the call to close eyes. / 占卜师的“干扰项”在准备首个夜晚时选择，在要求闭眼之前。**
A session's design call under D51, on a point a fixture author reported. TB-FORTUNETELLER-RED-HERRING-SETUP says "while preparing the first night"; zh-wiki-rules-summary 二、1 (准备夜晚阶段, "根据需要添加或移除提示标记") comes before 二、2 ("让所有玩家闭眼，然后进入黄昏"). So with a sober Fortune Teller in play the game opens with the ChooseRedHerring decision alone, and CloseEyes for night 1 follows its answer. D70 holds for every game without one.

**D81. A Slayer's shot answers whichever day decision is pending. / 猎手开枪可以回答当时待处理的任何白天决定。**
A session's design call under D51, applying D71 and D77, on a point a fixture author reported. D71 makes mutually exclusive day actions one decision and says later day actions such as the Slayer's shot join it; D77 lets a shot be made at any time of the day. So while the day lasts, a shot (or a claim of one) is accepted as an answer to the day decision that is pending — OpenNominations, NominationsOpen, RecordVote, or CloseEyes after nominations close without an execution — and, if it changes nothing, the same decision is asked again unchanged. Once the day has ended (an execution ends it at once, GEN-EXEC-ENDS-DAY), a shot is refused.

**D82. When the Imp kills themself and the Scarlet Woman is the new Imp, her change is committed as ScarletWomanBecameDemon, then she is shown it with ShowNewImp. / 小恶魔自杀且红唇女郎成为新的小恶魔时，记录为 ScarletWomanBecameDemon，然后以 ShowNewImp 告知她。**
A session's design call under D51, on a vocabulary gap two fixture authors and a reviewer reported. TB-SCARLETWOMAN-IMP-KILLS-SELF says she becomes the Imp by her own rule and is shown it under the Imp's rule (TB-IMP-NEW-IMP-LEARNS); the vocabulary's ScarletWomanBecameDemon names her rule. So after the Storyteller confirms her as the new Imp (ChooseNewImp, whose only option she is), the engine commits ScarletWomanBecameDemon (citing TB-IMP-SELF-KILL and TB-SCARLETWOMAN-IMP-KILLS-SELF), not BecameTheImp, then asks ShowNewImp; she does not act as the Imp that night (TB-IMP-NEW-IMP-WAITS). This is what the engine already does.

**D83. The Spy may be chosen as the Fortune Teller's Red Herring. / 间谍可以被选为占卜师的“干扰项”。**
The owner's ruling, 2026-12-12. TB-FORTUNETELLER-RED-HERRING-SETUP says "a good player"; the Spy may register as good (TB-SPY-REGISTERS-GOOD), so the Red Herring's options are the players who are actually good plus the Spy. The Recluse is actually good and was already an option.

**D84. A game is contained within its script; this is a hard rule. / 一局游戏只限于其剧本之内；这是硬性规则。**
The owner's ruling, 2026-12-12: "A game should be contained within a script; this is a hard rule." Every character the engine accepts, offers or shows in a game is a character of the script being played: the setup, a character a player registers as (the Spy, the Recluse), a false character shown to a drunk or poisoned player or to the Drunk, the Demon's bluffs, and any character a player becomes. The pages that do not limit these to the script are read within this rule. The engine's script-only `shortcut:` comments become this rule.

**D85. Each character is held by at most one player at setup. / 设置时每个角色至多由一名玩家持有。**
The owner's ruling, 2026-12-12. The tokens are drawn from one box with one token of each character (en-wiki-setup), so a setup that gives two players the same character is refused (INVALID_SETUP).

**D86. When the players were told beforehand, the Storyteller chooses the Chef's number among those the registrations could produce. / 若事先已告知玩家，说书人从各种登记可能得出的数字中直接选择厨师的数字。**
The owner's ruling, 2026-12-12, on TB-CHEF-PER-PAIR-IF-TOLD-BEFOREHAND. Instead of asking a registration for each pair, the engine offers every count of evil pairs that some choice of per-pair registrations of the Spy and Recluse could produce, and the Storyteller picks the number directly; no registration events are committed for that reading.

**D87. Only an actual Minion can become the new Imp; the Recluse is never offered. / 只有真正的爪牙可以成为新的小恶魔；陌客不会被提供为选项。**
The owner's ruling, 2026-12-12, adopted as a house rule. zh-wiki-important-details (一、1) and zh-wiki-storyteller-advice say the Storyteller "可以" treat the Recluse as a Minion when the Imp kills themself and make them a good Imp; no English page speaks and no English is inferred from that passage. The owner's reading: this is "yes, but not": the rules do not forbid it, but it is strongly not recommended because it improves no player's experience (the same passage warns it is rarely fun or balanced). So, as a house rule that narrows a permitted choice rather than a reading of the rules, ChooseNewImp offers only alive players who are actually Minions (TB-IMP-SELF-KILL), and no Recluse registration is asked for it. GEN-END-EVERY-DEMON's "a good Demon" clause is therefore unreachable in Trouble Brewing.

**D88. D82 applies only when the Scarlet Woman's own rule made her the Imp. / D82 仅适用于红唇女郎因其自身规则成为小恶魔的情况。**
A session's design call under D51, on a point a fixture author raised. When the Imp kills themself with fewer than five alive (or her ability is not working), TB-SCARLETWOMAN-IMP-KILLS-SELF does not apply and the Imp's own rule chooses the new Imp; if the Storyteller chooses her, her change is committed as BecameTheImp (TB-IMP-SELF-KILL), like any other Minion's. ScarletWomanBecameDemon is committed only when her rule applied.

**D89. What a death cites, and in what order. / 死亡事件引用哪些规则及其顺序。**
A session's design call under D51, on a gap two reviewers and a fixture author reported: the entries say a death "cites its cause" but name no ids. A `Died` event cites, in this order: (1) the rule of the ability or execution that caused it (TB-IMP-KILLS, TB-SLAYER-KILLS-DEMON, GEN-EXEC-KILLS); (2) GEN-DEATH-DIES; (3) any rule that redirected or qualified it, in the order they applied: TB-MAYOR-REDIRECT for the Mayor dying after the Storyteller declines to redirect, TB-MAYOR-SUBSTITUTE for the Mayor's substitute, then TB-SOLDIER-MALFUNCTION for a drunk or poisoned Soldier who dies. So the Mayor's substitute's death cites [TB-IMP-KILLS, GEN-DEATH-DIES, TB-MAYOR-SUBSTITUTE] and the Slayer's kill [TB-SLAYER-KILLS-DEMON, GEN-DEATH-DIES]. A working Slayer's miss commits NothingHappened citing TB-SLAYER-KILLS-DEMON; a shot by a player without the ability commits it citing TB-SLAYER-CLAIM-WITHOUT-ABILITY.

**D90. D89 for the rest of the Slayer's shots. / D89 对猎手其余开枪情况的补充。**
A session's design call under D51, on points a fixture author and a reviewer raised. Every shot by the real Slayer is a use of the Slayer's ability (D77), so whenever it kills nobody (a miss, a dead target, or the Slayer drunk or poisoned) NothingHappened cites TB-SLAYER-KILLS-DEMON, and TB-SLAYER-SPENT follows. Only a shot by a player without the ability cites TB-SLAYER-CLAIM-WITHOUT-ABILITY. When the Recluse registers as the Demon and dies to the Slayer, the registration is its own committed event (D76), so the death cites only D89's list, [TB-SLAYER-KILLS-DEMON, GEN-DEATH-DIES]; a registration rule is never appended to a Died.

**D91. When an execution's death wins the game, the win announcement replaces the execution announcement. / 处决导致的死亡使游戏获胜时，宣布获胜取代宣布处决。**
A session's design call under D51, on a point an independent audit of a simulated game raised. GEN-EXEC-ANNOUNCED has the Storyteller declare an executed player's death; D72 (the owner's ruling) ends the game as soon as a win condition is met, and nothing follows. Read together: when that death meets a win condition, GameWon follows Died at once and the AnnounceWin decision is the public announcement, so no ExecutionAnnounced is committed. The same holds for a death by the Slayer's shot that wins (no DeathAnnounced). Nothing mechanical depends on it; the owner may overturn it.

**D92. The Storyteller interface is brought forward for Trouble Brewing, as a local grimoire. / 说书人界面提前到暗流涌动，以本地魔典形式实现。**
The owner's decision, 2026-12-13, changing the order of D41's roadmap: the interface (stage UI) is built for Trouble Brewing now, before the M2 character batches. The owner chose the layout (town square left, decision and log right), a local program serving the page (`cargo grimoire`), animated arrows for targeted abilities, status tokens carrying the causing character's icon, the owner's own notes kept apart from engine tokens, numbered players by default, and a log separating public, player-received and actual information. The design, with the calls made in it, is `specs/designs/2026-12-13-storyteller-grimoire.md`.

**D93. An override changes the actual state, and the rules then follow from it. / 手动覆盖改变实际状态，规则随之生效。**
A session's design call under D51, refining D54 on a question the grimoire's engine session raised; it follows from the owner's D38 ("the change takes effect in the actual state of the game"; "the engine applies the rules"). An override that kills a player is a real death: the `Died` event cites the override, and the death's consequences (the Scarlet Woman becoming the Demon, a win, a Poisoner's or Monk's effect ending, a Butler's master) are committed as for any death, each citing its own rule. The same holds for every override change: the change cites the override, what the rules then require cites the rules. So the kernel's `manual_override` accepts drafted events in which only the changes themselves cite the override (D54 said override events cite no rule; that stays true of the changes, not of their consequences).
A poisoning or protection set by override has no Poisoner or Monk behind it, so the state records why a player is poisoned or protected (by a named player's ability, or by override) instead of naming the Poisoner or Monk alone; rules that ask whether a player is poisoned or protected read that, whatever its cause. A status set by override lasts until another override removes it, since no rule ends it; one that came from an ability ends as that ability's rule says.

**D94. What a win cites, and in what order. / 获胜事件引用哪些规则及其顺序。**
A session's design call under D51, in the spirit of D89, on a gap the override review found (fixtures could not assert a GameWon's citations because no order was fixed). A `GameWon` cites, in this order: GEN-END-TEAM-WINS, then the rule of the condition met (GEN-END-GOOD-WINS, GEN-END-EVIL-WINS, GEN-END-BOTH-MET, or the character rule that ends the game, such as TB-SAINT-EXECUTED-TEAM-LOSES or TB-MAYOR-WIN). This is the order the engine already commits; a win after an override cites the same, never the override.

**D95. The Drunk who becomes another character is no longer drunk. / 酒鬼变成其他角色后不再醉酒。**
The owner's ruling, 2026-12-13, on a question the override review raised. GEN-DRUNK-POISON-PLAYER-NOT-CHARACTER keeps a drunk player drunk when their character changes; the owner reads it as covering drunkenness from another cause, not the Drunk's own. The Drunk's drunkenness is the Drunk character itself (TB-DRUNK-IS-THE-DRUNK), so a player who stops being the Drunk (by an override, or any later rule) is no longer drunk, and their new ability works; drunkenness from any other cause is kept as that rule says.

**D96. No override after a team has won. / 一方获胜后不可再手动覆盖。**
A session's design call under D51, recording what the override rules already do, raised by the override review. D38 lets the Storyteller override "at any point"; the owner's D72 ends the game as soon as a win condition is met, so after a win there is no game state left to change. An override after GameWon is refused (INVALID_INPUT), before or after the win is announced. A Storyteller who wants to change the outcome goes back (D40) to before the winning entry and continues from there.

**D97. The Imp's self-kill at the final three: evil wins. / 最后三人时小恶魔自杀：邪恶获胜。**
The owner's ruling, 2026-12-13, on a stop the random-play simulator found. When the Imp kills themself at night leaving two players alive and a Minion alive, the Minion becomes the Imp as part of the same death (TB-IMP-SELF-KILL: the old Imp's death does not end the game when a Minion becomes the Imp), so the Demon is not counted as dead; with two alive and a living Demon, evil wins (GEN-END-EVIL-WINS). Good does not win by GEN-END-BOTH-MET at the instant of the death.

**D98. Yes But Don't: a drunk or poisoned Undertaker with nothing to learn is shown nothing. / “可以但不要”：无可得知时，醉酒或中毒的送葬者不展示任何标记。**
The owner's ruling, 2026-12-13, on a stop the random-play simulator found. The rules allow a drunk or poisoned player false information, but a token shown to the Undertaker on a day with no execution would tell them for certain that they are drunk or poisoned; a drunk or poisoned player should not learn that easily. So, like a sober one, they are woken and shown nothing. The owner names this policy Yes But Don't (YBD): a Storyteller choice the rules allow but that a good Storyteller does not make, because it spoils the game (D87 is another). The engine does not offer a YBD choice; each is a house rule recorded here.

**D104. Yes But Don't (YBD) is a standing category: a choice the rules allow, which the engine treats as impossible. / “可以但不要”（YBD）是常设类别：规则允许、但引擎视为不可能的选择。**
The owner's decision, 2026-12-13, extending D98. The rules leave the Storyteller many choices, and a few of them bring no player any joy: they decide the game by a technicality, or tell a drunk or poisoned player for certain what they are. Both pinned Storyteller advice pages say so in so many words: "Just because you can do something doesn't mean you should" (en-wiki-storyteller-advice, Making Things Fun, "Your role is to create a fun and engaging game") and "有些事你可以做，但不意味着你应该去做" (zh-wiki-storyteller-advice, 让游戏内容妙趣横生, 11). That advice is `guidance` and justifies no rule (D7), so every YBD is a house rule, recorded as a decision here and as a `houseRule` entry in the registry, and listed in `specs/yes-but-dont.md`.
- For the engine a YBD choice is impossible, not discouraged: it is never offered, an answer naming it is refused (INVALID_INPUT), no registration is asked for its sake (D65), and an outcome reachable only through it is unreachable. A Storyteller who makes it anyway at the table records it as an override (D38), which the ledger counts. A simulation (D51's simulated games, `apps/randsim`) never makes it.
- A YBD only narrows a choice: it never removes the last legal option, and never changes an outcome the rules require.
- Each YBD has fixtures that show the option absent and refused.
- A session may record a new YBD itself, as a design call under D51 after a subagent review, when it passes one of two tests: (1) a pinned Storyteller advice passage advises against that very choice; (2) the choice would give a drunk or poisoned player (the Drunk included, D95) information that no player whose ability works could ever receive in their place, which tells them for certain that they are drunk or poisoned. Any other candidate goes to the owner. The owner may overturn any YBD.
D87 also rests on the English advice ("Just because you can make the Recluse register as the Imp when the Imp kills themself..."); its "no English page speaks" holds for the rule pages only.

**D105. YBD: the Mayor's redirect never names a player whose death would decide the game. / 可以但不要：镇长的转移不会指定死亡会决定胜负的玩家。**
The owner's ruling, 2026-12-13, under D104 test (1): "It is almost never a good idea to flat-out decide the winning team by exploiting a game rule. It's pretty unfair to end the game ... by having an attacked Mayor kill the last evil player alive" (en-wiki-storyteller-advice, Making Things Fun, "Get the game to last until the final day if you can"; zh-wiki-storyteller-advice, 让游戏内容妙趣横生, 6, "不要利用游戏规则来使某个阵营获胜"). TB-MAYOR-REDIRECT offers no substitute whose death would make a team win that the Mayor's own death would not have made win (for example the Imp with no Minion alive to take over, D62). Substitutes who cannot die of the attack (TB-MAYOR-REDIRECT-CANNOT-DIE), and the Imp while a Minion is alive to become the Imp (TB-IMP-SELF-KILL), are still offered. Recorded as TB-MAYOR-YBD-NO-WINNING-SUBSTITUTE.

**D106. YBD: a drunk or poisoned Chef is never shown a number no working Chef could get at that table. / 可以但不要：醉酒或中毒的厨师不会得到正常厨师在该人数下不可能得到的数字。**
The owner's ruling, 2026-12-13, under D104 test (2). A working Chef's number counts pairs of neighbours who register as evil. At a table of a given size the players who can register as evil are at most the Minions and the Demon of GEN-SETUP-TYPE-COUNTS plus a Recluse (whom the Baron can put in any game), and they are fewer than the players, since the Chef is good; such players make at most one pair fewer than their number. So the drunk or poisoned Chef (the Drunk included) is offered 0 up to that bound (2 at 5 to 9 players, 3 at 10 to 12, 4 at 13 to 15), not every number up to the player count. Recorded as TB-CHEF-YBD-POSSIBLE-NUMBER.

**D107. Withdrawn: no YBD for a drunk or poisoned Investigator or Librarian marking themself. / 撤回：醉酒或中毒的调查员或图书管理员标记自己不列为“可以但不要”。**
The owner's decision, 2026-12-13. It was first ruled as a YBD that a drunk or poisoned Investigator or Librarian is never the marked player of their own information, on a premise a fixture author showed to be false: the player is shown two players and a character, never which of the two is marked, and the official text lets a working one be shown themself as the other, WRONG player ("any other character token", en-wiki-investigator, How to Run); D108 later removed that too. So the choice tells the player nothing a working one could not be told, fails D104 test (2), and was withdrawn before it was merged. TB-INVESTIGATOR-MALFUNCTION and TB-LIBRARIAN-MALFUNCTION stand unchanged.

**D108. YBD: the Investigator, Librarian and Washerwoman are never shown themselves as one of the two players. / 可以但不要：调查员、图书管理员和洗衣妇不会看到自己是两名玩家之一。**
The owner's ruling, 2026-12-13, a YBD under D104 on the owner's own judgement of balance. The rules let the Storyteller put the WRONG reminder by "any other character token", the holder's own included. But a working Investigator shown "you or X is the Baron" knows they are not a Minion, so X is confirmed, and the same goes for the Librarian and the Washerwoman. That hands good a certainty and makes the ability too strong. So the holder of the ability is never one of the two players they are shown, neither marked nor WRONG, whether or not they are drunk or poisoned, and the Drunk who thinks they are one of them included. The one exception is a sober Washerwoman who is the only Townsfolk: TB-WASHERWOMAN-NEVER-NONE requires that she be shown herself as the Washerwoman, and a YBD never removes a required outcome (D104). Recorded as TB-INVESTIGATOR-YBD-NOT-IN-PAIR, TB-LIBRARIAN-YBD-NOT-IN-PAIR and TB-WASHERWOMAN-YBD-NOT-IN-PAIR. This covers the case D107 meant to cover.

## Sequencing

The skeleton was merged on its own. The sources were pinned (M0) in a separate change, together with the comparison of the two languages (D23). The survey of community projects followed (`specs/community-survey.md`). The Tracking stage is built (D41 to D47), and the next work comes from `cargo next`: the M1a kernel items, with the findings of the characters ahead queued for the owner. After that is the M1 vertical slice: the design of corrections and overrides first (D5), then the characters of D14 in its order. A character's language findings are queued for the owner ahead of its work (D44), so they are ruled before its rules are registered.
