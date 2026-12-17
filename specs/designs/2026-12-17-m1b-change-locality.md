# Change locality and regression stability, Trouble Brewing M1b to origin/main

The check the M1b exit asks for ("change locality checked", `architecture.md` §6: "Measure whether additions remain local and whether existing rules regress"). Measured on 2026-12-17 by a read-only helper of the coordinating session, at origin/main b6293b1; the session's call on it is D-proc-cross-character-edits. The scripts and per-commit outputs were working files and are not kept; the method below says how to measure again.

Measured read-only at origin/main = b6293b1. Range: 59acf7e (first TB implementation, 2026-12-12 10:47) to b6293b1 (2026-12-16). Nothing in the repository was edited. Builds ran from `git archive` copies outside the repository, each with its own target directory.

## Method

- Commits: every non-merge commit that touches `crates/rulesets/src/tb.rs` or `tb/state.rs` (41, including 59acf7e), plus every commit that touches `crates/{engine,domain,runtime}` (5 in range).
- Ruleset locality: for each commit I diffed tb.rs and state.rs with `-U0` and mapped each changed line to its enclosing function, and inside large functions to the match arm. Function spans came from brace counting, which is a heuristic. Each site was then classified by reading the diffs. Because tb.rs is one 4,312-line file holding every character (16 functions at 59acf7e, 78 now), file-level locality says nothing, so every judgement below is made per function or per match arm.
- Fixture changes: for every commit in range that modifies, renames or deletes a file under `tests/fixtures`, I parsed the old and new YAML. I compared `expect` steps, input and override steps, `setup` and `players` separately from metadata (provenance, assumptions, title, rules, notes). I normalized YAML booleans to "True" and "False" and ignored `note` keys.
- Registry: for every commit touching `specs/ruleset-registry/rules`, I compared each rule id's status before and after, looking for downgrades.
- **Regression replay** (run, not inferred): for each of 56 commits touching code, I ran `cargo ledger` twice. The *base* run used the parent commit with its own fixtures. The *cross* run used the commit's code and registry with the parent's fixtures. A fixture that passes in base and fails or reports UNSUPPORTED in cross is an earlier expectation that the commit broke.
- **Main replay** (run): `cargo ledger` at each of the 113 first-parent states of origin/main, from 72c2e33 (the first with TB fixtures) to b6293b1.

## 1. Kernel locality (engine, domain, runtime)

- **None of the 10 commits that added a character or a game mechanism in M1b and M1c changed the kernel.** Those commits are 59acf7e, 8028454, de93a04, 9856a5a, 9ce05a6, 7ba4eda, f2863ad, 8f2fb95, 1b5b5a4 and a322322. None of the later rule commits changed it either. `crates/domain` has 0 changed lines in the whole range.
- The net kernel diff from 59acf7e to origin/main is `engine/src/kernel.rs` and `ruleset.rs` +45/-9, and `runtime/src/lib.rs` +39. It comes from 5 commits:
  - **db426fb** (game loop, before 8028454) added a `Ruleset::withdrawn` hook to the kernel and both folds. Reason: Nominate and CloseNominations were pending together, and answering one left the other stuck. The commit message itself says "A kernel-contract change: flagged for the coordinator". It is the one case where a mechanism addition reached into the kernel. **ebe5f43** removed it (D71): the two prompts became one decision in the ruleset, so the net kernel change is zero. Seven fixtures were re-derived for this (see §3).
  - **6309dec** (D93, overrides) changed `Ruleset::manual_override` to return `EventDraft`s instead of bare events, so that override-caused consequences can cite rules. It is a trait-signature change, and the synthetic ruleset was updated with it. It comes from the override mechanism, not from a character.
  - **761e97a** (D38): the kernel now refuses an override whose `replaces` names a rule nothing on the branch cites. This is enforcement of an existing decision.
  - **0cb1993**: `Playable::restore` in the runtime (grimoire E1, resuming a saved game). This is tooling, not rules.
- Before the range, the kernel's branching (e8cfa61) and manual override (0ab3d93) were built from spec decisions D35-D54 on 12-12, before any TB character existed. They were designed ahead, as the spec intended. Only the override's draft shape (6309dec) had to change once TB used it.

## 2. Ruleset locality (function and match-arm level)

### M1c character commits

Totals for the 8 commits de93a04 to a322322, in tb.rs and state.rs: **+3131 / -316 lines; 54 new functions.** The 316 deleted lines break down as follows:

| Kind of deleted line | Lines | Share |
| --- | --- | --- |
| Inside an explicit `unsupported(...)` stop that an earlier implementer had placed at the interaction point | 127 | 40% |
| Comments | 57 | 18% |
| Exhaustive `Answer::X(_) => mismatched()` lists | 6 | 2% |
| Other (refactors, extractions, interaction logic) | 126 | 40% |

Additions are about 91% of all changed lines.

59acf7e (M1b: Poisoner, Empath, Drunk, Spy) is +728/-3, all new.

### Classification of touched sites

**(a) New code**

The bulk of every commit is new code: the new `*_turn` and `answer_*` functions, new state fields, new enum variants, and new `State` helpers.

**(b) Shared dispatch sites**

These are touched by every character commit, as expected:

- `apply` (one arm per event);
- `answer` (one arm per prompt);
- `night_step` (FIRST_NIGHT and OTHER_NIGHTS tables, and the `match character` that wakes characters);
- `step`, `start_step`, `answer_nomination`, `told`, `State::new`;
- the `Event`, `Prompt` and `Answer` enums.

Per commit, the dispatch edits are 45 to 246 lines.

One mechanical cross-cutting cost comes from the `wildcard_enum_match_arm` deny. Every new `Answer` variant must be added to every existing exhaustive "wrong answer" list inside other characters' `answer` arms and inside `answer_nomination`. That added 84 lines across the 8 M1c commits, 28 of them in 1b5b5a4 alone. origin/main has 85 such lines at 38 `mismatched()` sites. It is behaviour-free and compile-enforced, but it is an O(characters x prompts) edit into other characters' arms.

**(c) Edits to previously implemented characters' handlers or shared logic**

These are pervasive. I split them into three kinds.

**c1: filling a stop the earlier handler left at the exact interaction point.** This is the dominant kind: 127 of the 316 deleted lines, plus their replacement code. The earlier implementer stopped with `Step::Unsupported` naming the interaction, and the later commit replaces that stop with the rule. Examples:

| Commit | Function | Stop that was filled |
| --- | --- | --- |
| de93a04 | `poisoner_turn` | "The Poisoner chose the Recluse…" |
| de93a04 | `registered_to_empath` | Recluse stop |
| f2863ad | `investigator_turn` | "Recluse registering as a Minion to the Investigator is not implemented" |
| f2863ad | `imp_turn` | poisoned Soldier stop |
| f2863ad | `died` | Monk dies while protecting |
| f2863ad | `night_step` | Ravenkeeper stop; Monk protection ending at dawn |
| f2863ad | `monk_turn` | drunk or poisoned Monk |
| 8f2fb95 | `vote_step` | Butler stop |
| 8f2fb95 | `close_step` | Saint and Virgin stops |
| 1b5b5a4 | `imp_turn` | "Imp attacks the Mayor" stop replaced by the MayorWouldDie prompt |
| 1b5b5a4 | `close_step` | Mayor-win stop |
| 1b5b5a4 | `night_step` | Scarlet Woman told |
| 1b5b5a4 | `dusk` | +28 lines: Mayor's win checked before the dusk poison ends |
| 7ba4eda | `close_step` | three game-end and Poisoner-death stops replaced by a call to the new `died()` |
| 9ce05a6 | `day_step` | AwaitingVote stop |
| fd0142a | `poisoner_turn` | poisoned-Poisoner stop |
| 270ce8f | `day_step`, `tally` | mid-day threshold stop |
| 9da3687 | `died`, `undertaker_turn`, `virgin_step` | three random-simulation stops |

This is non-local by the strict definition: adding the Mayor edits the Imp's handler, and adding the Monk edits `died` and `night_step`. It is local in spirit, because the earlier code had marked the exact spot as a gap instead of guessing, and the edit replaces an UNSUPPORTED outcome rather than a committed one.

**c2: behaviour-preserving refactor or extraction in another character's code.**

| Commit | Change |
| --- | --- |
| de93a04 | The Empath's `registered_to_empath` became the shared `registered()`, `registration_context()` and `may_register_otherwise()` |
| 9856a5a | The Investigator's option building and checking (`investigator_turn` -9, `answer` Investigator arm -13) became `one_of_two_options` and `check_one_of_two` |
| 7ba4eda | `Choice.poisoner` renamed to `Choice.chooser` in the Poisoner's apply arms |
| 1b5b5a4 | `attacked()` used in `death_trigger_timing` and `new_imp_step` |
| 6309dec | `poisoned_by.is_some()` became `is_poisoned()` and `is_protected()` in 20 functions: every information character, the Imp, the Mayor, the Virgin, the Slayer, `close_step` and `dusk` |
| 0e49627 | `ravenkeeper_place_passed` became `place_passed` |
| a322322 | Baron-only `check_baron` became `check_type_counts` for every game |

The 6309dec row is the largest single non-local edit. Adding a second cause of poisoning (overrides) forced a touch on every handler because the poison check had been written inline. Its commit message states "No outcome changes; every fixture passes", and the replay confirms 0 changed fixture outcomes.

**c3: a change to an earlier character's committed behaviour.** All cases I found cite a recorded decision:

| Commit | Where | Decision |
| --- | --- | --- |
| 6d55400 | `investigator_turn` asks the Spy's Minion registration also when another Minion is in play | D79 |
| 16c96b2 | `chef_turn`, 66 lines, Chef told beforehand | D86 |
| 16c96b2 | `token_options` | D83 |
| 84d1bab | `chef_turn` | D101 YBD |
| 84d1bab | `imp_turn`, Mayor substitutes | D100 YBD |
| 68901ad | `washerwoman_turn`, `librarian_turn`, `investigator_turn`, `any_one_of_two` | D103 YBD |
| 4c21749 | `any_one_of_two`, `check_one_of_two`, washerwoman, librarian | D99-D101, later renumbered D104-D108 |
| 573673b | `token_options`, Ravenkeeper arm | D-rule-drunk-shown-any-townsfolk |
| 7f8a20e | `red_herring_rechoice` | D-rule-red-herring-rechoice-as-setup |
| c72dd22 | `died`: revises 9da3687's own D97 behaviour three minutes later | D97 |
| a322322 | The Fortune Teller's Red Herring is asked before night 1's CloseEyes, which changes the opening of every game that seats a Fortune Teller | D80; see §3 |
| de3c16c, 645e28e, b98ca39 | New rules that turned earlier placeholder refusals of overrides into acceptances | see §3 |

### Later commits

The 31 later commits are small: median about 20 lines changed in tb.rs. They are mostly c1 and c3 edits in `died`, `token_options`, `override_character`, `overridden` and the information turns. 0e49627, de3c16c, 645e28e and 1f09849 add new functions.

### Vocabulary

Earlier characters' vocabulary contracts were rarely changed:

- nominations.rs: ebe5f43 (D71);
- investigator.rs and slayer.rs: 6d55400 (D77-D81);
- drunk.rs and ravenkeeper.rs: 4c21749, 7d2c624, 202e4fe (Drunk rulings);
- fortuneteller.rs: 16c96b2, b111f2a.

## 3. Regression

### a) Run evidence: per-commit replay

I replayed 56 commits, comparing each commit's code against its parent's fixtures. The 7 M1c character and mechanism commits from de93a04 through 1b5b5a4 broke **no** earlier fixture:

| Commit | Earlier fixtures broken | Fixtures newly passing |
| --- | --- | --- |
| de93a04 | 0 | 21 |
| 9856a5a | 0 | 15 |
| 9ce05a6 | 0 | 9 |
| 7ba4eda | 0 | 15 |
| f2863ad | 0 | 16 |
| 8f2fb95 | 0 | 18 |
| 1b5b5a4 | 0 | 12 |

59acf7e and 8028454 also broke none (19 and 29 newly passing). The 15 D70 openings had been revised *before* 8028454 landed, see 5ecc564 below.

**7 commits did break earlier fixtures, 27 fixture results in all.** Each traces to a named decision or a newly implemented rule:

| Commit | Broken | Gating | Cause | Fixed by |
| --- | --- | --- | --- | --- |
| ebe5f43 | 7 | 6 | D71: nominations became one decision | 7cb6743, fixture-author; landed together on main in 13d8b8b |
| a322322 | 6 | 0 | D80 Red Herring opening (`tb.setup-{seven,ten,twelve,thirteen,fourteen,fifteen}-players-accepted`) | 8047733 |
| 84d1bab | 1 | 1 | D100 YBD (`tb.mayor.redirect-to-dead-player-nobody-dies`) | revised in the same commit |
| 68901ad | 9 | 9 | D103 YBD (Washerwoman, Librarian, Investigator self-mark) | revised, renamed or deleted in the same commit |
| de3c16c | 1 | 1 | Red Herring turns evil: the override refusal became an acceptance (`tb.override.alignment-red-herring-evil-refused`) | c911f16 deleted it and wrote a replacement |
| 645e28e | 2 | 2 | first-night character gained late (`tb.override.character-drunk-thinks-changed-only`, `...-refused-off-script-first-night-drunk`) | ca5db0b; 0df9018 had already deleted three stale refusals |
| b98ca39 | 1 | 1 | D-rule-drunk-may-think-fortune-teller (`tb.override.character-fortune-teller-during-night-one-refused`) | d923c96 |

On a322322: the commit message itself says these six "await revision". 8047733 fixed them by changing each setup's Fortune Teller to another Townsfolk, "so the counts and every expectation are unchanged". The fixtures were narrowed so that D80 does not apply; they were not re-derived with the new opening.

Four of these 7 are additions that changed earlier asserted outcomes: a322322, de3c16c, 645e28e and b98ca39. Three of those four (all but a322322) overturned *placeholder* refusals that 0287fb7 ("Refuse what overrides cannot yet resolve") had deliberately put in place. The other three (ebe5f43, 84d1bab, 68901ad) are design or house-rule decisions applied to existing behaviour.

### b) Run evidence: main replay

At all **113 first-parent states of origin/main** (72c2e33 to b6293b1), the ledger reports **0 violations and 0 failing gating fixtures**.

Only one main state made an *existing, unchanged* fixture stop passing: a81cbe8 (the merge of a322322, 2026-12-12 15:01:40). Those were the six non-gating setup fixtures above, repaired by 6b783b9 one minute later. In every other case the fixture revision landed on main together with, or before, the behaviour change.

Caveat: "gating" depends on statuses. A fixture is held to passing only once all its rules claim an implementation. In the range, no status ever dropped to UNIMPLEMENTED, so no fixture was taken out of gating by demotion.

### c) Fixture files modified (not added) across the range

- 34 commits modified or deleted existing fixture files: 142 file changes in total.
- 76 of those changes are metadata or notes only (provenance, assumptions, rules, title, notes). They include the 817f2a5 D99-D103 to D104-D108 renumber and the 3d3cdca YAML quoting change, which its message calls "format only".
- 59 changes in 16 commits altered steps, expectations, setup or players. 7 files were deleted.

Every steps or expectation change, with its stated reason:

| Commit | Files | Reason |
| --- | --- | --- |
| 5ecc564 | 15 M1b fixtures (all Empath, Poisoner, Spy and drunkenness fixtures of the first slice) | D70: game opens at dusk; fixture-author; "nothing after the opening was changed" |
| 7cb6743 | 7 | D71: one nominations decision; fixture-author |
| 20dc22f | 1 (Chef told beforehand) | Ended the fixture before a step the source does not settle; fixture-author |
| 276a1c2 | 1 (`librarian-spy-may-be-marked-outsider`) | D76: dropped the refusal of a Townsfolk Spy registration |
| 6295269 | 2 | D75: setups the count table allows (setup and players changed) |
| 8047733 | 6 | D80: setup only, Fortune Teller removed; see §3a |
| 6307b59 | 1 (`alignment-poisoned-new-imp…`) | **Fixture error found by an implementer's report:** the fixture skipped the Undertaker's wake, against TB-UNDERTAKER-NOTHING-TO-LEARN; revised by the fixture-author agent |
| a38898b | 5 override fixtures | GameWon citations "as D94 orders them" |
| 84d1bab | 1 | D100 YBD |
| 68901ad | 7 changed or renamed, 2 deleted | D103 YBD |
| 7d90afb | 6 | Assertions strengthened at the rule reviewer's request |
| c911f16 | 1 deleted and replaced | Red Herring override now accepted |
| 097e1ff | 2 | Assert the seats offered, not the order of characters |
| 82e9330 | 1 deleted | Replaced under D108 with a new id |
| 9d0a1e7 | 1 | Interim ruling replaced by D-rule-drunk-shown-any-townsfolk |
| 0df9018 | 3 deleted | Stale refusals re-derived as acceptances |
| ca5db0b | 2 | D-rule-first-night-ability-only-at-its-place |
| d923c96 | 1 | D-rule-drunk-may-think-fortune-teller |
| 55dde5b | 1 | D-rule-chef-told-beforehand-stands |

No expectation was edited by an implementation commit to turn a test green without a stated decision. 84d1bab and 68901ad carry fixture revisions inside the implementing commit, but both commits attribute them to the fixture-author agent.

The implementer's own `crates/rulesets/tests/tb_stops.rs` lost or rewrote its stop assertions as features landed in 14 commits. For example, 6d55400 deleted 54 lines: "the two tb_stops checks that asserted the removed refusals". cc1392f updated `tb_override.rs`. These are implementer tests, not independent fixtures.

### d) Registry status downgrades

There were 14 downgrade events on 12 rules, all from VERIFIED_AGAINST_CASES to IMPLEMENTED_UNVERIFIED, and none to UNIMPLEMENTED.

| Commit | Rules | Reason |
| --- | --- | --- |
| 16c96b2 | TB-FORTUNETELLER-RED-HERRING-SETUP | D83, "meaning changed" |
| 9da3687 | TB-IMP-SELF-KILL, TB-UNDERTAKER-NOTHING-TO-LEARN, TB-VIRGIN-LOSES-ABILITY, TB-DRUNK-IS-THE-DRUNK | Stops resolved (D97, D98, Drunk thinking they are the Virgin) |
| c2f550d | GEN-OVERRIDE-SET-ALIGNMENT | **because TB-FORTUNETELLER-RED-HERRING-TURNS-EVIL was implemented** |
| 5f738c8, ff3d3f8, c02b262 | GEN-OVERRIDE-SET-CHARACTER, three times | D102; first-night decision |
| 785a523 | TB-DRUNK-BELIEF-SCOPE, GEN-ABILITY-NEW-CHARACTER-FIRST-NIGHT | Owner rulings |
| 5ef3cdc | TB-FORTUNETELLER-RED-HERRING-TURNS-EVIL | D-rule |
| c293b22 | GEN-ALIGN-LEARNS-CHANGE | D-rule reading |
| b27a49a | GEN-OVERRIDE-ACT | **because RecordRuling was added** |

So two downgrades were caused directly by a later addition (c2f550d and b27a49a). The rest come from decisions or from stops being resolved. Of the M1b slice, Poisoner, Spy, Recluse, Virgin and Scarlet Woman entries are all VERIFIED at origin/main except TB-VIRGIN-LOSES-ABILITY's earlier dip. The Empath has 2 UNIMPLEMENTED out-of-scope rules, and the Drunk has 1 IMPLEMENTED_UNVERIFIED (TB-DRUNK-SELF-SHOWN-OTHER-TOWNSFOLK).

## 4. Shared primitives: extracted or designed ahead?

Most primitives were **extracted when a second tested consumer arrived**:

| Primitive | Where it started | Extracted or generalized when |
| --- | --- | --- |
| Registration | `registered_to_empath`, Empath only (59acf7e) | Chef and Investigator arrived: `registered`, `registration_context`, `may_register_otherwise`; `State::registered_alignment` generalized from Spy-only to any player (de93a04). Washerwoman and Librarian: `registered_character` (9856a5a) |
| Information "one of two" constraint | Investigator, written inline | Washerwoman and Librarian: `one_of_two_options`, `any_one_of_two`, `check_one_of_two` (9856a5a). YBD exclusions later added inside them (68901ad, 4c21749) |
| Death | `close_step` wrote `Died` inline for executions | The Imp's kill became the second death source: `died()` (7ba4eda), which then gathered Monk end (f2863ad), Butler master end (8f2fb95), Red Herring end (a322322), win checks and the Scarlet Woman |
| Scheduled choices | `Choice { poisoner }` | Monk, Imp and Butler choices: `Choice { chooser }` (7ba4eda) |
| Death-trigger timing | Ravenkeeper: `death_trigger`, `death_trigger_timing`, `ravenkeeper_place_passed` (f2863ad, ae8ede3) | New first-night characters: `place_passed(order, character)` (0e49627) |
| Poisoning and drunkenness malfunction | `poisoned_by` field and `wakes_as()` (Drunk's perceived character, 59acf7e); `poisoned()` helper (9856a5a) | Overrides became a second cause: `is_poisoned()` and `is_protected()` (6309dec) |
| Protection | `protected_by` (Monk, partly in 7ba4eda "as far as one Imp fixture needs") | `ProtectionEnded` (f2863ad); `protected_by_override` and `is_protected()` (6309dec) |

The late extraction of the poisoning primitive is why 6309dec had to touch 20 functions. Under "extract only at the second use", the second use (override poison) arrived late and the cost was paid then.

Designed ahead:

- **Kernel branching and manual override** (e8cfa61, 0ab3d93), from spec decisions, before any character existed.
- **The `Ruleset::withdrawn` hook** (db426fb), built for one mechanism and removed within about 2 hours (ebe5f43, D71).
- **Shared vocabulary types** (`RegistrationContext` in common.rs; the `DeathTriggerTiming` prompt from the "how abilities work" registration 5871470), written before implementation by the registry-then-vocabulary process. These are data contracts, not logic.
- **Night-order tables**, taken from the pinned night sheet.

I found no generic ability language or conflict solver. The `night_step` order is a plain table plus explicit per-character exceptions, for example the Imp and new-Imp check, the Scarlet Woman told, and a dead Ravenkeeper woken.

## Verdict

**Kernel locality: holds.** No character addition touched engine, domain or runtime. The one mechanism that did (db426fb, nominations) was flagged and reverted into the ruleset. The remaining kernel changes are the override contract (6309dec, 761e97a) and resume tooling (0cb1993), +75/-9 lines net over the whole range.

**Regression stability: holds, and this was run, not inferred.** Every one of the 113 main states passes all gating fixtures with zero ledger violations. The per-commit replay shows that the character additions de93a04 to 1b5b5a4 broke no earlier fixture. Every expectation change across the range (59 file changes in 16 commits) is tied to a recorded decision or a documented fixture error, and was made through the fixture-author role.

Caveats that count against "additions stayed local":

1. **At the function level, additions routinely edit other characters' handlers and shared logic.** By far the commonest edit replaces an explicit Unsupported stop that the earlier handler left at the interaction point (127 deleted stop lines in M1c alone). Examples: Mayor into `imp_turn`; Recluse into `investigator_turn` and `poisoner_turn`; Monk into `died` and `night_step`; Saint and Virgin into `close_step`. Trouble Brewing's characters are defined by interactions, so true per-character locality was never achievable. The honest-stop pattern makes these edits safe rather than absent.
   - `crates/rulesets/CLAUDE.md` says "Adding a character should touch its own module … If it forces edits to another character … stop and tell the user". In practice there is one module for all of TB (`tb.rs`), and the commit messages do not record raising these cross-character edits, apart from the kernel hook in db426fb. That is a mismatch between the guidance and the practice.
2. **The wildcard-arm ban makes every new Answer variant edit other characters' answer arms.** That is 84 lines in M1c, and 85 lines at 38 sites at origin/main. The edits are mechanical and safe, but they are non-local.
3. **A late primitive forced a 20-function edit.** Overrides as a second poison cause required 6309dec. It was behaviour-preserving, confirmed by the replay.
4. **Four additions changed earlier asserted outcomes.** These are a322322, de3c16c, 645e28e and b98ca39; in three, the earlier outcome was a deliberate placeholder refusal of an override. Two VERIFIED rules were downgraded because of a later addition (GEN-OVERRIDE-SET-ALIGNMENT, GEN-OVERRIDE-ACT).
   - The a322322 repair narrowed six setup fixtures by removing the Fortune Teller instead of re-deriving their opening. It is the only case where existing, unchanged fixtures failed on main, for about 1 minute, non-gating.
5. **Several branch-internal intermediate states were red.** The parents of 8028454, 6d55400, 16c96b2 and c72dd22 had ledger violations, and 5fa086f^ did not compile. ebe5f43 itself broke 6 gating fixtures until 7cb6743. None of these reached a main state.
6. **"Gating" is relative to status claims.** UNIMPLEMENTED rules' fixtures may fail without failing the build. No downgrade to UNIMPLEMENTED occurred, so this was not used to hide a regression.

Overall, the M1b stage-exit claim "change locality checked" is supported for the kernel and for regression stability. For ruleset locality it is supported only in the weaker sense: additions were local in intent and safe, but not confined to the added character's code.
