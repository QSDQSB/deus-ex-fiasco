import type { Diagnostic, EventDraft, Json } from '@clocktower/domain';
import type { Ruleset } from '@clocktower/engine';

/**
 * A made-up counting game, not Blood on the Clocktower. It exists so the kernel
 * and the conformance harness can be tested without asserting anything about
 * the official rules, and to show the smallest complete `Ruleset`.
 *
 * Its rules are in `registry/rules/synthetic.yaml`. SYN-GAP is registered there
 * but deliberately not implemented, to exercise the UNSUPPORTED path.
 */
export interface SyntheticState {
  readonly counter: number;
}

const decremented = (state: SyntheticState, by: number, rule: string): EventDraft => ({
  type: 'Decremented',
  payload: { by, to: state.counter - by },
  rules: [rule],
});

const invalid = (message: string, rule: string): Diagnostic[] => [
  { code: 'INVALID_INPUT', message, rule },
];

const field = (payload: Json, key: string): Json | undefined =>
  typeof payload === 'object' && payload !== null && !Array.isArray(payload)
    ? (payload as { readonly [key: string]: Json })[key]
    : undefined;

export const synthetic: Ruleset<SyntheticState> = {
  id: 'synthetic',
  version: '0',

  init(_config, setup) {
    const start = field(setup, 'start');
    if (typeof start !== 'number' || !Number.isInteger(start) || start < 0 || start > 100) {
      return {
        ok: false,
        diagnostics: [{ code: 'INVALID_SETUP', message: 'start must be an integer from 0 to 100' }],
      };
    }
    return { ok: true, state: { counter: start } };
  },

  apply(state, event) {
    if (event.type !== 'Decremented') throw new Error(`unknown event type "${event.type}"`);
    const to = field(event.payload, 'to');
    if (typeof to !== 'number') throw new Error('Decremented event without a numeric "to"');
    return { ...state, counter: to };
  },

  step(state) {
    const { counter } = state;
    if (counter === 0) return { kind: 'terminal', outcome: { finished: true } };
    if (counter === 13) {
      return {
        kind: 'unsupported',
        diagnostic: { code: 'UNSUPPORTED', message: 'SYN-GAP is not implemented', rule: 'SYN-GAP' },
      };
    }
    if (counter % 5 === 0) {
      return {
        kind: 'suspend',
        decisions: [
          {
            kind: 'HumanAdjudication',
            owner: { role: 'storyteller' },
            rule: 'SYN-ADJUDICATE',
            prompt: 'Was the signal given?',
            constraints: { signal: 'boolean' },
            visibility: 'storyteller',
            continuation: null,
          },
        ],
      };
    }
    if (counter % 3 === 0) {
      return {
        kind: 'suspend',
        decisions: [
          {
            kind: 'StorytellerDecision',
            owner: { role: 'storyteller' },
            rule: 'SYN-CHOICE',
            prompt: 'Decrease the counter by 1 or by 2?',
            constraints: { by: [1, 2] },
            visibility: 'storyteller',
            continuation: null,
          },
        ],
      };
    }
    return { kind: 'commit', events: [decremented(state, 1, 'SYN-AUTO')] };
  },

  validate(_state, decision, input) {
    if (decision.rule === 'SYN-CHOICE') {
      const by = field(input.payload, 'by');
      return by === 1 || by === 2 ? [] : invalid('by must be 1 or 2', decision.rule);
    }
    if (decision.rule === 'SYN-ADJUDICATE') {
      return typeof field(input.payload, 'signal') === 'boolean'
        ? []
        : invalid('signal must be true or false', decision.rule);
    }
    throw new Error(`decision from unknown rule "${decision.rule}"`);
  },

  resolve(state, decision, input) {
    if (decision.rule === 'SYN-CHOICE') {
      return [decremented(state, field(input.payload, 'by') as number, decision.rule)];
    }
    if (decision.rule === 'SYN-ADJUDICATE') {
      return [decremented(state, field(input.payload, 'signal') === true ? 5 : 1, decision.rule)];
    }
    throw new Error(`decision from unknown rule "${decision.rule}"`);
  },

  view: (state) => ({ counter: state.counter }),
};
