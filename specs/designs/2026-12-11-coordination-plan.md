# Coordination: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the roadmap, the per-row tracker, `cargo next` and the `/next` session routine of the coordination design.

**Architecture:** Everything is in `apps/cli`, outside the `no_std` core. A new `progress` module reads the repository (the registry suite, the conformance report, `language-differences.md`, `specs/roadmap.yaml` and the script tool's `roles.json`) into rows and stages. `cargo next` and `cargo dashboard` both read from it. The routine is a Claude Code command file.

**Tech Stack:** Rust (stable, edition 2024), serde_json, serde-saphyr, the existing `clocktower-harness` API.

**Spec:** `specs/designs/2026-12-11-coordination.md` (decisions D41 to D47).

## Global Constraints

- The core crates are untouched: `crates/domain`, `engine`, `runtime`, `rulesets` and `synthetic` stay `no_std`, and nothing here adds to them.
- Every text the dashboard or `cargo next` shows exists in English and Chinese (D31). A missing language fails `cargo dashboard`, as `missing_language` already does, and new pairs are compared by a Sonnet subagent before commit.
- The dashboard quotes no pinned source text (D32); a finding links to its line.
- The characters are those of `specs/sources/script-tool/roles.json` with `edition` in `tb`, `bmr`, `snv` and `team` not `traveller` or `fabled`: 72 (D21). Their Chinese names come from the headings of `language-differences.md`.
- A rule's row is its file: `rules/<script>/<character>.yaml`, `rules/general/<topic>.yaml`, `rules/<script>/jinxes.yaml`, under `specs/ruleset-registry/`.
- `scripts/check` passes after every task: `cargo fmt --all --check`, clippy with `-D warnings`, `cargo test --workspace`.
- Nothing guesses. A state the tool cannot read, such as a missing `main` branch or a rule file outside the row paths, is reported as a problem.

## Review Focus

1. **A rule file outside the row paths**, for example `rules/tb/misc.yaml`: `progress` reports it as a problem, `cargo next` prints it, and `cargo dashboard` refuses to build. It is not silently dropped. Tested in Task 1.
2. **A character with no rules and no findings** is at step "not started", not at "findings ruled". Tested in Task 1.
3. **No `main` branch, or git missing**: review items are not offered, and `cargo next` prints why. Tested in Task 3.
4. **`roadmap.yaml` naming a row or stage that does not exist**: `cargo dashboard` and `cargo next` refuse it with the name. Tested in Task 2.
5. **Nothing ready because everything waits on the owner**: `cargo next` lists the owner's items first and says the rest waits on them, rather than printing an empty list. Tested in Task 3.

---

### Task 1: Rows and their steps

**Files:**
- Create: `apps/cli/src/progress.rs`
- Modify: `apps/cli/src/dashboard.rs`: make `findings` `pub(crate)`
- Modify: `apps/cli/src/main.rs`: add `mod progress;`

**Interfaces:**
- Consumes: `clocktower_harness::{load_suite, Suite, ConformanceReport, LedgerRow}`; `dashboard::findings(text: &str) -> Vec<serde_json::Value>`
- Produces:
  - `pub enum Kind { Character, Topic, Jinxes }`.
  - `pub enum Step { NotStarted, FindingsRuled, Registered, Fixtures, Implemented, Reviewed }`, ordered and serialised in snake case.
  - `pub struct Row { pub id: String, pub kind: Kind, pub script: String, pub en: String, pub zh: String, pub step: Step, pub waiting_on_owner: bool, pub pending_findings: Vec<serde_json::Value>, pub rules: Vec<String> }`.
  - `pub fn rows(root: &Path, suite: &Suite, report: &ConformanceReport) -> Result<Vec<Row>, Vec<String>>`.
  - `pub(crate) fn step_of(rules: &[&LedgerRow], independent_fixture: &dyn Fn(&str) -> bool, pending_findings: usize) -> Step`.

- [ ] **Step 1: Write the failing tests** in `progress.rs` `mod tests`:
  - `no_rules_and_pending_findings_is_not_started`: `step_of(&[], &|_| false, 2) == Step::NotStarted`.
  - `no_rules_and_no_pending_findings_is_findings_ruled`: `step_of(&[], &|_| false, 0) == Step::FindingsRuled`.
  - `an_unresolved_rule_keeps_the_row_waiting`: one `UNRESOLVED_RULING` row gives `Step::FindingsRuled`, and the row's `waiting_on_owner` is true.
  - `steps_follow_the_ledger`:
    - `UNIMPLEMENTED` without a fixture gives `Registered`;
    - with an independent fixture, `Fixtures`;
    - `IMPLEMENTED_UNVERIFIED` with passing evidence, `Implemented`;
    - every rule `VERIFIED_AGAINST_CASES`, `Reviewed`;
    - with mixed statuses, the lowest step.
  - `a_rule_outside_the_row_paths_is_a_problem`: a suite whose rule file is `specs/ruleset-registry/rules/tb/misc.yaml` makes `rows` return `Err` naming that file.
  - `the_three_scripts_have_72_characters`: `rows` on the real repository returns exactly 72 `Kind::Character` rows.
- [ ] **Step 2:** `cargo test -p clocktower-cli progress` fails to compile.
- [ ] **Step 3: Implement.**
  - Read the character list from `roles.json` under the filter in Global Constraints.
  - Read the topic rows from the `### ` headings under `## General rules` of `language-differences.md`, slugged as the findings parser's ids are (`phases-of-a-day-and-a-night`).
  - Add one jinxes row per script.
  - Map each suite rule to a row by its file path.
- [ ] **Step 4:** `cargo test -p clocktower-cli progress` passes, then run `scripts/check`.
- [ ] **Step 5: Commit** with the message "Read each character, topic and jinx row's step from the repository".

### Task 2: The roadmap

**Files:**
- Create: `specs/roadmap.yaml`
- Modify: `specs/tracker.yaml`: remove `milestones`
- Modify: `apps/cli/src/progress.rs`: the roadmap loader
- Modify: `apps/cli/src/dashboard.rs`: read stages from the roadmap, not `tracker["milestones"]`

**Interfaces:**
- Consumes: `progress::rows`.
- Produces:
  - `pub struct Stage { pub id: String, pub en: String, pub zh: String, pub delivers: Text, pub exit: Text, pub done: bool, pub rows: Vec<String>, pub items: Vec<Item> }`.
  - `pub struct Item { pub id: String, pub en: String, pub zh: String, pub done: bool, pub needs: Vec<String> }`.
  - `pub struct Text { pub en: String, pub zh: String }`.
  - `pub fn roadmap(root: &Path, rows: &[Row]) -> Result<Vec<Stage>, Vec<String>>`.
  - `pub fn current(stages: &[Stage]) -> Option<&Stage>`: the first stage not done (D47).

- [ ] **Step 1: Write the failing tests:**
  - `an_unknown_row_in_the_roadmap_is_refused`: a stage naming `rows: [nosuch]` returns `Err` containing `nosuch`.
  - `a_row_in_two_stages_is_refused`.
  - `every_row_is_in_some_stage`: the real roadmap places all rows, 72 characters plus topics plus 3 jinxes.
  - `current_is_the_first_stage_not_done`.
- [ ] **Step 2:** Run them; they fail.
- [ ] **Step 3: Write `specs/roadmap.yaml`** with the stages of the design's table (M0 and Survey done).
  - **Tracking** holds the items `progress`, `roadmap`, `next`, `routine` and `dashboard-grid`.
  - **M1a** holds the items `branching` (D40), `manual-override` (D35, D37, D38) and `player-state`.
  - **M1b** holds the 7 slice characters and the topics `death-and-what-a-dead-player-can-and-cannot-do`, `executions-and-exile`, `nominations`, `drunkenness-and-poisoning` and `phases-of-a-day-and-a-night`.
  - **M2** is one stage per batch, named `M2-<n>`. The §6 groups come first: Pukka, Innkeeper, Fool; Zombuul, Mastermind; Philosopher, Barber, Pit-Hag; Vortox, Mathematician; Gossip, Savant, Cerenovus. The other characters are grouped by mechanism across the scripts (D45), from their ability lines in `roles.json`. Each batch's `delivers` names its mechanism. The batch list is this task's proposal, and the owner confirms it by merging (D47).
  - **M3**, **UI** and **Later**, and the remaining topics and the 3 jinxes rows, go in M3.
  - Every title and text has `en` and `zh`.
- [ ] **Step 4: Implement** the loader and `current`. Point the dashboard's milestones at the stages; the clock face shows stage ids.
- [ ] **Step 5:** Run the tests, `cargo dashboard` and `scripts/check`; all pass.
- [ ] **Step 6: Commit** with the message "Move the milestones into a roadmap of stages, rows and items".

### Task 3: `cargo next`

**Files:**
- Create: `apps/cli/src/next.rs`
- Modify: `apps/cli/src/main.rs`: a `next` subcommand
- Modify: `.cargo/config.toml`: the alias `next = "run --quiet --package clocktower-cli -- next"`
- Modify: `apps/cli/dashboard/strings.yaml`: role names and item phrases, in English and Chinese

**Interfaces:**
- Consumes: `progress::{rows, roadmap, current, Row, Stage, Step}`; the tracker's open questions.
- Produces:
  - `pub enum Role { Owner, Implementer, FixtureAuthor, Reviewer, Kernel }`.
  - `pub struct WorkItem { pub role: Role, pub subject: String, pub what: Text, pub why: Text, pub stage: String }`.
  - `pub fn next(root: &Path, rows: &[Row], stages: &[Stage], merged: &dyn Fn(&str) -> Option<bool>) -> Vec<WorkItem>`, where `merged(rule_id)` says whether the rule is implemented on `main`, or `None` if that cannot be read.
  - The CLI prints a table by default; `--json` prints `Vec<WorkItem>`; `--lang zh` prints the Chinese texts.

- [ ] **Step 1: Write the failing tests:**
  - `owner_items_come_first`.
  - `only_the_current_stage_and_the_next_are_ready`: a row of the stage after next is never listed.
  - `the_three_characters_after_the_current_stage_queue_their_findings` (D44).
  - `review_needs_the_implementation_on_main`:
    - `merged` gives `Some(false)`: no reviewer item;
    - `Some(true)`: a reviewer item;
    - `None`: no reviewer item, and one owner item explaining that `main` could not be read.
  - `fixtures_come_before_implementation`: a registered rule with no fixture gives a fixture-author item and no implementer item.
  - `a_kernel_item_waits_for_its_needs`.
  - `nothing_ready_says_it_waits_on_the_owner`.
- [ ] **Step 2:** Run them; they fail.
- [ ] **Step 3: Implement.** `merged` in the binary reads `git show main:<rule file>` and parses it as `Vec<Rule>`. A missing branch or file gives `None`.
- [ ] **Step 4:** Run the tests, `cargo next`, `cargo next --json` and `scripts/check`.
  - With today's repository, `cargo next` lists the owner's open questions (if any) and the Tracking stage's items as `kernel`.
  - It also lists the M1b characters' findings as owner items.
- [ ] **Step 5: Commit** with the message "Add cargo next: the ready work, by role, from the repository".

### Task 4: The dashboard shows the grid, the stages and the queue

**Files:**
- Modify: `apps/cli/src/dashboard.rs`: put `rows`, `stages`, `current` and the owner items of `next` into the page data
- Modify: `apps/cli/dashboard/index.html`: the stage list replaces the milestones, the grid replaces the finding cards, the queue shows owner items
- Modify: `apps/cli/dashboard/strings.yaml`: step names and the grid's labels
- Modify: `specs/tracker.yaml` (format comment): a question may carry `finding: <id>`, for a finding asked under D44

**Interfaces:**
- Consumes: Tasks 1 to 3.
- Produces: no new Rust interface; the page data gains `rows`, `stages`, `current` and `queue`.

- [ ] **Step 1: Write the failing test** `a_finding_question_must_name_a_known_finding`: a tracker question with `finding: nosuch.1` makes `build` return `Err`.
- [ ] **Step 2: Implement it, and the page changes, within D39.**
  - **The grid:** one row per character, topic or jinx, grouped by script. Its five step marks are small lozenges, filled in ink when reached and in brass at the row's current step. The row's pending findings are chips linked by line.
  - **The stage list:** done stages are dimmed, and the current stage is marked in brass.
  - **The queue:** owner items, answerable as now.
- [ ] **Step 3:** Run `cargo dashboard`, and view the page at 400 px and 1200 px in both languages and both themes (set `data-theme` by hand). Run `scripts/check`, then the D31 subagent check of the new string pairs.
- [ ] **Step 4:** Republish the artifact (slug `1718b372-21b4-40de-817f-6536dd2741ec`).
- [ ] **Step 5: Commit** with the message "Show the roadmap, the row grid and the owner's queue on the dashboard".

### Task 5: The vocabulary split (D46) and the `/next` routine (D42, D43)

**Files:**
- Create: `.claude/commands/next.md`
- Modify: `crates/rulesets/CLAUDE.md`, step 3: the vocabulary is `src/<script>/vocabulary/<character>.rs`, plus `common.rs`, re-exported by `vocabulary.rs`
- Modify: `.claude/agents/fixture-author.md`: it may read every file under `src/<script>/vocabulary/` and the script's `vocabulary.rs`
- Modify: `tests/CLAUDE.md`, last paragraph: the same
- Modify: `CLAUDE.md`, Commands and "Working on rules": `cargo next` and `cargo dashboard`, and a session starts with `/next`
- Modify: `specs/decisions.md`, Sequencing: the Tracking stage is built; next is M1a

**Interfaces:**
- Consumes: `cargo next --json`, `cargo dashboard`, the artifact's `answers` collection, `scripts/check`.
- Produces: the routine, the seven steps of the design written as instructions.
  - Up to four parallel helpers, through the Agent tool with `isolation: "worktree"`, each on a different row or item:
    - `general-purpose` for the implementer;
    - `fixture-author` and `rule-reviewer` for their roles.
  - Kernel items are done by the session itself, one at a time.
  - Only the session writes `decisions.md`, `tracker.yaml`, `roadmap.yaml` and the `- Ruling:` lines.
  - A pull request: push to the open session pull request if one exists (`gh pr list --author @me --state open --head 'claude/'`), otherwise open one.

- [ ] **Step 1: Write `next.md`** from the design's routine section, with the commands and tool names above.
- [ ] **Step 2: Make the document edits listed under Files.**
- [ ] **Step 3: Dry run.** In this session, follow `/next` up to step 4 (Choose) and check that the choice it produces is the Tracking stage's remaining work or M1a's first item, with nothing guessed.
- [ ] **Step 4:** Ask the owner, as multiple choice, whether `cargo next` and `cargo dashboard` join the pre-approved commands of D12. That is a change to `.claude/settings.json`, and it is the owner's call.
- [ ] **Step 5:** Run `scripts/check`, then commit with the message "Add the /next session routine and split vocabulary per character".

### Task 6: The language-difference window (D48)

Added 2026-12-12 at the owner's request.

**Files:**
- Modify: `apps/cli/src/dashboard.rs`: each pending finding carries its kind, impact, its English and Chinese excerpts (the quoted text of its `- English:` / `- Chinese:` lines, `absent` kept as absent), and its description in both languages.
- Modify: `specs/ruleset-registry/language-differences.md`: each finding in the owner's queue gets a `- 中文说明:` line, the Chinese of its plain-words description, checked by a Sonnet subagent against the English one.
- Modify: `apps/cli/dashboard/index.html`, `apps/cli/dashboard/strings.yaml`: the window.

**Interfaces:**
- Consumes: `next` owner items (the queue), `findings`.
- Produces: answers in the db collection `answers`, one doc per finding id: `{question: <finding id>, option: follow-en | follow-zh | align | open | adopt | reject, note, at}`.

- [ ] **Step 1: Failing tests:**
  - `a_queued_finding_without_a_chinese_description_is_refused`.
  - `a_finding_carries_both_excerpts_and_its_kind`.
  - `a_one_sided_finding_offers_adopt_reject_open`.
- [ ] **Step 2: Implement.** The window shows one finding at a time, with previous and next controls and a count. The English and Chinese excerpts sit side by side, stacked at 400 px, each labelled with its language. Below them: the description in the page's language, the impact, a link to the line, the choices as option buttons, a note field and Save. Answered findings show the saved choice. Within D39 and the frontend-design skill.
- [ ] **Step 3:** Run `cargo dashboard` and `scripts/check`; the controller looks at the page and runs the D31 check, then republishes.
- [ ] **Step 4: Commit** with the message "Rule on language differences in a window on the dashboard".
