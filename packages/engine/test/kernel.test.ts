import type { GameConfig, Input, Json } from '@clocktower/domain';
import {
  advance,
  createGame,
  explain,
  rebuild,
  replay,
  RulesetFault,
  STEP_LIMIT,
  validateInput,
  validateSetup,
  type Game,
  type Ruleset,
} from '@clocktower/engine';
import { synthetic, type SyntheticState } from '@clocktower/harness/synthetic';
import { describe, expect, test } from 'vitest';

const config: GameConfig = { ruleset: 'synthetic', rulesetVersion: '0', players: [] };

function start(counter: number) {
  const created = createGame(synthetic, config, { start: counter });
  if (!created.ok) throw new Error('setup refused');
  return advance(synthetic, created.game);
}

function answer(game: Game<SyntheticState>, payload: Json, overrides: Partial<Input> = {}): Input {
  const decision = game.pending[0];
  if (!decision) throw new Error('nothing is pending');
  return {
    kind: decision.kind,
    decisionId: decision.id,
    stateVersion: game.log.length,
    payload,
    ...overrides,
  };
}

describe('advance', () => {
  test('resolves automatically until a human is needed, then stops', () => {
    const result = start(4);
    expect(result.status).toBe('SUSPENDED');
    expect(result.events.map((event) => event.payload)).toEqual([{ by: 1, to: 3 }]);
    expect(result.pending).toHaveLength(1);
    expect(result.pending[0]?.stateVersion).toBe(result.stateVersion);
  });

  test('does nothing more while a decision is pending', () => {
    const first = start(3);
    const second = advance(synthetic, first.game);
    expect(second.events).toEqual([]);
    expect(second.game.log).toEqual(first.game.log);
  });

  test('applies an accepted input and carries on to the end', () => {
    const suspended = start(3);
    const result = advance(synthetic, suspended.game, answer(suspended.game, { by: 2 }));
    expect(result.accepted).toBe(true);
    expect(result.status).toBe('TERMINAL');
    expect(result.outcome).toEqual({ finished: true });
    expect(result.game.state).toEqual({ counter: 0 });
  });

  test('never changes the game it was given', () => {
    const suspended = start(3);
    const before = JSON.stringify(suspended.game);
    advance(synthetic, suspended.game, answer(suspended.game, { by: 2 }));
    expect(JSON.stringify(suspended.game)).toBe(before);
  });

  test.each([
    ['an illegal payload', { payload: { by: 7 } }, 'INVALID_INPUT'],
    ['a stale state version', { stateVersion: 0 }, 'STALE_INPUT'],
    ['an unknown decision', { decisionId: 'nope' }, 'UNKNOWN_DECISION'],
    ['the wrong kind of input', { kind: 'PhaseControl' }, 'INVALID_INPUT'],
    ['a correction, which has no protocol yet', { kind: 'Correction' }, 'UNSUPPORTED'],
  ] as const)('rejects %s and returns the same game', (_name, overrides, code) => {
    const suspended = start(3);
    const input = answer(suspended.game, { by: 1 }, overrides);
    const result = advance(synthetic, suspended.game, input);
    expect(result.accepted).toBe(false);
    expect(result.diagnostics.map((diagnostic) => diagnostic.code)).toEqual([code]);
    expect(result.game).toBe(suspended.game);
    expect(validateInput(synthetic, suspended.game, input)).toEqual(result.diagnostics);
  });

  test('stops and reports when no rule covers the situation', () => {
    const result = start(14);
    expect(result.status).toBe('BLOCKED');
    expect(result.diagnostics).toEqual([
      { code: 'UNSUPPORTED', message: 'SYN-GAP is not implemented', rule: 'SYN-GAP' },
    ]);
    expect(result.game.state).toEqual({ counter: 13 });
    expect(result.pending).toEqual([]);
  });

  test('stops and reports when automatic resolution never settles', () => {
    const spinning: Ruleset<SyntheticState> = {
      ...synthetic,
      step: () => ({
        kind: 'commit',
        events: [{ type: 'Decremented', payload: { to: 1 }, rules: ['X'] }],
      }),
    };
    const created = createGame(spinning, config, { start: 1 });
    if (!created.ok) throw new Error('setup refused');
    const result = advance(spinning, created.game);
    expect(result.status).toBe('BLOCKED');
    expect(result.diagnostics.map((diagnostic) => diagnostic.code)).toEqual(['STEP_LIMIT']);
    expect(result.events).toHaveLength(STEP_LIMIT);
  });
});

describe('kernel contract', () => {
  test('an event that cites no rule is a fault', () => {
    const anonymous: Ruleset<SyntheticState> = {
      ...synthetic,
      step: () => ({
        kind: 'commit',
        events: [{ type: 'Decremented', payload: { to: 0 }, rules: [] }],
      }),
    };
    const created = createGame(anonymous, config, { start: 1 });
    if (!created.ok) throw new Error('setup refused');
    expect(() => advance(anonymous, created.game)).toThrow(RulesetFault);
  });

  test('state and history are frozen, so in-place mutation throws', () => {
    const { game } = start(4);
    expect(() => {
      (game.state as { counter: number }).counter = 99;
    }).toThrow(TypeError);
    expect(Object.isFrozen(game.log)).toBe(true);
    expect(Object.isFrozen(game.log[0])).toBe(true);
  });

  test('a game cannot be advanced under a different ruleset version', () => {
    const { game } = start(4);
    expect(() => advance({ ...synthetic, version: '1' }, game)).toThrow(RulesetFault);
  });

  test('setup is validated, including the ruleset the config names', () => {
    expect(validateSetup(synthetic, config, { start: 4 })).toEqual([]);
    expect(validateSetup(synthetic, config, { start: -1 })[0]?.code).toBe('INVALID_SETUP');
    expect(
      validateSetup(synthetic, { ...config, rulesetVersion: '9' }, { start: 4 })[0]?.code,
    ).toBe('INVALID_SETUP');
  });
});

describe('history', () => {
  const suspended = start(5);
  const inputs = [answer(suspended.game, { signal: false })];
  const afterFirst = advance(synthetic, suspended.game, inputs[0]);
  inputs.push(answer(afterFirst.game, { by: 2 }));
  const finished = advance(synthetic, afterFirst.game, inputs[1]);

  test('state and pending decisions can be rebuilt from the log alone', () => {
    for (const game of [suspended.game, afterFirst.game, finished.game]) {
      const rebuilt = rebuild(synthetic, game.config, game.setup, game.log);
      expect(rebuilt.state).toEqual(game.state);
      expect(rebuilt.pending).toEqual(game.pending);
    }
  });

  test('re-executing the recorded inputs reproduces the history', () => {
    const replayed = replay(synthetic, config, { start: 5 }, inputs);
    expect(replayed.ok && replayed.result.game.log).toEqual(finished.game.log);
  });

  test('replay stops at an input the rules no longer accept', () => {
    const replayed = replay(synthetic, config, { start: 6 }, inputs);
    expect(replayed).toMatchObject({ ok: false, at: 0 });
  });

  test('an event can be traced back to the input that caused it', () => {
    const event = finished.events[0];
    if (!event) throw new Error('no event');
    expect(event.rules).toEqual(['SYN-CHOICE']);
    expect(explain(finished.game, event.seq).map((entry) => entry.kind)).toEqual([
      'event',
      'input',
    ]);
  });
});
