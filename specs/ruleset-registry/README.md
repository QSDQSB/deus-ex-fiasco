# Ruleset registry

The registry is the list of every mechanical rule the engine is meant to implement, each tied to the source that states it. Code and fixtures refer to rules by the ids defined here. The schema is `crates/harness/src/schema.rs`; unknown keys are refused.

## Sources

`sources.yaml` pins the sources and the version of the ruleset as a whole.

```yaml
rulesetVersion: 2026-12 # null until sources are pinned; no rule may be registered before that
sources:
  - id: wiki-example-page
    title: Title of the page
    authority: official # or guidance, or crosscheck
    url: address of the page
    version: the revision id of the page, or the retrieval date of a site without revisions
    retrieved: 2026-12-11
    sha256: hash of the committed text of that revision
```

The rules are pinned in English and in Chinese (`specs/decisions.md`, D15 and D16):

| Site | Language | What is pinned |
| --- | --- | --- |
| `wiki.bloodontheclocktower.com`, the official wiki | English | The full rule text, by page revision |
| `script.bloodontheclocktower.com`, the official script tool | English | Its data files: character ids, ability lines, night order, jinxes |
| `clocktower-wiki.gstonegames.com`, 钟楼百科, the official Chinese wiki | Chinese | The full rule text, by page revision |
| `ran.dogyupi.com`, 鱼皮血染钟楼助手, an unofficial tool | Chinese | Its copy of the character text, to compare with 钟楼百科 |

The text of every pinned source is committed under `specs/sources/` so that everyone, including agents with no network access, reads the same words. A wiki page is pinned to one revision, which has a permanent id; both wikis serve revisions through their MediaWiki API to a client that identifies itself. A site without revisions is pinned by retrieval date and content hash.

A page can change after it is pinned. Moving a pin means re-reading the source and rechecking every rule that cites it.

A pinned source carries one of three weights:

| Authority | Sources | Use |
| --- | --- | --- |
| `official` | From the two wikis: character pages of the three base scripts, the core rules and glossary, the night order of each script. The script tool's data | Rule entries cite these |
| `guidance` | Storyteller advice | Context for later decision assistance. A rule may not cite it, and the build refuses one that does |
| `crosscheck` | The ran.dogyupi.com copy of a text | Compared with the official text it was compiled from. A rule may not cite it, and the build refuses one that does |

Where a single page holds both rules and advice, pin it as `official` and cite only its rules sections by locator.

The Chinese and the English text of a rule should say the same thing. If they do not, that is a conflict, and neither wins by default: record the rule as `UNRESOLVED_RULING` naming both passages and raise it with the project owner at once (D17). A difference between a `crosscheck` copy and the official text it copies is recorded and reported in the same way.

Pinning a source, or moving a pin, is a decision for the project owner.

## Rules

Any `.yaml` file under `rules/` holds a list of entries. Group them as is convenient, normally one file per character under a directory per script.

```yaml
- id: TB-EXAMPLE-1 # stable; never reused for a different rule
  ruleset: tb
  title: One sentence saying what the rule does
  source:
    ref: wiki-example-page # an id from sources.yaml
    locator: where in the source, precisely enough to find again
    quote: the sentence the rule rests on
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

A local ruling that no official source states is recorded with `source: { houseRule: <name and version> }` instead of a reference. It is never described as official.

The statuses and what the build requires of each are in `specs/testing-standard.md`. The entry does not list its tests: fixtures name the rules they are evidence for, and `cargo ledger` joins the two.

Cite by locator and quote only the sentence a rule depends on; the full passage is in `specs/sources/`. That text is copyrighted and none of the sites declares an open licence. It is in this repository because the repository is private (`specs/decisions.md`, D6 and D16).
