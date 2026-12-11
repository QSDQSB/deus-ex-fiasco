# Ruleset registry

The registry is the list of every mechanical rule the engine is meant to implement, each tied to the source that states it. Code and fixtures refer to rules by the ids defined here. The schema is `packages/harness/src/schema.ts`.

## Sources

`sources.yaml` pins the authorities that rules may cite and the version of the ruleset as a whole.

```yaml
rulesetVersion: 2026-12 # null until sources are pinned; no rule may be registered before that
sources:
  - id: tb-almanac
    title: Trouble Brewing almanac
    version: the edition or revision that was read
    retrieved: 2026-12-11
    url: where it was obtained
    sha256: hash of the file, if there is one
```

Pinning a source is a decision for the project owner. Changing a pinned source means rechecking every rule that cites it.

## Rules

Any `.yaml` file under `rules/` holds a list of entries. Group them as is convenient, normally one file per character under a directory per script.

```yaml
- id: TB-EXAMPLE-1 # stable; never reused for a different rule
  ruleset: tb
  title: One sentence saying what the rule does
  source:
    ref: tb-almanac # an id from sources.yaml
    locator: where in the source, precisely enough to find again
    quote: the sentence the rule rests on
  timing: Preconditions, trigger and timing.
  required: [what must happen]
  permitted: [what the Storyteller may choose]
  forbidden: [what must not happen]
  adjudication: [what a human must judge]
  interactions: [exceptions and priorities against other rules, by id]
  status: UNIMPLEMENTED
  implementation: packages/rulesets/src/tb/example.ts # once the status claims one
  unresolved: What is open and why. # for UNRESOLVED_RULING
```

A local ruling that no official source states is recorded with `source: { houseRule: <name and version> }` instead of a reference. It is never described as official.

The statuses and what the build requires of each are in `specs/testing-standard.md`. The entry does not list its tests: fixtures name the rules they are evidence for, and `pnpm ledger` joins the two.

Cite by locator and quote only the sentence a rule depends on. The official texts are copyrighted; the registry points into them and does not reproduce them.
