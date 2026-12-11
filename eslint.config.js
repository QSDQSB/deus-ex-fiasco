import js from '@eslint/js';
import { defineConfig } from 'eslint/config';
import tseslint from 'typescript-eslint';

/**
 * Two of the project's principles are enforced here instead of being left to
 * review: the core is deterministic and self-contained, and dependencies point
 * one way (domain <- engine <- rulesets; the harness never sees a ruleset).
 */
const DETERMINISM =
  'The core is deterministic and self-contained: the same inputs must always give the same history (CLAUDE.md, "Determinism").';

const nodeBuiltins = {
  group: [
    'node:*',
    'fs',
    'fs/*',
    'path',
    'os',
    'child_process',
    'crypto',
    'http',
    'https',
    'net',
    'worker_threads',
  ],
  message: DETERMINISM,
};

/** `packages` are the workspace packages this code must not import. */
const boundary = (packages, { core }) => ({
  'no-restricted-imports': [
    'error',
    {
      patterns: [
        ...(core ? [nodeBuiltins] : []),
        ...packages.map((name) => ({
          group: [`@clocktower/${name}`, `@clocktower/${name}/*`],
          message: `Dependencies point one way: domain <- engine <- rulesets, and the harness is ruleset-agnostic. This package must not import @clocktower/${name}.`,
        })),
      ],
    },
  ],
  ...(core
    ? {
        'no-restricted-globals': [
          'error',
          ...[
            'Date',
            'performance',
            'process',
            'fetch',
            'setTimeout',
            'setInterval',
            'crypto',
            'console',
          ].map((name) => ({ name, message: DETERMINISM })),
        ],
        'no-restricted-properties': [
          'error',
          { object: 'Math', property: 'random', message: DETERMINISM },
        ],
      }
    : {}),
});

export default defineConfig(
  { ignores: ['**/node_modules/', '**/dist/', 'coverage/'] },
  js.configs.recommended,
  tseslint.configs.strictTypeChecked,
  {
    languageOptions: {
      parserOptions: {
        projectService: { allowDefaultProject: ['*.js'] },
        tsconfigRootDir: import.meta.dirname,
      },
    },
    rules: {
      // A union gaining a member must break every switch over it. A `default`
      // branch would instead silently absorb the new case.
      '@typescript-eslint/switch-exhaustiveness-check': [
        'error',
        { allowDefaultCaseForExhaustiveSwitch: false, requireDefaultForNonUnion: true },
      ],
      '@typescript-eslint/no-unused-vars': [
        'error',
        { argsIgnorePattern: '^_', varsIgnorePattern: '^_' },
      ],
      '@typescript-eslint/consistent-type-imports': 'error',
    },
  },
  {
    files: ['packages/domain/src/**'],
    rules: boundary(['engine', 'rulesets', 'harness', 'cli'], { core: true }),
  },
  {
    files: ['packages/engine/src/**'],
    rules: boundary(['rulesets', 'harness', 'cli'], { core: true }),
  },
  {
    files: ['packages/rulesets/src/**', 'packages/harness/synthetic/**/*.ts'],
    rules: boundary(['harness', 'cli'], { core: true }),
  },
  {
    files: ['packages/harness/src/**'],
    rules: boundary(['rulesets', 'cli'], { core: false }),
  },
  {
    files: ['**/test/**', 'tests/**'],
    rules: { '@typescript-eslint/no-non-null-assertion': 'off' },
  },
  { files: ['**/*.js'], extends: [tseslint.configs.disableTypeChecked] },
);
