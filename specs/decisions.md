# Decisions

`architecture.md` is kept as it was written, as the v0.2 baseline. This file lists what has been decided since. Where the two differ, this file is current.

Each entry says what was decided and why. To change one, add a new entry that supersedes it; do not edit the old one away.

## 2026-12-11

**D1. The engine is written in Rust.**
The specification left the language open (§14). Rust was chosen over TypeScript and Python: exhaustive matching, ownership and `no_std` give by construction what the project's principles ask for (no silent default branch, state changed in one place, no I/O in the core). The accepted costs are more code per character and that a browser interface will need WebAssembly or generated types.

**D2. The workspace layout is `crates/` plus `apps/cli`.**
Supersedes the illustrative `packages/` layout of §14. The crates and what each may depend on are listed in `CLAUDE.md`. `crates/runtime` is the Runtime API box of the §3 diagram.

**D3. A separate agent may promote a rule to `VERIFIED_AGAINST_CASES`.**
The specification asks for human review before release (§12) but does not say who verifies a rule. Promotion may be done by a human or by the `rule-reviewer` agent, never by whoever implemented the rule or wrote its fixtures. The entry records who reviewed it, and the ledger shows it, so a release decision can tell agent-reviewed rules from human-reviewed ones.

**D4. A forced Storyteller choice is still a pending decision.**
When a rule gives the Storyteller a choice and only one option is legal, the engine still stops and asks. Behaviour stays uniform, and the Storyteller has to carry the choice out at the table anyway.

**D5. Corrections and overrides are designed first thing in M1.**
Until then a game the engine cannot continue has no way forward. The design should come from real stuck cases, alongside the first real characters.

**D6. The official sources are pages of the official wiki, pinned by revision.**
The wiki refuses ordinary page requests but serves its MediaWiki API to a client that identifies itself, and every page revision has a permanent id. A source is pinned by page, revision id and content hash, and the text of the pinned revision is committed under `specs/sources/` so that every reader, including agents with no network access, reads exactly the same words.
The wiki declares no content licence, so that text is all rights reserved. This repository is private. Making it public would publish the committed text and needs this decision revisited first.

**D7. What is pinned, and with what authority.**
Character pages of the three base scripts, the core rules and glossary, and each script's night order are `official`: rules cite them. Storyteller advice is pinned as `guidance`: it is context for later decision assistance and can never justify a rule.

**D8. Each ruleset has a vocabulary file.**
The types a fixture is written in (events, prompts, answers, setup, outcome, view) live in one file per script with no logic. It is the only part of a ruleset a fixture author may read, which lets fixtures use the real names without their author seeing how a rule is implemented.

**D9. The community projects are surveyed, not adopted.**
Supersedes the executable comparison of M0 (§13). They are in other languages; they are read for modelling ideas, known hard interactions and cases worth checking against the official source. None of them is a source for a rule.

**D10. The specification's count of 75 characters is left as written.**
It is to be checked against the pinned sources. Nothing in the code or the other documents states a count.

**D11. The Rust toolchain tracks stable.**
No exact version is pinned. A new compiler release may add a lint that fails the build until it is fixed.

**D12. `.claude/settings.json` pre-approves the project's own commands.**
`scripts/check` and the `cargo` build, test, lint, format, ledger and play commands run without a permission prompt. Nothing else is pre-approved.

**D13. Release needs targeted human review of agent-verified rules.**
Refines D3 for Phase 1 acceptance (§12). A human reviews every rule that involves an interaction between characters, every unresolved ruling and house rule, and a sample of the remaining rules. Agent review stands for simple single-character rules outside the sample.

**D14. The first M1 slice is the first three stress-test groups.**
Of the table in §6: Poisoner, Empath, Drunk; Spy, Recluse; Virgin, Scarlet Woman. That exercises scheduling, malfunction, perceived identity, contextual registration and triggered consequences before anything is generalised.

**D15. English rules are pinned from the wiki text and from the script tool's data.**
Refines D6. The official script tool (`script.bloodontheclocktower.com`) ships data files for every character: its id, ability line and night reminders, the jinxes and the night sheet. They are pinned as a second `official` source, for ids, ability lines, night order and jinxes; the wiki remains the source of the full rule text. The tool is an application without revision ids, so it is pinned by retrieval date and content hash, with the extracted data committed like the wiki text. No icons or artwork are taken. Nothing is pinned from the shop site `bloodontheclocktower.com`.

**D16. Chinese rules are cited from 钟楼百科, and ran.dogyupi.com is pinned as a cross-check.**
Extends D6 and D7, which named only the English wiki. 钟楼百科 (`clocktower-wiki.gstonegames.com`) describes itself as the official Chinese reference site, run by 集石. It is a MediaWiki and is pinned by revision in the same way, as `official`. 鱼皮血染钟楼助手 (`ran.dogyupi.com`) describes itself as an unofficial tool whose character text is compiled from 钟楼百科, with the original page prevailing. It is where the Chinese version of a character or script is looked up, and its text is pinned as `crosscheck`: compared with 钟楼百科, any difference recorded, and never cited by a rule.
Neither site declares a licence, so the caveat of D6 about a private repository covers their text too.

**D17. A difference between the Chinese and the English text is a conflict for the project owner.**
It should not happen. When it does, neither language wins by default and nobody picks the more plausible reading. The rule is recorded as `UNRESOLVED_RULING` naming both passages, so the engine asks the Storyteller in the meantime, and the conflict is raised with the project owner at once. The owner's ruling is recorded on the entry.
A difference between ran.dogyupi.com and 钟楼百科 is recorded and reported in the same way; the cited text is 钟楼百科.

**D18. Phase 1 stays the three base scripts, in both languages.**
Trouble Brewing, Bad Moon Rising and Sects & Violets, as in the specification. Chinese text is pinned for those characters only. The Chinese-original sets (华灯初上, 山雨欲来), the other character sets and community homebrew listed on the Chinese sites are out of scope until a later phase is decided.

**D19. The hosts the cloud environment allows.**
`wiki.bloodontheclocktower.com`, `script.bloodontheclocktower.com`, `bloodontheclocktower.com` and `www.bloodontheclocktower.com` for English; `clocktower-wiki.gstonegames.com` and `ran.dogyupi.com` for Chinese. Both wikis are read through their MediaWiki API by a client that identifies itself.

**D20. What is pinned.**
The list is `specs/ruleset-registry/pin-plan.yaml`, and `cargo pin` pins exactly that: 240 sources on 2026-12-11 (241 since D30).
- The script tool's character data, jinxes and night order.
- From the English wiki: the 72 character pages, Rules Explanation, Setup, Abilities, States, Alignment, Character Types, Glossary, the three script pages, and Storyteller Advice as guidance.
- From 钟楼百科: the same 72 characters, 规则概要, 重要细节, 术语汇总, 规则解释, 夜晚行动顺序一览, 相克规则, the three script pages, and 给说书人的建议 as guidance.
- From ran.dogyupi.com: its 72 character pages, as cross-check copies.

Which characters belong to a script is read from the script tool's data, not from a wiki category. Travellers are left out, as the specification excludes them. So is "Qutler", a page created on 1 April 2026 in the English wiki's Trouble Brewing category that the script tool's data does not contain.

**D21. The three base scripts have 72 characters.**
Closes D10. The script tool's data gives 22 for Trouble Brewing, 25 for Bad Moon Rising and 25 for Sects & Violets, Travellers aside, and both wikis have a page for each. The specification's 75 (§2 and §12) is superseded.

**D22. A rule cites its English passage, and its Chinese passage once the two have been compared.**
`source` must be an official English text or a house rule. `sourceZh` is added when someone has compared the Chinese passage with the English one, and must be an official Chinese text. The build refuses either in the wrong language, and the ledger shows which rules are still `en only`.

**D23. Every English and Chinese pair is compared right after pinning.**
Before any rule is registered, an agent compares each character and rules page in the two languages, and each ran.dogyupi.com copy with 钟楼百科, and reports candidate differences in `specs/ruleset-registry/language-differences.md`. The agent flags and decides nothing; each difference is a conflict for the project owner under D17.

**D24. How the text is fetched and kept.**
`cargo pin` (`apps/pin`) fetches every source in the plan at its current version, checks it, and only then replaces `specs/sources/` and writes `sources.yaml`; a moved pin shows up as a diff to read. A wiki page is kept as the wikitext of its revision, checked against the hash the wiki gives. The helper site's pages are kept as their visible text. The night order is decoded from the script tool's application bundle, which carries it embedded. The title of a character's 钟楼百科 page comes from the helper site's link and is accepted only if that page names the character in English. The build recomputes the hash of every committed text, so an edited source fails it. `cargo pin` uses the network and is not among the pre-approved commands of D12.

**D25. Where the English text is silent, the rule cites English inferred from the Chinese passage.**
Refines D22. The comparison of D23 found 347 candidate differences; in 170 of them only 钟楼百科 says anything, mostly in its rule-detail and reminder-token sections. The rules keep one English version all the same. Each such finding was checked again by a subagent against both pages, and where the Chinese passage is sound and nothing in the English contradicts it, the subagent wrote an English rendering of exactly that passage. The renderings are committed under `specs/sources/en-inferred/`, one file per Chinese page, each quoting its Chinese passage exactly and labelled as inferred, not official. `cargo pin inferred` checks every quote and the hash of the Chinese text each file was read from, and records the files in `sources.yaml` with authority `inferred` and the Chinese source they come from (`inferredFrom`). A rule may cite an inferred passage as `source` only together with the Chinese passage it renders as `sourceZh`; the build refuses anything else, and the ledger shows such a rule as `zh (en inferred)`. Every rule cites English, so a rule resting on Chinese text alone is refused. A finding the second reading judged a conflict or unclear gets no English; it is brought to the owner under D17. If a Chinese page is pinned again at another revision, the English inferred from it is inferred again before `cargo pin` accepts it.
(The owner first ruled that the Chinese text could justify a rule alone, then replaced that ruling with this one on the same day.)

**D26. The night order follows 钟楼百科.**
An owner's ruling on a conflict under D17. On other nights the script tool and the 钟楼百科 page 夜晚行动顺序一览 order six characters differently: Butler and Undertaker in Trouble Brewing, Courtier, Innkeeper and Professor in Bad Moon Rising, Pit-Hag in Sects & Violets. The Chinese page says it moved them on purpose. The engine uses the Chinese page's recommended order, and rules about night order cite `zh-wiki-night-order`. The first night is the same in both.

**D27. Two-sided differences are ruled on per character, when its rules are registered.**
The 165 findings of `language-differences.md` that quote both texts, 30 of them about an ability line, are brought to the project owner character by character as that character's rules are written, starting with the first M1 slice (D14). Nothing is ruled on before it is needed.

**D28. Talking at night follows 钟楼百科.**
An owner's ruling on a conflict under D17 (finding `phases-of-a-day-and-a-night.1`). The Chinese rules summary says players may still talk at night but the Storyteller should forbid any talk about that night; the English rules say "You may say whatever you want at any time." The Chinese text applies. Rules about it cite the passage in `zh-wiki-rules-summary` and the English inferred from it, which is marked as following this ruling. The engine cannot observe talk, so any consequence reaches it as an adjudication.

**D29. Information is resolved after the effects that cause death, as 钟楼百科 says.**
An owner's ruling on a conflict under D17 (finding `how-abilities-work-and-when-they-stop-working.2`). The Chinese 重要细节 page says most information abilities should be resolved after every effect that causes death; the English glossary says a "start knowing" character created mid-game gains its knowledge at the moment it is created. The Chinese text applies. Rules about it cite the passage in `zh-wiki-important-details` and the English inferred from it, marked as following this ruling. "Most" leaves exceptions; each is a rule of its own with its own source.

**D30. The 互动干扰 page is pinned.**
The 重要细节 page makes an exception for "生死类互动干扰能力" and refers to the page 互动干扰 for what that is; no pinned page defined it (finding `drunkenness-and-poisoning.3`). The owner added that page to the pin plan as `zh-wiki-interference`, which makes 241 pinned sources. Its English, where the English text lacks it, is inferred as under D25.

## Sequencing

The skeleton was merged on its own. The sources were pinned (M0) in a separate change, together with the comparison of the two languages (D23). Next come the survey of community projects, then the M1 vertical slice.
