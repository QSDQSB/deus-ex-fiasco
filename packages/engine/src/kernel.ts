import type {
  Decision,
  DecisionDraft,
  Diagnostic,
  EventDraft,
  EventEntry,
  GameConfig,
  Input,
  Json,
  LogEntry,
  PendingDecision,
} from '@clocktower/domain';
import { deepFreeze } from './freeze.ts';
import type { Ruleset } from './ruleset.ts';

/**
 * An immutable game value. Every transition returns a new one, so a rejected
 * input cannot leave anything half-changed and any earlier value stays usable.
 * It holds data only; the ruleset is passed to each call.
 */
export interface Game<S> {
  readonly ruleset: { readonly id: string; readonly version: string };
  readonly config: GameConfig;
  readonly setup: Json;
  readonly log: readonly LogEntry[];
  readonly state: S;
  readonly pending: readonly Decision[];
}

export type TransitionStatus =
  /** Waiting on at least one pending decision. */
  | 'SUSPENDED'
  | 'TERMINAL'
  /** Stopped without a decision to answer; see `diagnostics`. */
  | 'BLOCKED';

export interface TransitionResult<S> {
  readonly game: Game<S>;
  /** False when an input was rejected; `game` is then the value that was passed in. */
  readonly accepted: boolean;
  readonly status: TransitionStatus;
  readonly stateVersion: number;
  /** Events committed by this transition, in order. */
  readonly events: readonly EventEntry[];
  readonly pending: readonly PendingDecision[];
  readonly outcome: Json | null;
  readonly diagnostics: readonly Diagnostic[];
}

/** A ruleset broke the kernel contract. This is a defect, so it throws instead of being reported. */
export class RulesetFault extends Error {
  override readonly name = 'RulesetFault';
}

/** Automatic steps allowed in one transition before the kernel stops and reports. */
export const STEP_LIMIT = 10_000;

export function stateVersion(game: Game<unknown>): number {
  return game.log.length;
}

export function getPendingDecisions(game: Game<unknown>): readonly PendingDecision[] {
  const version = stateVersion(game);
  return game.pending.map((decision) => ({ ...decision, stateVersion: version }));
}

export function validateSetup<S>(
  ruleset: Ruleset<S>,
  config: GameConfig,
  setup: Json,
): readonly Diagnostic[] {
  const mismatch = rulesetMismatch(ruleset, config);
  if (mismatch) return [mismatch];
  const init = ruleset.init(config, setup);
  return init.ok ? [] : init.diagnostics;
}

export function createGame<S>(
  ruleset: Ruleset<S>,
  config: GameConfig,
  setup: Json,
):
  | { readonly ok: true; readonly game: Game<S> }
  | { readonly ok: false; readonly diagnostics: readonly Diagnostic[] } {
  const mismatch = rulesetMismatch(ruleset, config);
  if (mismatch) return { ok: false, diagnostics: [mismatch] };
  const init = ruleset.init(config, setup);
  if (!init.ok) return { ok: false, diagnostics: init.diagnostics };
  return {
    ok: true,
    game: deepFreeze({
      ruleset: { id: ruleset.id, version: ruleset.version },
      config,
      setup,
      log: [],
      state: init.state,
      pending: [],
    }),
  };
}

/** Why `input` would be rejected right now; empty when it would be accepted. */
export function validateInput<S>(
  ruleset: Ruleset<S>,
  game: Game<S>,
  input: Input,
): readonly Diagnostic[] {
  const checked = checkInput(ruleset, game, input);
  return 'decision' in checked ? [] : checked.diagnostics;
}

/**
 * Apply `input` if given, then resolve automatically until a human is needed,
 * the game ends, or the ruleset reports that it cannot continue.
 */
export function advance<S>(ruleset: Ruleset<S>, game: Game<S>, input?: Input): TransitionResult<S> {
  assertSameRuleset(ruleset, game);
  const log = [...game.log];
  let state = game.state;
  let pending = [...game.pending];
  const events: EventEntry[] = [];

  const commit = (drafts: readonly EventDraft[], defaultCause: number | null) => {
    for (const draft of drafts) {
      if (draft.rules.length === 0) {
        throw new RulesetFault(`event "${draft.type}" cites no rule`);
      }
      const causedBy = draft.causedBy ?? defaultCause;
      if (
        causedBy !== null &&
        !(Number.isInteger(causedBy) && causedBy >= 0 && causedBy < log.length)
      ) {
        throw new RulesetFault(`event "${draft.type}" names a cause that is not an earlier entry`);
      }
      const entry: EventEntry = deepFreeze({
        seq: log.length,
        kind: 'event',
        type: draft.type,
        payload: draft.payload,
        rules: [...draft.rules],
        causedBy,
      });
      log.push(entry);
      events.push(entry);
      state = deepFreeze(ruleset.apply(state, entry));
    }
  };

  const finish = (
    status: TransitionStatus,
    outcome: Json | null,
    diagnostics: readonly Diagnostic[],
  ): TransitionResult<S> => {
    const next: Game<S> = deepFreeze({ ...game, log, state, pending });
    return {
      game: next,
      accepted: true,
      status,
      stateVersion: stateVersion(next),
      events,
      pending: getPendingDecisions(next),
      outcome,
      diagnostics,
    };
  };

  if (input !== undefined) {
    const checked = checkInput(ruleset, game, input);
    if (!('decision' in checked)) return rejected(ruleset, game, checked.diagnostics);
    const { decision } = checked;
    const inputSeq = log.length;
    log.push(deepFreeze({ seq: inputSeq, kind: 'input', input }));
    pending = pending.filter((candidate) => candidate.id !== decision.id);
    commit(ruleset.resolve(state, decision, input), inputSeq);
  }

  for (let steps = 0; pending.length === 0; steps++) {
    if (steps >= STEP_LIMIT) {
      return finish('BLOCKED', null, [
        {
          code: 'STEP_LIMIT',
          message: `no suspension or end after ${String(STEP_LIMIT)} automatic steps`,
        },
      ]);
    }
    const step = ruleset.step(state);
    switch (step.kind) {
      case 'commit':
        if (step.events.length === 0) throw new RulesetFault('step committed no events');
        commit(step.events, null);
        break;
      case 'suspend':
        if (step.decisions.length === 0) throw new RulesetFault('step suspended on no decision');
        for (const draft of step.decisions) pending.push(issue(log, draft));
        break;
      case 'terminal':
        return finish('TERMINAL', step.outcome, []);
      case 'unsupported':
        return finish('BLOCKED', null, [step.diagnostic]);
    }
  }
  return finish('SUSPENDED', null, []);
}

/** Rebuild a game from its log alone: state is the fold of the events, pending the unanswered decisions. */
export function rebuild<S>(
  ruleset: Ruleset<S>,
  config: GameConfig,
  setup: Json,
  log: readonly LogEntry[],
): Game<S> {
  const created = createGame(ruleset, config, setup);
  if (!created.ok) throw new RulesetFault('cannot rebuild: setup is no longer accepted');
  let state = created.game.state;
  let pending: Decision[] = [];
  for (const entry of log) {
    switch (entry.kind) {
      case 'event':
        state = deepFreeze(ruleset.apply(state, entry));
        break;
      case 'decision':
        pending.push(entry.decision);
        break;
      case 'input':
        pending = pending.filter((candidate) => candidate.id !== entry.input.decisionId);
        break;
    }
  }
  return deepFreeze({ ...created.game, log: [...log], state, pending });
}

/** Re-execute recorded inputs from the initial state. Stops at the first input that is not accepted. */
export function replay<S>(
  ruleset: Ruleset<S>,
  config: GameConfig,
  setup: Json,
  inputs: readonly Input[],
):
  | { readonly ok: true; readonly result: TransitionResult<S> }
  | { readonly ok: false; readonly at: number; readonly diagnostics: readonly Diagnostic[] } {
  const created = createGame(ruleset, config, setup);
  if (!created.ok) return { ok: false, at: -1, diagnostics: created.diagnostics };
  let result = advance(ruleset, created.game);
  for (const [index, input] of inputs.entries()) {
    result = advance(ruleset, result.game, input);
    if (!result.accepted) return { ok: false, at: index, diagnostics: result.diagnostics };
  }
  return { ok: true, result };
}

/** The causal chain behind a log entry, from the entry back to its root cause. */
export function explain(game: Game<unknown>, seq: number): readonly LogEntry[] {
  const chain: LogEntry[] = [];
  let cursor: number | null = seq;
  while (cursor !== null) {
    const entry: LogEntry | undefined = game.log[cursor];
    if (!entry) throw new RangeError(`no log entry ${String(cursor)}`);
    chain.push(entry);
    cursor = entry.kind === 'event' ? entry.causedBy : null;
  }
  return chain;
}

type RulesetIdentity = Pick<Ruleset<unknown>, 'id' | 'version'>;

function issue(log: LogEntry[], draft: DecisionDraft): Decision {
  const seq = log.length;
  const decision: Decision = deepFreeze({ ...draft, id: `d${String(seq)}` });
  log.push(deepFreeze({ seq, kind: 'decision', decision }));
  return decision;
}

function checkInput<S>(
  ruleset: Ruleset<S>,
  game: Game<S>,
  input: Input,
): { decision: Decision } | { diagnostics: readonly Diagnostic[] } {
  assertSameRuleset(ruleset, game);
  const reject = (code: Diagnostic['code'], message: string) => ({
    diagnostics: [{ code, message }],
  });
  if (input.kind === 'Correction') {
    return reject(
      'UNSUPPORTED',
      'corrections and overrides have no defined protocol yet (architecture §15)',
    );
  }
  const version = stateVersion(game);
  if (input.stateVersion !== version) {
    return reject(
      'STALE_INPUT',
      `input is for state version ${String(input.stateVersion)}; the game is at ${String(version)}`,
    );
  }
  const decision = game.pending.find((candidate) => candidate.id === input.decisionId);
  if (!decision) {
    return reject('UNKNOWN_DECISION', `no pending decision "${input.decisionId}"`);
  }
  if (input.kind !== decision.kind) {
    return reject(
      'INVALID_INPUT',
      `decision "${decision.id}" takes ${decision.kind}, not ${input.kind}`,
    );
  }
  const diagnostics = ruleset.validate(game.state, decision, input);
  return diagnostics.length > 0 ? { diagnostics } : { decision };
}

function rejected<S>(
  ruleset: Ruleset<S>,
  game: Game<S>,
  diagnostics: readonly Diagnostic[],
): TransitionResult<S> {
  const pending = getPendingDecisions(game);
  const step = pending.length === 0 ? ruleset.step(game.state) : null;
  return {
    game,
    accepted: false,
    status: pending.length > 0 ? 'SUSPENDED' : step?.kind === 'terminal' ? 'TERMINAL' : 'BLOCKED',
    stateVersion: stateVersion(game),
    events: [],
    pending,
    outcome: step?.kind === 'terminal' ? step.outcome : null,
    diagnostics,
  };
}

function rulesetMismatch(ruleset: RulesetIdentity, config: GameConfig): Diagnostic | null {
  if (config.ruleset === ruleset.id && config.rulesetVersion === ruleset.version) return null;
  return {
    code: 'INVALID_SETUP',
    message: `config is for ${config.ruleset}@${config.rulesetVersion}, not ${ruleset.id}@${ruleset.version}`,
  };
}

function assertSameRuleset(ruleset: RulesetIdentity, game: Game<unknown>): void {
  if (game.ruleset.id !== ruleset.id || game.ruleset.version !== ruleset.version) {
    throw new RulesetFault(
      `game belongs to ${game.ruleset.id}@${game.ruleset.version}, not ${ruleset.id}@${ruleset.version}`,
    );
  }
}
