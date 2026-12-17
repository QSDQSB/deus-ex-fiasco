---
description: Start a session on the repository's ready work (the /next routine)
---

Run the session routine. Follow the steps in order. The repository decides what is ready; you choose among it. Read `CLAUDE.md` and `specs/designs/2026-12-11-coordination.md` first if you have not.

Design questions are yours to settle (D51): a subagent reviews your proposed answer, then you decide and record the call. Ask the owner only if you are still very unsure after that review or there is an actual conflict. Language-difference rulings and the tracker's open questions stay the owner's.

## Branch

Run `git fetch origin` first: `origin/main` is what is merged, and a local `main` may be stale.

Work on your own branch `claude/<short-name>`. First look for an earlier session's open pull request: run `gh pr list --author @me --state open --json number,headRefName` and keep the entries whose `headRefName` starts with `claude/`. If there is one, check out that branch and continue there (D43). If there are several, ask the owner with AskUserQuestion which one to continue. If there is none, start a new branch from `origin/main`: `git switch -c claude/<short-name> origin/main`.

Never change `.claude/settings.json`, permissions or hooks. If a command is blocked, ask the owner.

Some tools below (`AskUserQuestion`, `db_list`, `get_artifact`, `publish_files`) may be deferred: load them with ToolSearch first.

## 1. Sync

Read the owner's answers on the dashboard: the claude-artifacts MCP tool `db_list` with slug `1718b372-21b4-40de-817f-6536dd2741ec`, collection `answers` (one doc per question or finding id: `{question, option, note, at}`). Record each answer you have not recorded:

- A finding answer (D48, D50), under the finding in `specs/ruleset-registry/language-differences.md`:
  - `follow-en`, `follow-zh` or `align` (the reading chosen), or `adopt` or `reject` (for a finding found in one language only): a ruling. Write a `- Ruling:` line with the date, the choice in English and Chinese, and the note (D17). It becomes a numbered decision only if it sets a rule beyond that finding.
  - `open` ("Not yet"), or an empty option with only a note: not a ruling (D50). Write no `- Ruling:` line; the finding stays in the owner's queue and its character waits. If the answer has a note, write it as `- Owner note: <date>, <note>` under the finding, unless that note is already there. An `- Owner note:` line never counts as a ruling. Never register anything as `UNRESOLVED_RULING` because of `open`.
- A tracker question: its answer in `specs/decisions.md`, and mark the question answered in `specs/tracker.yaml`.

A new decision gets a named id, `D-arch-…`, `D-rule-…` or `D-proc-…`, never the next number, and the fields the header of `decisions.md` lists (D-proc-stable-decision-ids). Before recording a `D-rule-` decision, read the registry entries of the rules it changes and the decisions they name: say `Supersedes:` or `Refines:` for each one it overlaps, and list the rules in `Rules:`. If it changes a verified rule, set that rule back to `IMPLEMENTED_UNVERIFIED` in the same commit; the build refuses it otherwise.

Only coordinating sessions write `decisions.md`, `tracker.yaml`, `roadmap.yaml`, the `- Ruling:` lines and the `- Owner note:` lines. Helpers never do. Other coordinating sessions may be running at the same time; take work independent of theirs (D-proc-several-coordinators).

## 2. Ask

Run `cargo next --json`. Each item has a `kind`:

- `question` (an open tracker question) and `finding` (a language difference) are the owner's: ask each as an AskUserQuestion multiple-choice question, recommended option first, up to four at a time, most blocking first. A finding offers its `choices` (D48, D50: `open` is "Not yet").
- A `finding` is first yours to triage (D52). If its two readings put no different concept or mechanical outcome into the rules (the same thing in other words, or only what normally follows under the general rules), rule it yourself as Align, or as the reading consistent with earlier rulings, after a subagent check: `- Ruling: <date>, the session under D52. Align: … / 对齐合并：…`. Ask the owner only the findings that differ in concept or outcome.
- `info` and `unresolved` are shown to the owner as information, not asked as a choice.
- `work` items are for step 4.

Never offer to merge a pull request. Never ask in prose. Record the answers as in step 1.

Before step 5, run the D31 check of step 6.3 on any pair that steps 1 and 2 wrote, then commit what they recorded, so the helpers' worktrees, cut from that commit, carry it.

## 3. List

Run `cargo next --json` again. If it reports problems (an unreadable tracker, a refused row, a non-zero exit), stop and surface them to the owner. Do not work around them.

If the list is empty, or holds owner items only, skip steps 4 and 5 (no helper work) but still run steps 6.4 to 6.7 and step 7 for whatever step 1 and step 2 recorded (Ruling and Owner note lines, decisions, tracker updates): the stage check, check and commit, dashboard and republish, push. Then report what waits on the owner and stop.

## 4. Choose

First check what other coordinators hold (D-proc-several-coordinators): `ListAgents` for the other running sessions on this repository, and `gh pr list --state open --json number,headRefName,files`. Leave out every row another coordinator has announced, or whose registry file or fixtures another open pull request changes, and anything whose rules name theirs in `interactions`. Once you have chosen, send each other coordinator one short note with `SendMessage`: the rows and rules you take and any decision you mean to record; answer theirs the same way. If two want the same row, the one that announced it first keeps it. Then take up to four items in roadmap order, each on a different row (character or topic) or kernel item, and no two touching the same files. Rows can share a mechanism without sharing a file: the registry's `interactions` lines say which rules depend on which, and every `GEN-` rule is shared by all characters. Research and fixtures on such rows may run in parallel; implementation or a decision on two rows whose rules name each other, or on a general topic and a row that cites it, may not. This is the only step that needs judgement; write down what you chose and why.

## 5. Work

- `implementer` items: a helper through the Agent tool with `subagent_type: "general-purpose"` and `isolation: "worktree"`. Give it the item's `rules` and tell it to follow `crates/rulesets/CLAUDE.md`, including listing each edit to another character's code with its kind (D-proc-cross-character-edits). It must not write fixtures and must not promote a rule.
- Every helper is also told not to edit `decisions.md`, `tracker.yaml`, `roadmap.yaml`, or any `- Ruling:` or `- Owner note:` line.
- `fixture_author` items: a helper with `subagent_type: "fixture-author"` and `isolation: "worktree"`, given the item's `rules`. An item that names stale fixtures and a decision is a re-derivation: give it those fixture ids and the decision too.
- `reviewer` items: a helper with `subagent_type: "rule-reviewer"` and `isolation: "worktree"`, given the item's `rules`. Offer it only the rules `cargo next` lists, which are the ones already merged on `origin/main`. Never review what this session implemented.
- `kernel` items: do them yourself, never through a helper. At most one kernel item per session, alongside helpers only if no files are shared. For a design question, write your proposed answer and have a subagent review it before building; then decide and record the call (in `decisions.md` when it is a decision). Ask the owner with AskUserQuestion, recommended option first, only if you are still very unsure after the review, or if there is an actual conflict: two sources or recorded decisions disagree, or the pinned text does not settle a rule.

One helper does one role on one row or item. At most four helpers at once; launch them in one message so they run in parallel. Record which helper did which role on which row. A helper's branch name comes from the Agent tool result.

## 6. Land

1. Merge each helper's branch into your session branch, then remove the helper's worktree and branch (`git worktree remove <path>`, `git branch -d <branch>`, both from the Agent tool result). Before merging an implementer's branch, check its list of cross-character sites against the diff (D-proc-cross-character-edits): an unlisted site, or an outcome change or kernel change made without the decision or the owner's answer it needs, goes back to the implementer.
2. If `scripts/check` fails after a helper's work, you may fix the implementation, but then you are that row's implementer: this session you write no fixtures for that row and promote nothing on it, and you do not review that row this session, nor in later sessions while your fix is unmerged. If a reviewer helper promoted rules of that row this session, revert that promotion: the code it reviewed has changed. Never edit a fixture's expectations to make it pass.
3. For every new or changed English/Chinese pair, have a Sonnet subagent (Agent tool, `model: "sonnet"`) check the two agree (D31) before you commit. Fix what it finds.
4. Update `specs/roadmap.yaml` for finished items (`done: true`). Then check the current stage's exit (the first stage not done; D47). An exit the repository can show is computed: read it from `cargo next` and `cargo ledger`. An exit it cannot show is judged by you. If the exit is met, set the stage `done: true` in `specs/roadmap.yaml` and give your reasons in the pull request description; the owner's merge confirms it. The first session run on this routine does this for the Tracking stage, whose exit is that a session started on the routine picks and lands work with no hand steering.
5. Reconcile with what landed meanwhile: `git fetch origin` and merge `origin/main` into your branch. Read every decision `git diff HEAD...origin/main -- specs/decisions.md` shows; where one changes a rule your work touches, link it (`Supersedes:` or `Refines:` on the later decision) or re-derive your work from it. A text conflict in `decisions.md` is resolved by keeping both entries, never by renumbering. If you record a decision another running coordinator's work touches, send it a one-line note naming the decision. Git's clean merge says nothing about whether the rules agree; the check and this reading do.
6. Run `scripts/check`, then commit, then push the branch (step 7), so the commit the page links to exists on GitHub.
7. Run `cargo dashboard`, from that pushed commit so a finding's link and line number match, and republish the page: `get_artifact` for the live version, then `publish_files` with slug `1718b372-21b4-40de-817f-6536dd2741ec`, that `base_version`, `shared_live` as `get_artifact` reports it when it is not `owner`, and files `[{as: "index.html", path: <the path cargo dashboard printed>}]`.

## 7. Deliver

Push the branch (already done in 6.6 if you republished). If the session's pull request is already open, the push updates it; otherwise open one with `gh pr create` and a short description of what landed, any stage marked done with its reasons, and what is waiting on the owner. The coordinating session merges a green pull request whose branch holds the latest `origin/main` (D69, step 6.5); it does not ask the owner first.
