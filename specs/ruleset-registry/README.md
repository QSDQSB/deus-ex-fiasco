# Ruleset registry

The registry is the list of every mechanical rule the engine is meant to implement, each tied to the source that states it. Code and fixtures refer to rules by the ids defined here. The schema is `crates/harness/src/schema.rs`; unknown keys are refused.

## Sources

`sources.yaml` pins the sources and the version of the ruleset as a whole. It is written by `cargo pin` from `pin-plan.yaml`, the list of what to pin; do not edit it by hand.

```yaml
rulesetVersion: "2026-12-11" # no rule may be registered while this is null
sources:
  - id: en-wiki-washerwoman
    title: "Washerwoman"
    authority: official # or guidance, crosscheck or inferred
    language: en # or zh
    url: the permanent address of the pinned version
    version: the revision id of the page, or what else identifies the text of a site without revisions
    retrieved: 2026-12-11
    file: specs/sources/en-wiki/washerwoman.wiki
    sha256: hash of that file
```

The rules are pinned in English and in Chinese (`specs/decisions.md`, D15 and D16):

| Site | Language | What is pinned |
| --- | --- | --- |
| `wiki.bloodontheclocktower.com`, the official wiki | English | The full rule text, by page revision |
| `script.bloodontheclocktower.com`, the official script tool | English | Its data files: character ids, ability lines, night order, jinxes |
| `clocktower-wiki.gstonegames.com`, 钟楼百科, the official Chinese wiki | Chinese | The full rule text, by page revision |
| `ran.dogyupi.com`, 鱼皮血染钟楼助手, an unofficial tool | Chinese | Its copy of the character text, to compare with 钟楼百科 |

The text of every pinned source is committed under `specs/sources/` so that everyone, including agents with no network access, reads the same words. The build recomputes each file's hash, so a source edited after pinning fails it.

| Directory | Source id | Holds |
| --- | --- | --- |
| `specs/sources/script-tool/` | `script-tool-roles`, `-jinxes`, `-nightsheet` | The script tool's JSON data, as served |
| `specs/sources/en-wiki/` | `en-wiki-<slug>` | Wikitext of the pinned revision of an English wiki page |
| `specs/sources/zh-wiki/` | `zh-wiki-<slug>` | Wikitext of the pinned revision of a 钟楼百科 page |
| `specs/sources/zh-ran/` | `zh-ran-<slug>` | Visible text of a ran.dogyupi.com character page |
| `specs/sources/en-inferred/` | `en-inferred-<slug>` | English this repository inferred from Chinese passages the English text lacks (D25). Written here, not fetched |

A character's slug is its id in the script tool's data (`washerwoman`, `fortuneteller`), the same in all three directories, so the texts about one character are found by name. A wiki page is pinned to one revision, which has a permanent id; both wikis serve revisions through their MediaWiki API to a client that identifies itself. A site without revisions is pinned by retrieval date and content hash.

A page can change after it is pinned. `cargo pin` fetches everything in the plan again at its current version; the diff shows which texts moved. Moving a pin means re-reading the source and rechecking every rule that cites it. When a Chinese page moves, the English inferred from it must be inferred again: each inferred file records the hash of the Chinese text it was read from, and `cargo pin` refuses it until it matches.

A pinned source carries one of three weights:

| Authority | Sources | Use |
| --- | --- | --- |
| `official` | From the two wikis: character pages of the three base scripts, the core rules and glossary, the night order of each script. The script tool's data | Rule entries cite these |
| `guidance` | Storyteller advice | Context for later decision assistance. A rule may not cite it, and the build refuses one that does |
| `crosscheck` | The ran.dogyupi.com copy of a text | Compared with the official text it was compiled from. A rule may not cite it, and the build refuses one that does |
| `inferred` | English written in this repository from a Chinese passage the English text lacks; the entry names that Chinese source as `inferredFrom` | A rule may cite it as `source` only together with that Chinese passage as `sourceZh` (D25) |

Where a single page holds both rules and advice, pin it as `official` and cite only its rules sections by locator.

The Chinese and the English text of a rule should say the same thing. If they do not, that is a conflict, and neither wins by default: record the rule as `UNRESOLVED_RULING` naming both passages and raise it with the project owner at once (D17). A difference between a `crosscheck` copy and the official text it copies is recorded and reported in the same way.

`language-differences.md` is the comparison of all pinned pairs made right after pinning (D23): every candidate difference found, with both passages quoted. Read the entries for a character before registering its rules. An item there is open until the project owner has ruled on it.

Pinning a source, or moving a pin, is a decision for the project owner.

## Rules

Any `.yaml` file under `rules/` holds a list of entries. Group them as is convenient, normally one file per character under a directory per script.

```yaml
- id: TB-EXAMPLE-1 # stable; never reused for a different rule
  ruleset: tb
  title: One sentence saying what the rule does
  source: # the English passage
    ref: en-wiki-example # an id from sources.yaml
    locator: where in the source, precisely enough to find again
    quote: the sentence the rule rests on
  sourceZh: # the Chinese passage; added once it has been compared with the English one
    ref: zh-wiki-example
    locator: where in the source
    quote: the sentence
  timing: Preconditions, trigger and timing.
  required: [what must happen]
  permitted: [what the Storyteller may choose]
  forbidden: [what must not happen]
  adjudication: [what a human must judge]
  interactions: [exceptions and priorities against other rules, by id]
  status: UNIMPLEMENTED
  implementation: crates/rulesets/src/tb/example.rs # once the status claims one
  unresolved: What is open and why. # for UNRESOLVED_RULING
  review: # for VERIFIED_AGAINST_CASES
    by: agent # or human
    reviewer: rule-reviewer
    basis: What was compared with what.
```

A rule whose situation the ruleset cannot reach carries `outOfReach` (D-proc-out-of-reach-rules):

```yaml
  outOfReach:
    kind: refused # or script
    because: How the situation is closed off.
    closedBy: [GEN-TYPE-SIX-TYPES] # registered, implemented rules that close it off
    witnesses: [tb.types-traveller-in-setup-refused] # required for refused
```

`script` means the pinned rules of the script leave no way for it to arise. `refused` means the engine refuses the way in, at setup or by override, because what it needs is not built: a gap, stopped at its entry point. Witnesses are independent, gating, passing fixtures that show the refusal. The mark is written by a coordinating session and reviewed by a subagent; it claims no implementation, no fixture may cite the marked rule, and it is never evidence: the ledger shows it beside an evidence of `UNTESTED`. When the way in is built, the mark is removed and the rule goes through the roles.

A general rule (a file under `rules/general/`) that applies to more than one script keeps one entry and one text. Its own `ruleset`, `status`, `implementation`, `unresolved`, `review` and `outOfReach` are its evidence in that script, and `alsoIn` holds the same fields for each further script (D-arch-general-rules-per-script):

```yaml
  alsoIn:
    - ruleset: bmr
      status: UNIMPLEMENTED # with implementation, unresolved, review and outOfReach as for the rule's own script
```

The build holds each script to its own claim: a fixture is evidence only for the script it runs in, and may cite a general rule only in a script the rule applies to. The ledger shows the rule once per script (`GEN-… in bmr`), and the tracker gives the topic a row in each further script, `<script>-<topic>`, which a stage of `specs/roadmap.yaml` must hold. Only a general rule may list `alsoIn`, and a script at most once. A general rule of one further script alone (GEN-TYPE-BMR-CHARACTERS) has that script as its own `ruleset` and names it in its id, and its row is that script's (D-arch-bmr-foundation).

`source` must be an official or inferred English text and `sourceZh` an official Chinese one; the build refuses either in the wrong language. A rule citing inferred English must cite, as `sourceZh`, the Chinese source that English was inferred from; locate both by the finding id that heads the passage in the inferred file. The ledger shows what each rule rests on:

| Ledger | Meaning |
| --- | --- |
| `en+zh` | Both passages are cited and say the same |
| `en only` | Nobody has yet compared the two texts for this rule (D22) |
| `zh (en inferred)` | The English text is silent, so the rule cites the Chinese passage and the English inferred from it (D25) |
| `house rule` | A local ruling |

If the two texts both speak and differ, the rule is `UNRESOLVED_RULING` until the project owner rules; the ruling is then recorded in `specs/decisions.md` and on the entry.

A local ruling that no official source states is recorded with `source: { houseRule: <name and version> }` instead of a reference. It is never described as official.

The statuses and what the build requires of each are in `specs/testing-standard.md`. The entry does not list its tests: fixtures name the rules they are evidence for, and `cargo ledger` joins the two.

Cite by locator and quote only the sentence a rule depends on; the full passage is in `specs/sources/`. That text is copyrighted and none of the sites declares an open licence. It is in this repository because the repository is private (`specs/decisions.md`, D6 and D16).
