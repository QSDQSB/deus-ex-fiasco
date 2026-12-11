import type { AnyRuleset } from '@clocktower/engine';
import {
  FixtureSchema,
  formatLedger,
  loadSuite,
  runConformance,
  runFixture,
  type Fixture,
} from '@clocktower/harness';
import { synthetic, type SyntheticState } from '@clocktower/harness/synthetic';
import { conformanceSuite } from '@clocktower/harness/vitest';
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { describe, expect, test } from 'vitest';

const root = new URL('../../..', import.meta.url).pathname;
const syntheticDir = join(root, 'packages/harness/synthetic');
const location = {
  root,
  registryDir: join(syntheticDir, 'registry'),
  fixturesDir: join(syntheticDir, 'fixtures'),
};
const rulesets = { synthetic };

const report = conformanceSuite('synthetic conformance', location, rulesets);

describe('ledger', () => {
  const row = (id: string) => report.rows.find((candidate) => candidate.id === id);

  test('an unimplemented rule is reported as UNSUPPORTED, never as a pass', () => {
    expect(row('SYN-GAP')).toMatchObject({ status: 'UNIMPLEMENTED', evidence: 'UNSUPPORTED' });
    expect(
      report.fixtures.find((fixture) => fixture.id === 'synthetic.thirteen-drops-to-zero'),
    ).toMatchObject({
      result: 'UNSUPPORTED',
      gating: false,
    });
  });

  test('evidence that is not independent does not verify a rule', () => {
    expect(row('SYN-ADJUDICATE')).toMatchObject({
      status: 'IMPLEMENTED_UNVERIFIED',
      evidence: 'PASS',
    });
    expect(report.notes).toEqual([]);
  });

  test('prints every rule with its status and evidence', () => {
    const text = formatLedger(report);
    expect(text).toContain('Ruleset version: synthetic-0');
    expect(text).toMatch(/SYN-GAP\s+UNIMPLEMENTED\s+UNSUPPORTED/);
    expect(text).toMatch(/SYN-AUTO\s+VERIFIED_AGAINST_CASES\s+PASS/);
  });
});

/** A harness that cannot fail proves nothing, so each check is shown to bite. */
describe('the harness catches', () => {
  const suite = loadSuite(location);
  const registered = new Set(suite.rules.map((rule) => rule.id));
  const fixture = (id: string): Fixture => {
    const found = suite.fixtures.find((candidate) => candidate.id === id);
    if (!found) throw new Error(`no fixture ${id}`);
    const { file: _file, ...rest } = found;
    return structuredClone(rest);
  };
  // Re-parsing proves the edited fixture is still well-formed, so the failure comes from the run.
  const run = (changed: Fixture, ruleset: AnyRuleset = synthetic) =>
    runFixture(FixtureSchema.parse(changed), ruleset, registered);

  test('an expectation the engine does not meet', () => {
    const changed = fixture('synthetic.run-down-and-choose');
    changed.steps[1]!.expect.events![0]!.payload = { by: 2, to: 2 };
    const result = run(changed);
    expect(result.result).toBe('FAIL');
    expect(result.failures[0]).toContain('step 1: events[0].payload.to: expected 2, got 1');
  });

  test('an event the fixture did not list', () => {
    const changed = fixture('synthetic.run-down-and-choose');
    changed.steps[1]!.expect.events!.pop();
    expect(run(changed).failures[0]).toContain('expected 1 item(s), got 2');
  });

  test('an input that should have been rejected', () => {
    const changed = fixture('synthetic.choice-rejects-illegal-input');
    changed.steps[1]!.input!.payload = { by: 2 };
    expect(run(changed).failures[0]).toContain('expected rejection, got acceptance');
  });

  test('a rule cited by the engine that is not in the registry', () => {
    const result = runFixture(
      fixture('synthetic.run-down-and-choose'),
      synthetic,
      new Set(['SYN-AUTO']),
    );
    expect(result.failures).toContain(
      'step 0: invariant: rule "SYN-CHOICE" is not in the registry',
    );
  });

  test('state that is not the fold of the event log', () => {
    let calls = 0;
    const drifting: AnyRuleset = {
      ...synthetic,
      // Depends on how often it has been called, so a rebuild disagrees with the live state.
      apply: (state, event) => ({
        ...synthetic.apply(state as SyntheticState, event),
        calls: ++calls,
      }),
    };
    expect(run(fixture('synthetic.run-down-and-choose'), drifting).failures).toContain(
      'step 0: invariant: state differs from the state rebuilt from the event log',
    );
  });

  test('a ruleset that does not exist', () => {
    expect(runFixture(fixture('synthetic.run-down-and-choose'), undefined, registered).result).toBe(
      'UNSUPPORTED',
    );
  });

  describe('a registry that claims more than its evidence', () => {
    const editedRegistry = (edit: (rules: string) => string, sources?: string) => {
      const dir = mkdtempSync(join(tmpdir(), 'clocktower-registry-'));
      cpSync(location.registryDir, dir, { recursive: true });
      const rules = join(dir, 'rules/synthetic.yaml');
      writeFileSync(rules, edit(readFileSync(rules, 'utf8')));
      if (sources !== undefined) writeFileSync(join(dir, 'sources.yaml'), sources);
      return runConformance({ ...location, registryDir: dir }, rulesets).violations;
    };
    const setStatus = (id: string, status: string) => (rules: string) =>
      rules.replace(new RegExp(`(- id: ${id}\\n[^]*?status: )\\w+`), `$1${status}`);

    test('verified without independent evidence', () => {
      expect(editedRegistry(setStatus('SYN-ADJUDICATE', 'VERIFIED_AGAINST_CASES'))).toEqual([
        'rule SYN-ADJUDICATE is VERIFIED_AGAINST_CASES without a passing independent fixture',
      ]);
    });

    test('implemented while its fixture does not pass', () => {
      const violations = editedRegistry((rules) =>
        setStatus(
          'SYN-GAP',
          'IMPLEMENTED_UNVERIFIED',
        )(rules).replace(
          /(- id: SYN-GAP\n[^]*)$/,
          '$1  implementation: packages/harness/synthetic/ruleset.ts\n',
        ),
      );
      expect(violations).toEqual([
        'rule SYN-GAP is IMPLEMENTED_UNVERIFIED but fixture synthetic.thirteen-drops-to-zero is UNSUPPORTED',
      ]);
    });

    test('implemented without naming where', () => {
      expect(editedRegistry(setStatus('SYN-GAP', 'IMPLEMENTED_UNVERIFIED'))).toContain(
        'rule SYN-GAP is IMPLEMENTED_UNVERIFIED but names no implementation',
      );
    });

    test('an unresolved ruling that does not say what is unresolved', () => {
      expect(editedRegistry(setStatus('SYN-GAP', 'UNRESOLVED_RULING'))).toEqual([
        'rule SYN-GAP is UNRESOLVED_RULING but does not say what is unresolved',
      ]);
    });

    test('rules registered before any source is pinned', () => {
      const violations = editedRegistry((rules) => rules, 'rulesetVersion: null\nsources: []\n');
      expect(violations).toContain('rules are registered but sources.yaml pins no rulesetVersion');
      expect(violations).toContain(
        'rule SYN-AUTO cites source "synthetic-rules", which is not in sources.yaml',
      );
    });

    test('a malformed entry', () => {
      const violations = editedRegistry((rules) =>
        rules.replace('title: The game ends at zero', 'tittle: x'),
      );
      expect(violations.some((violation) => violation.includes('rules/synthetic.yaml'))).toBe(true);
    });
  });
});
