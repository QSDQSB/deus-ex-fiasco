import { conformanceSuite } from '@clocktower/harness/vitest';
import { rulesets } from '@clocktower/rulesets';

const root = new URL('..', import.meta.url).pathname;

conformanceSuite(
  'conformance',
  {
    root,
    registryDir: `${root}specs/ruleset-registry`,
    fixturesDir: `${root}tests/fixtures`,
  },
  rulesets,
);
