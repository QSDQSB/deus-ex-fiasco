# Ruleset registry

The registry is the list of every mechanical rule the engine is meant to implement, each tied to the source that states it. Code and fixtures refer to rules by the ids defined here. The schema is `crates/harness/src/schema.rs`; unknown keys are refused.

## Sources

`sources.yaml` pins the sources and the version of the ruleset as a whole.

```yaml
rulesetVersion: 2026-12 # null until sources are pinned; no rule may be registered before that
sources:
  - id: wiki-example-page
    title: Title of the page
    authority: official # or guidance
    url: address of the page
    version: the revision id of the page
    retrieved: 2026-12-11
    sha256: hash of the committed text of that revision
```

The sources are pages of the official wiki. Each is pinned to one revision, which has a permanent id, and the text of that revision is committed under `specs/sources/` so that everyone, including agents with no network access, reads the same words. The wiki serves revisions through its MediaWiki API to a client that identifies itself; ordinary page requests are refused.

A page can change after it is pinned. Moving a pin to a newer revision means re-reading the page and rechecking every rule that cites it.

Two kinds of page are pinned, and they do not carry the same weight:

| Authority | Pages | Use |
| --- | --- | --- |
| `official` | Character pages of the three base scripts; the core rules and glossary; the night order of each script | Rule entries cite these |
| `guidance` | Storyteller advice | Context for later decision assistance. A rule may not cite it, and the build refuses one that does |

Where a single page holds both rules and advice, pin it as `official` and cite only its rules sections by locator.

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

Cite by locator and quote only the sentence a rule depends on; the full passage is in `specs/sources/`. That text is copyrighted and carries no open licence. It is in this repository because the repository is private (`specs/decisions.md`, D6).
