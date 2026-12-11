import { existsSync } from 'node:fs';
import { join } from 'node:path';
import type { FixtureResult, RuleStatus } from '@clocktower/domain';
import type { AnyRuleset } from '@clocktower/engine';
import { loadSuite, type SuiteLocation } from './load.ts';
import { runFixture, type FixtureRun } from './run-fixture.ts';

export interface FixtureReport extends FixtureRun {
  readonly id: string;
  readonly file: string;
  readonly rules: readonly string[];
  readonly independent: boolean;
  /**
   * True once every rule the fixture is evidence for claims an implementation.
   * Only then must it pass; before that it documents expected behaviour.
   */
  readonly gating: boolean;
}

export interface LedgerRow {
  readonly id: string;
  readonly ruleset: string;
  readonly title: string;
  readonly status: RuleStatus;
  /** The worst result among the rule's fixtures, or UNTESTED if it has none. */
  readonly evidence: FixtureResult;
  readonly fixtures: readonly FixtureReport[];
}

export interface ConformanceReport {
  readonly rulesetVersion: string | null;
  readonly rows: readonly LedgerRow[];
  readonly fixtures: readonly FixtureReport[];
  /** Reasons the registry, the fixtures and the code disagree. Any violation fails the build. */
  readonly violations: readonly string[];
  /** Things a human reviewer should look at. These never fail the build. */
  readonly notes: readonly string[];
}

const claimsImplementation = (status: RuleStatus): boolean =>
  status === 'IMPLEMENTED_UNVERIFIED' || status === 'VERIFIED_AGAINST_CASES';

function duplicates(ids: readonly string[]): string[] {
  const seen = new Set<string>();
  return [...new Set(ids.filter((id) => seen.size === seen.add(id).size))];
}

/**
 * Run every fixture and hold the registry to its own claims. A rule's status is
 * a claim about evidence, and this is where the claim is checked: a status the
 * fixtures do not support is a violation, not a warning.
 */
export function runConformance(
  location: SuiteLocation,
  rulesets: Readonly<Record<string, AnyRuleset>>,
): ConformanceReport {
  const suite = loadSuite(location);
  const violations = [...suite.problems];
  const notes: string[] = [];
  const rulesById = new Map(suite.rules.map((rule) => [rule.id, rule]));
  const sourceIds = new Set(suite.sources.sources.map((source) => source.id));

  for (const id of duplicates(suite.rules.map((rule) => rule.id))) {
    violations.push(`rule ${id} is registered more than once`);
  }
  for (const id of duplicates(suite.fixtures.map((fixture) => fixture.id))) {
    violations.push(`fixture id ${id} is used more than once`);
  }
  if (suite.rules.length > 0 && suite.sources.rulesetVersion === null) {
    violations.push('rules are registered but sources.yaml pins no rulesetVersion');
  }

  for (const rule of suite.rules) {
    if ('ref' in rule.source && !sourceIds.has(rule.source.ref)) {
      violations.push(
        `rule ${rule.id} cites source "${rule.source.ref}", which is not in sources.yaml`,
      );
    }
    if (claimsImplementation(rule.status)) {
      if (rule.implementation === undefined) {
        violations.push(`rule ${rule.id} is ${rule.status} but names no implementation`);
      } else if (!existsSync(join(location.root, rule.implementation))) {
        violations.push(
          `rule ${rule.id} names an implementation that does not exist: ${rule.implementation}`,
        );
      }
    }
    if (rule.status === 'UNRESOLVED_RULING' && rule.unresolved === undefined) {
      violations.push(`rule ${rule.id} is UNRESOLVED_RULING but does not say what is unresolved`);
    }
  }

  const registered = new Set(rulesById.keys());
  const fixtures: FixtureReport[] = suite.fixtures.map((fixture) => {
    for (const id of fixture.rules) {
      const rule = rulesById.get(id);
      if (!rule) {
        violations.push(`fixture ${fixture.id} cites rule ${id}, which is not registered`);
      } else if (rule.ruleset !== fixture.ruleset) {
        violations.push(
          `fixture ${fixture.id} is for ${fixture.ruleset} but cites ${id} of ${rule.ruleset}`,
        );
      }
    }
    return {
      id: fixture.id,
      file: fixture.file,
      rules: fixture.rules,
      independent: fixture.provenance.independent,
      gating: fixture.rules.every((id) => {
        const rule = rulesById.get(id);
        return rule !== undefined && claimsImplementation(rule.status);
      }),
      ...runFixture(fixture, rulesets[fixture.ruleset], registered),
    };
  });

  const rows: LedgerRow[] = suite.rules.map((rule) => {
    const own = fixtures.filter((fixture) => fixture.rules.includes(rule.id));
    const evidence: FixtureResult =
      own.length === 0
        ? 'UNTESTED'
        : ((['FAIL', 'UNSUPPORTED'] as const).find((result) =>
            own.some((fixture) => fixture.result === result),
          ) ?? 'PASS');
    const passing = own.filter((fixture) => fixture.result === 'PASS');

    if (claimsImplementation(rule.status)) {
      for (const fixture of own) {
        if (fixture.gating && fixture.result !== 'PASS') {
          violations.push(
            `rule ${rule.id} is ${rule.status} but fixture ${fixture.id} is ${fixture.result}`,
          );
        }
      }
    }
    const independentPass = passing.some((fixture) => fixture.gating && fixture.independent);
    if (rule.status === 'VERIFIED_AGAINST_CASES' && !independentPass) {
      violations.push(
        `rule ${rule.id} is VERIFIED_AGAINST_CASES without a passing independent fixture`,
      );
    }
    if (rule.status === 'IMPLEMENTED_UNVERIFIED' && independentPass) {
      notes.push(
        `rule ${rule.id} has passing independent evidence and can be reviewed for VERIFIED_AGAINST_CASES`,
      );
    }
    if (rule.status === 'UNIMPLEMENTED' && own.length > 0 && passing.length === own.length) {
      notes.push(
        `rule ${rule.id} is UNIMPLEMENTED yet all its fixtures pass; its status may be out of date`,
      );
    }
    return {
      id: rule.id,
      ruleset: rule.ruleset,
      title: rule.title,
      status: rule.status,
      evidence,
      fixtures: own,
    };
  });

  return { rulesetVersion: suite.sources.rulesetVersion, rows, fixtures, violations, notes };
}

/** The coverage ledger as plain text. */
export function formatLedger(report: ConformanceReport): string {
  const out: string[] = [`Ruleset version: ${report.rulesetVersion ?? 'not pinned'}`, ''];
  if (report.rows.length === 0) {
    out.push('No rules are registered.');
  } else {
    const width = (pick: (row: LedgerRow) => string) =>
      Math.max(...report.rows.map((row) => pick(row).length));
    const idWidth = width((row) => row.id);
    const statusWidth = width((row) => row.status);
    for (const row of report.rows) {
      out.push(
        [
          row.id.padEnd(idWidth),
          row.status.padEnd(statusWidth),
          row.evidence.padEnd('UNSUPPORTED'.length),
          `${String(row.fixtures.length)} fixture(s)`,
          row.title,
        ].join('  '),
      );
    }
    const tally = (values: readonly string[]) =>
      [...new Set(values)]
        .map((value) => `${value} ${String(values.filter((v) => v === value).length)}`)
        .join(', ');
    out.push(
      '',
      `Status:   ${tally(report.rows.map((row) => row.status))}`,
      `Evidence: ${tally(report.rows.map((row) => row.evidence))}`,
    );
  }
  const notPassing = report.fixtures.filter((fixture) => fixture.result !== 'PASS');
  if (notPassing.length > 0) {
    out.push('', 'Fixtures not passing:');
    for (const fixture of notPassing) {
      out.push(`  ${fixture.result}  ${fixture.id}${fixture.gating ? '' : '  (not gating)'}`);
      for (const failure of fixture.failures) out.push(`      ${failure}`);
    }
  }
  for (const [title, items] of [
    ['Notes', report.notes],
    ['Violations', report.violations],
  ] as const) {
    if (items.length > 0) out.push('', `${title}:`, ...items.map((item) => `  ${item}`));
  }
  return out.join('\n');
}
