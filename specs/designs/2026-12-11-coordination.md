# How the project is tracked and how sessions coordinate

Design, 2026-12-11. Agreed with the owner in conversation; to be approved before it is built.

Later decisions change parts of it: D50 ("leave open" means not yet), D51 (a session settles design questions itself after a subagent review) and the fix of 6.2 in `.claude/commands/next.md` (a session that fixes a row reverts that row's promotion). Where they differ, the decisions and the routine are current.

## Intent

The project runs only when the owner opens a session. There is no schedule. Each session should know at once what to do, do several independent things at the same time, and hand back one reviewable result. The owner's time goes to decisions only: rulings, design calls and merges. The tracker shows where the project really is and is never kept up by hand.

The structure is taken from how the owner's website (`qsdqsb.github.io`, `_plan/`) sorts and coordinates work: a roadmap of stages with exit criteria, a short queue of the owner's calls answered by tapping, and a fixed routine for each session. Its morning run is not taken.

## Goals

1. **A finish line.** The roadmap runs to a bilingual Storyteller interface for a live game, built on the Phase 1 engine. Phase 2 (propositions) and the advisory parts of Phase 3 are listed and not planned.
2. **A roadmap** of stages, each with what it delivers and an exit criterion that can be checked.
3. **A tracker that needs no upkeep.** One row per character (72), showing the step it has reached. Every step is read from the repository.
4. **A next-work list.** `cargo next` says what is ready, for whom.
5. **The owner's queue.** Open decision points, plus the language findings of the next characters, on the dashboard and asked as multiple choice in a session.
6. **A session routine.** Always the same steps, with parallel helpers and one pull request.

## Non-goals and anti-goals

- No scheduled or unattended run. No automatic merge.
- No tracker field anyone has to remember to update.
- Not many small pull requests: a pull request exists for version control and for parallel work.
- Picking work by convenience over roadmap order is not allowed.
- Parallel work must not break the separation of the three roles: implementer, fixture author and reviewer.
- No LLM, network or interface code in the core crates.

## Approaches

| | How a session picks its work | Trade-off |
| --- | --- | --- |
| **A. The repository decides** (chosen) | `cargo next` reads the repository and lists ready work with its role | The rules are written down, the roles are kept apart by the tool, and picking costs no tokens. It is less flexible for open-ended design work |
| B. A lead agent decides | An agent owns the plan, writes stage briefs and picks by judgement | More flexible, but it costs more each session and its picks are unchecked |
| C. Plan files only | Each session reads the roadmap and chooses by hand | Least to build, and least automatic |

The owner chose A and wants to be able to switch to B later. So the routine keeps "list what is ready", done by the tool, apart from "choose among it", done by the session. A lead agent could later take over the choosing step without anything else changing.

## The design

### The roadmap: `specs/roadmap.yaml`

It replaces the `milestones` list in `specs/tracker.yaml`, and the dashboard reads it. Each stage has an id, a title in English and Chinese (D31), what it delivers, its exit criterion, and the work items or characters it holds. Order is the order of the list. Proposed stages, to be confirmed in the plan:

| Stage | Delivers | Exit |
| --- | --- | --- |
| M0 | Sources pinned and compared | done |
| Survey | Community survey | done |
| Tracking | This design built: roadmap, tracker, `cargo next`, session routine | A session started on the routine picks and lands work with no hand steering |
| M1a: kernel | Branching (D40), manual override (D35, D37, D38), player state | Kernel tests for each; `execution-semantics.md` updated |
| M1b: first slice | Poisoner, Empath, Drunk, Spy, Recluse, Virgin, Scarlet Woman (D14), and the general-rules topics they depend on (death, execution, nomination, drunkenness and poisoning, night order) | All their rules reviewed, and change locality checked (`architecture.md` §6) |
| M2 | The other 65 characters, in batches grouped by mechanism across the three scripts (the owner's call); the §6 stress-test groups come first, and the plan proposes the batch list | Every character, topic and jinx row reaches "reviewed" |
| M3: Phase 1 acceptance | Full games for each script, replay, delivery modelled, the §12 checklist (with 72 per D21, bilingual per D31) | The §12 checklist ticked; human review per D13 |
| UI | A bilingual Storyteller interface for running a live game | Its own exit, set when it is designed |
| Later | Phase 2, Phase 3 advice, Phase 4 | Not planned |

### The tracker: one row per character

The steps, and how each is read from the repository, with nothing kept by hand:

| Step | Reached when | Read from |
| --- | --- | --- |
| 1. Findings ruled | No two-sided or conflict finding of the character is unruled | `language-differences.md` (`- Ruling:` lines, as the dashboard already reads) |
| 2. Registered | The character has registry entries, and none is `UNRESOLVED_RULING` | `specs/ruleset-registry/rules/` |
| 3. Fixtures | Every rule has at least one independent fixture | the ledger |
| 4. Implemented | Every rule is `IMPLEMENTED_UNVERIFIED` or beyond, with its gating fixtures passing | the ledger |
| 5. Reviewed | Every rule is `VERIFIED_AGAINST_CASES`, with the review recorded | the ledger |

A character can be at step 2 with an `UNRESOLVED_RULING` rule waiting on the owner; that shows as waiting, not as done.

**Rows and how a rule finds its row.** There are 72 character rows, a row for each general-rules topic of `language-differences.md`, and a row for each script's jinxes. A rule's row is its file: `rules/<script>/<character>.yaml`, `rules/general/<topic>.yaml`, `rules/<script>/jinxes.yaml`. A rule about an interaction lives in the file of the character whose page states it. No schema change is needed. Topic findings are queued with the stage that holds the topic.

**Kernel and interface items** are roadmap items, not rows. The session does each itself, one at a time and not through parallel helpers, because each changes the shared kernel. It brings any design question to the owner as multiple choice before building, and marks the item done in `roadmap.yaml` in the pull request that lands it.

**The current stage** is the first stage not marked done. A stage's checkable exits are computed. The session judges the exits that cannot be read from the repository, writes its reasons in the pull request, and marks the stage done there. The owner's merge is the confirmation (the owner's call).

On the dashboard this becomes a grid of the 72 characters grouped by script, one mark per step, with the current stage highlighted. It replaces the per-character finding cards, which move into each character's row.

### `cargo next`

It prints the ready work as a table, and as JSON with `--json`. Each item has a role, a subject, what to do, and why it is ready. Ready means the previous step is reached and the character is in the current stage or the stage after it.

| Role | Item |
| --- | --- |
| owner | A finding to rule; an open tracker question; a pull request to merge |
| implementer | Register the rules of a character whose findings are ruled; implement rules that have fixtures |
| fixture-author | Write fixtures for rules that are registered and have none |
| reviewer | Review rules that are implemented with passing fixtures |
| kernel | A roadmap item whose prerequisites are done |

Roadmap order decides the order of items.

**How the roles stay apart, with no record to keep.** Fixtures come before implementation in the pipeline, so a fixture author never sees the code. Review is offered only for rules whose implementation is already merged into `main`, so the reviewer always works in a later session than the implementer, as the `rule-reviewer` agent requires. A session whose helper's work fails `scripts/check` may fix the implementation itself; that makes it an implementer of that character, which only bars it from a review it could not be offered anyway. It never edits a fixture's expectations (CLAUDE.md).

### The owner's queue

It holds the open questions of `tracker.yaml`, and the unruled findings of the characters in the current stage and the next three in roadmap order. This changes D27: findings are queued ahead instead of waiting until registration. Both are shown on the dashboard, answerable there, and asked as multiple choice at the start of a session. A finding question is written in both languages: a short neutral statement of the difference, options, a recommendation, and a link to the passage, with no pinned text copied (D32).

### The session routine: `.claude/commands/next.md` (`/next`)

1. **Sync.** Read the dashboard's answers. Record each in `decisions.md` or on the registry entry, and mark it recorded. A ruling on a finding is recorded on the finding, as D17 asks: a `- Ruling:` line with the date, the reading chosen in English and Chinese, and the answer it came from. It becomes a numbered decision only when it sets a rule beyond that finding.
2. **Ask.** Any owner item still open goes to the owner as multiple choice, up to four, most blocking first.
3. **List.** `cargo next --json`.
4. **Choose.** Up to four items, each on a different character or kernel item, with no shared files, in roadmap order. This is the step a lead agent could take over later.
5. **Work.** Each item goes to a helper of its role in its own worktree: the implementer is a general agent, and `fixture-author` and `rule-reviewer` are the existing agents. One helper does one role on one subject. The session records which helper did which role per character, so that a reviewer is never the implementer.
6. **Land.** Merge the helpers' work into the session branch. Run `scripts/check`, the D31 language check of new pairs, `cargo dashboard`, and republish.
7. **Deliver.** If an earlier session's pull request is still open, push to its branch. Otherwise open one pull request for the session, with a short description. Merging is the owner's.

### Shared files, so that parallel helpers do not collide

- **Vocabulary** splits into one file per character, under `crates/rulesets/src/<script>/vocabulary/<character>.rs`, with the script's shared types in `vocabulary/common.rs`, all re-exported by the script's `vocabulary.rs`. This refines D8 (the owner's call). A fixture author may read every vocabulary file, which hold types only.
- **Only the session itself** writes `decisions.md`, `tracker.yaml`, `roadmap.yaml` and `language-differences.md` rulings, and assigns D-numbers. Helpers never do.
- **Registry and fixtures** are already one file per character, so they need no change.

## Decisions this records (to be numbered when written)

- **The finish line** is a bilingual Storyteller interface built on the Phase 1 engine; later phases are listed, not planned.
- **Coordination is by the repository** (A), with the choosing step separate so that a lead agent (B) can take it over.
- **One pull request per session**, continued if still open. Pull requests exist for version control and parallel work.
- **Findings are queued ahead** for the current stage and the next three characters, a change to D27.
- **M2 is batched by mechanism across the three scripts.**
- **Vocabulary is one file per character**, a refinement of D8.
- **Stage exits that cannot be read from the repository are judged by the session**, and the owner's merge confirms them.

## Calls this design makes (the owner can change them)

- A rule's row is its file path, as described under the tracker.
- The roles are kept apart by the pipeline's order and by offering review only after a merge, not by a stored record.
- Kernel items are done by the session itself, one at a time, with design questions asked first.
- A ruling lives on its finding, and becomes a numbered decision only when it is general.

## Left to the builder

- The exact output of `cargo next`.
- How the dashboard grid looks, within D39.
- The finding-question wording, checked as in D31.
- The number of characters queued ahead (three), and the number of parallel helpers (four), are this design's calls. The owner can change them.
