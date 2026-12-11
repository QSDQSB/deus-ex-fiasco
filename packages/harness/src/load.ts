import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { parse } from 'yaml';
import type { z } from 'zod';
import {
  FixtureSchema,
  RulesFileSchema,
  SourcesFileSchema,
  type Fixture,
  type Rule,
  type SourcesFile,
} from './schema.ts';

export interface Suite {
  readonly sources: SourcesFile;
  readonly rules: readonly (Rule & { readonly file: string })[];
  readonly fixtures: readonly (Fixture & { readonly file: string })[];
  /** Files that could not be read as what they claim to be. */
  readonly problems: readonly string[];
}

export interface SuiteLocation {
  /** Paths in reports are shown relative to this. */
  readonly root: string;
  /** Holds `sources.yaml` and `rules/**.yaml`. */
  readonly registryDir: string;
  /** Holds one fixture per `.yaml` file, at any depth. */
  readonly fixturesDir: string;
}

function yamlFiles(dir: string): string[] {
  if (!existsSync(dir)) return [];
  return readdirSync(dir, { recursive: true, encoding: 'utf8' })
    .filter((name) => name.endsWith('.yaml'))
    .sort()
    .map((name) => join(dir, name));
}

export function loadSuite(location: SuiteLocation): Suite {
  const problems: string[] = [];
  const read = <T>(file: string, schema: z.ZodType<T>): T | undefined => {
    const shown = relative(location.root, file);
    try {
      const parsed = schema.safeParse(parse(readFileSync(file, 'utf8')));
      if (parsed.success) return parsed.data;
      for (const issue of parsed.error.issues) {
        problems.push(`${shown}: ${issue.path.join('.') || '(file)'}: ${issue.message}`);
      }
    } catch (error) {
      problems.push(`${shown}: ${error instanceof Error ? error.message : String(error)}`);
    }
    return undefined;
  };

  const sources = read(join(location.registryDir, 'sources.yaml'), SourcesFileSchema) ?? {
    rulesetVersion: null,
    sources: [],
  };
  const rules = yamlFiles(join(location.registryDir, 'rules')).flatMap((file) =>
    (read(file, RulesFileSchema) ?? []).map((rule) => ({
      ...rule,
      file: relative(location.root, file),
    })),
  );
  const fixtures = yamlFiles(location.fixturesDir).flatMap((file) => {
    const fixture = read(file, FixtureSchema);
    return fixture ? [{ ...fixture, file: relative(location.root, file) }] : [];
  });
  return { sources, rules, fixtures, problems };
}
