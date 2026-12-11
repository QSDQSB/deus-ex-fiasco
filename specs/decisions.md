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

## Sequencing

The skeleton is merged on its own. Pinning the sources (M0) follows in a separate change, then the survey of community projects, then the M1 vertical slice.
