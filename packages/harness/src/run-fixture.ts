import { isDeepStrictEqual } from 'node:util';
import type { GameConfig, Input, Json } from '@clocktower/domain';
import {
  advance,
  createGame,
  rebuild,
  replay,
  type AnyRuleset,
  type Game,
  type TransitionResult,
} from '@clocktower/engine';
import { mismatches } from './match.ts';
import type { Fixture } from './schema.ts';

export interface FixtureRun {
  /** Never UNTESTED: that describes a rule with no fixture, not a fixture. */
  readonly result: 'PASS' | 'FAIL' | 'UNSUPPORTED';
  /** Why the result is not PASS. */
  readonly failures: readonly string[];
}

const unsupported = (why: string): FixtureRun => ({ result: 'UNSUPPORTED', failures: [why] });

/**
 * Drive one fixture through the kernel. Besides the fixture's own expectations
 * this checks, on every step, the properties every ruleset must have: rejected
 * inputs change nothing, state is the fold of the log, the history is plain
 * JSON, only registered rules are cited, and the recorded inputs replay to the
 * same history.
 */
export function runFixture(
  fixture: Fixture,
  ruleset: AnyRuleset | undefined,
  registeredRules: ReadonlySet<string>,
): FixtureRun {
  if (!ruleset) return unsupported(`ruleset "${fixture.ruleset}" is not implemented`);

  const config: GameConfig = {
    ruleset: ruleset.id,
    rulesetVersion: ruleset.version,
    players: fixture.players,
  };
  const failures: string[] = [];
  const accepted: Input[] = [];
  let game: Game<unknown> | undefined;

  for (const [index, step] of fixture.steps.entries()) {
    const at = `step ${String(index)}`;
    const { expect } = step;
    let result: TransitionResult<unknown> | undefined;
    let diagnostics: readonly { code: string; message: string }[];

    if (!step.input) {
      const created = createGame(ruleset, config, fixture.setup);
      if (created.ok) {
        result = advance(ruleset, created.game);
        diagnostics = result.diagnostics;
      } else {
        diagnostics = created.diagnostics;
      }
    } else {
      if (!game) {
        failures.push(`${at}: there is no game to send an input to`);
        break;
      }
      const input = bindInput(step.input, game, at, failures);
      if (!input) break;
      const before = JSON.stringify(game);
      result = advance(ruleset, game, input);
      diagnostics = result.diagnostics;
      if (result.accepted) accepted.push(input);
      else if (result.game !== game || JSON.stringify(game) !== before) {
        failures.push(`${at}: invariant: a rejected input changed the game`);
      }
    }

    const unsupportedHere = diagnostics.find((diagnostic) => diagnostic.code === 'UNSUPPORTED');
    if (unsupportedHere) return unsupported(`${at}: ${unsupportedHere.message}`);

    const wasAccepted = result?.accepted ?? false;
    if (wasAccepted !== expect.accepted) {
      const told = diagnostics.map((d) => `${d.code}: ${d.message}`).join('; ') || 'no diagnostics';
      failures.push(
        `${at}: expected ${expect.accepted ? 'acceptance' : 'rejection'}, got ${wasAccepted ? 'acceptance' : 'rejection'} (${told})`,
      );
      break;
    }
    if (!result?.accepted) {
      failures.push(
        ...mismatches(
          diagnostics.map((diagnostic) => diagnostic.code),
          expect.diagnostics ?? [],
          `${at}: diagnostics`,
        ),
      );
      continue;
    }

    game = result.game;
    if (expect.status !== undefined) {
      failures.push(...mismatches(result.status, expect.status, `${at}: status`));
    }
    if (expect.outcome !== undefined && !isDeepStrictEqual(result.outcome, expect.outcome)) {
      failures.push(
        `${at}: outcome: expected ${JSON.stringify(expect.outcome)}, got ${JSON.stringify(result.outcome)}`,
      );
    }
    failures.push(...mismatches(result.events, expect.events ?? [], `${at}: events`));
    failures.push(...mismatches(result.pending, expect.pending ?? [], `${at}: pending`));
    if (expect.view !== undefined) {
      failures.push(...mismatches(ruleset.view(game.state), expect.view, `${at}: view`));
    }
    failures.push(...invariants(ruleset, game, result, registeredRules).map((m) => `${at}: ${m}`));
  }

  if (game && failures.length === 0) {
    const replayed = replay(ruleset, game.config, game.setup, accepted);
    if (!replayed.ok || !isDeepStrictEqual(replayed.result.game.log, game.log)) {
      failures.push('invariant: replaying the accepted inputs did not reproduce the history');
    }
  }
  return { result: failures.length === 0 ? 'PASS' : 'FAIL', failures };
}

function bindInput(
  spec: NonNullable<Fixture['steps'][number]['input']>,
  game: Game<unknown>,
  at: string,
  failures: string[],
): Input | undefined {
  let decisionId = spec.decisionId;
  if (spec.decision) {
    const wanted = spec.decision as Json;
    const matching = game.pending.filter((d) => mismatches(d, wanted, '').length === 0);
    if (matching.length !== 1) {
      failures.push(
        `${at}: input selects ${String(matching.length)} pending decisions with ${JSON.stringify(wanted)}; it must select exactly one of ${JSON.stringify(game.pending)}`,
      );
      return undefined;
    }
    decisionId = matching[0]?.id;
  }
  if (decisionId === undefined) return undefined;
  return {
    kind: spec.kind,
    decisionId,
    stateVersion: spec.stateVersion ?? game.log.length,
    payload: spec.payload,
  };
}

function invariants(
  ruleset: AnyRuleset,
  game: Game<unknown>,
  result: TransitionResult<unknown>,
  registeredRules: ReadonlySet<string>,
): string[] {
  const found: string[] = [];
  if (game.log.some((entry, index) => entry.seq !== index)) {
    found.push('invariant: log sequence numbers are not 0, 1, 2, ...');
  }
  if (!isDeepStrictEqual(JSON.parse(JSON.stringify(game.log)), game.log)) {
    found.push('invariant: the history is not plain JSON');
  }
  const rebuilt = rebuild(ruleset, game.config, game.setup, game.log);
  if (!isDeepStrictEqual(rebuilt.state, game.state)) {
    found.push('invariant: state differs from the state rebuilt from the event log');
  }
  if (!isDeepStrictEqual(rebuilt.pending, game.pending)) {
    found.push('invariant: pending decisions differ from those rebuilt from the log');
  }
  const cited = [
    ...result.events.flatMap((event) => event.rules),
    ...result.pending.map((decision) => decision.rule),
  ];
  for (const rule of new Set(cited)) {
    if (!registeredRules.has(rule)) found.push(`invariant: rule "${rule}" is not in the registry`);
  }
  return found;
}
