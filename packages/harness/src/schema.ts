import { DIAGNOSTIC_CODES, INPUT_KINDS, RULE_STATUSES } from '@clocktower/domain';
import { z } from 'zod';

/** One pinned authority that rule entries may cite. */
export const SourceSchema = z.strictObject({
  id: z.string().min(1),
  title: z.string().min(1),
  /** Edition, revision or app version: whatever identifies the text that was read. */
  version: z.string().min(1),
  retrieved: z.union([z.string().min(1), z.date()]),
  url: z.string().optional(),
  sha256: z.string().optional(),
  notes: z.string().optional(),
});

export const SourcesFileSchema = z.strictObject({
  /** Null until the official sources are pinned. No rule may be registered before that. */
  rulesetVersion: z.string().min(1).nullable(),
  sources: z.array(SourceSchema),
});
export type SourcesFile = z.infer<typeof SourcesFileSchema>;

const lines = z.array(z.string().min(1)).default([]);

/** One entry of the rule registry (architecture §6). */
export const RuleSchema = z.strictObject({
  id: z.string().regex(/^[A-Z][A-Z0-9]*(-[A-Z0-9]+)+$/, 'rule ids look like TB-POISONER-1'),
  ruleset: z.string().min(1),
  title: z.string().min(1),
  source: z.union([
    z.strictObject({
      ref: z.string().min(1),
      locator: z.string().min(1),
      quote: z.string().optional(),
    }),
    /** An explicitly versioned local ruling. Never to be presented as official. */
    z.strictObject({ houseRule: z.string().min(1) }),
  ]),
  /** Preconditions, triggering context and timing. */
  timing: z.string().optional(),
  required: lines,
  permitted: lines,
  forbidden: lines,
  adjudication: lines,
  interactions: lines,
  status: z.enum(RULE_STATUSES),
  /** Repository path of the implementing file. Required once the status claims an implementation. */
  implementation: z.string().optional(),
  /** What is unresolved and why. Required for UNRESOLVED_RULING. */
  unresolved: z.string().optional(),
});
export const RulesFileSchema = z.array(RuleSchema);
export type Rule = z.infer<typeof RuleSchema>;

/**
 * A matcher is compared with an actual value as a deep subset: an object
 * matches when each key it lists matches, an array must have the same length
 * and match element by element, and anything else must be equal.
 */
const matcher = z.json();
const objectMatcher = z.record(z.string(), z.json());

const FixtureInputSchema = z
  .strictObject({
    /** Selects the one pending decision this matches. */
    decision: objectMatcher.optional(),
    /** A literal decision id, for cases about ids that are not pending. */
    decisionId: z.string().optional(),
    kind: z.enum(INPUT_KINDS),
    payload: z.json(),
    /** Overrides the current state version, for cases about stale inputs. */
    stateVersion: z.number().int().optional(),
  })
  .refine((input) => (input.decision === undefined) !== (input.decisionId === undefined), {
    error: 'give exactly one of "decision" and "decisionId"',
  });

const ExpectSchema = z
  .strictObject({
    accepted: z.boolean().default(true),
    /** Exactly the codes of the diagnostics a rejection must carry. */
    diagnostics: z.array(z.enum(DIAGNOSTIC_CODES)).optional(),
    status: z.enum(['SUSPENDED', 'TERMINAL', 'BLOCKED']).optional(),
    outcome: z.json().optional(),
    /** Every event this transition commits, in order. */
    events: z.array(objectMatcher).optional(),
    /** Every decision pending afterwards, in order. */
    pending: z.array(objectMatcher).optional(),
    /** Compared with the ruleset's `view`. */
    view: matcher.optional(),
  })
  .superRefine((expect, context) => {
    const problem = (message: string) => {
      context.addIssue({ code: 'custom', message });
    };
    if (expect.accepted) {
      if (!expect.events || !expect.pending) {
        problem('an accepted step must list all of its "events" and "pending" decisions');
      }
      if (expect.diagnostics) problem('"diagnostics" belongs only to a rejected step');
    } else {
      if (!expect.diagnostics?.length) problem('a rejected step must name its "diagnostics"');
      if (expect.events || expect.pending || expect.status || expect.view || expect.outcome) {
        problem('a rejected step changes nothing, so it can only expect "diagnostics"');
      }
    }
  });

/** One machine-readable test case (architecture §11). */
export const FixtureSchema = z
  .strictObject({
    id: z
      .string()
      .regex(/^[a-z0-9]+([.-][a-z0-9]+)*$/, 'fixture ids look like tb.poisoner.first-night'),
    title: z.string().min(1),
    ruleset: z.string().min(1),
    /** The registry rules this case is evidence for. */
    rules: z.array(z.string().min(1)).min(1),
    provenance: z.strictObject({
      /** True only if the expected outcomes were derived from the sources without consulting the implementation. */
      independent: z.boolean(),
      /** Where the expected outcomes came from: citation and reasoning. */
      basis: z.string().min(1),
      author: z.string().optional(),
    }),
    assumptions: lines,
    players: z.array(
      z.strictObject({ id: z.string().min(1), seat: z.number().int(), name: z.string() }),
    ),
    setup: z.json(),
    /** The first step is the opening advance and takes no input; every later step takes one. */
    steps: z
      .array(
        z.strictObject({
          note: z.string().optional(),
          input: FixtureInputSchema.optional(),
          expect: ExpectSchema,
        }),
      )
      .min(1),
  })
  .superRefine((fixture, context) => {
    fixture.steps.forEach((step, index) => {
      if ((index === 0) !== (step.input === undefined)) {
        context.addIssue({
          code: 'custom',
          path: ['steps', index],
          message: index === 0 ? 'the first step takes no input' : 'this step needs an input',
        });
      }
    });
  });
export type Fixture = z.infer<typeof FixtureSchema>;
