---
description: Start a session on the repository's ready work (the /next routine)
---

Run the session routine. Follow the steps in order. The repository decides what is ready; you choose among it. Read `CLAUDE.md` and `specs/designs/2026-12-11-coordination.md` first if you have not.

## Branch

Work on your own branch `claude/<short-name>`. If an earlier session's pull request is still open (`gh pr list --author @me --state open --head 'claude/'`), check out its branch and continue there instead (D43).

## 1. Sync

Read the owner's answers on the dashboard: the claude-artifacts MCP tool `db_list` with slug `1718b372-21b4-40de-817f-6536dd2741ec`, collection `answers` (one doc per question or finding id: `{question, option, note, at}`). Record each answer you have not recorded:

- A finding ruling: a `- Ruling:` line under the finding in `specs/ruleset-registry/language-differences.md`, with the date, the reading chosen in English and Chinese, and the answer it came from (D17). It becomes a numbered decision only if it sets a rule beyond that finding.
- A tracker question: its answer in `specs/decisions.md`, and mark the question answered in `specs/tracker.yaml`.

Only you write `decisions.md`, `tracker.yaml`, `roadmap.yaml` and the `- Ruling:` lines. Helpers never do.

## 2. Ask

Run `cargo next --json`. Every owner item still open goes to the owner as an AskUserQuestion multiple-choice question, recommended option first, up to four at a time, most blocking first. Never ask in prose. Record the answers as in step 1.

## 3. List

Run `cargo next --json` again. If it reports problems (an unreadable tracker, a refused row, a non-zero exit), stop and surface them to the owner. Do not work around them.

## 4. Choose

Take up to four items in roadmap order, each on a different row (character or topic) or kernel item, and no two touching the same files. This is the only step that needs judgement; write down what you chose and why.

## 5. Work

- `implementer` items: a helper through the Agent tool with `subagent_type: "general-purpose"` and `isolation: "worktree"`. Tell it the rule ids and to follow `crates/rulesets/CLAUDE.md`. It must not write fixtures and must not promote a rule.
- `fixture_author` items: a helper with `subagent_type: "fixture-author"` and `isolation: "worktree"`, given the rule ids.
- `reviewer` items: a helper with `subagent_type: "rule-reviewer"` and `isolation: "worktree"`, given the rule ids. Offer it only the rules `cargo next` lists, which are the ones already merged on `main`. Never review what this session implemented.
- `kernel` items: do them yourself, one at a time, never through a helper. Bring any design question to the owner as AskUserQuestion before building.

One helper does one role on one row or item. At most four helpers at once; launch them in one message so they run in parallel. Record which helper did which role on which row.

## 6. Land

1. Merge each helper's branch into your session branch.
2. If `scripts/check` fails after a helper's work, you may fix the implementation. Never edit a fixture's expectations to make it pass.
3. For every new or changed English/Chinese pair, have a Sonnet subagent (Agent tool, `model: "sonnet"`) check the two agree (D31) before you commit. Fix what it finds.
4. Update `specs/roadmap.yaml` for finished items (`done: true`).
5. Run `scripts/check`, then `cargo dashboard`.
6. Republish the dashboard: `get_artifact` for the live version, then `publish_files` with slug `1718b372-21b4-40de-817f-6536dd2741ec`, that `base_version`, and files `[{as: "index.html", path: "/Users/apple/Documents/deus-ex-fiasco/target/dashboard/index.html"}]`.
7. Commit.

## 7. Deliver

Push the branch. If the session's pull request is already open, the push updates it; otherwise open one with `gh pr create` and a short description of what landed and what is waiting on the owner. Never merge a pull request: merging is the owner's.
