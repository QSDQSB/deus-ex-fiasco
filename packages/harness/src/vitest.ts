import type { AnyRuleset } from '@clocktower/engine';
import { describe, expect, test } from 'vitest';
import { runConformance, type ConformanceReport } from './conformance.ts';
import type { SuiteLocation } from './load.ts';

/**
 * Register one test for the registry's consistency and one per fixture.
 * Fixtures whose rules are not yet implemented are run and reported in the
 * ledger, but show here as skipped: they are not passes and not regressions.
 */
export function conformanceSuite(
  name: string,
  location: SuiteLocation,
  rulesets: Readonly<Record<string, AnyRuleset>>,
): ConformanceReport {
  const report = runConformance(location, rulesets);
  describe(name, () => {
    test('the registry, the fixtures and the code agree', () => {
      expect(report.violations).toEqual([]);
    });
    for (const fixture of report.fixtures) {
      if (fixture.gating) {
        test(fixture.id, () => {
          expect(fixture.failures).toEqual([]);
          expect(fixture.result).toBe('PASS');
        });
      } else {
        test.skip(`${fixture.id} (${fixture.result}, awaiting implementation)`, () => undefined);
      }
    }
  });
  return report;
}
