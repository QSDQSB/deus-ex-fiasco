/**
 * Shared vocabulary of the mechanical runtime: the records that cross the
 * boundary between the engine, the rulesets and anything that drives a game.
 *
 * Only the protocol-level records live here so far. Player state, abilities and
 * effects (architecture §4) are deliberately absent: their shape is to be
 * derived from the M1 vertical slice, not guessed in advance.
 */

/** Everything in a game's history is plain JSON so it can be stored, compared and replayed. */
export type Json =
  null | boolean | number | string | readonly Json[] | { readonly [key: string]: Json };

export type RuleId = string;
export type DecisionId = string;
export type PlayerId = string;

export interface Player {
  readonly id: PlayerId;
  readonly seat: number;
  readonly name: string;
}

export interface GameConfig {
  readonly ruleset: string;
  readonly rulesetVersion: string;
  readonly players: readonly Player[];
}

/** Architecture §5, "Input categories". */
export const INPUT_KINDS = [
  'PlayerAction',
  'StorytellerDecision',
  'HumanAdjudication',
  'PhaseControl',
  'DeliveryConfirmation',
  'Correction',
] as const;
export type InputKind = (typeof INPUT_KINDS)[number];

/** A correction is an exceptional repair, never the answer to a pending decision. */
export type DecisionKind = Exclude<InputKind, 'Correction'>;

export type DecisionOwner =
  { readonly role: 'storyteller' } | { readonly role: 'player'; readonly player: PlayerId };

export type Visibility = 'storyteller' | 'public';

/**
 * A point where the engine has stopped because only a human can supply what
 * comes next. `constraints` describes the legal answers and `continuation` is
 * whatever the rule needs to resume; both are data, never closures, so a
 * suspended game can be serialised.
 */
export interface Decision {
  readonly id: DecisionId;
  readonly kind: DecisionKind;
  readonly owner: DecisionOwner;
  readonly rule: RuleId;
  readonly prompt: string;
  readonly constraints: Json;
  readonly visibility: Visibility;
  readonly continuation: Json;
}
export type DecisionDraft = Omit<Decision, 'id'>;

export interface PendingDecision extends Decision {
  /** The version an answering input must quote; anything else is stale. */
  readonly stateVersion: number;
}

export interface Input {
  readonly kind: InputKind;
  readonly decisionId: DecisionId;
  readonly stateVersion: number;
  readonly payload: Json;
}

/** A mechanical fact a rule wants committed. It must name the rules that justify it. */
export interface EventDraft {
  readonly type: string;
  readonly payload: Json;
  readonly rules: readonly RuleId[];
  /** Sequence number of the earlier log entry that caused this one, when the rule knows it. */
  readonly causedBy?: number;
}

export interface EventEntry {
  readonly seq: number;
  readonly kind: 'event';
  readonly type: string;
  readonly payload: Json;
  readonly rules: readonly RuleId[];
  readonly causedBy: number | null;
}
export interface DecisionEntry {
  readonly seq: number;
  readonly kind: 'decision';
  readonly decision: Decision;
}
export interface InputEntry {
  readonly seq: number;
  readonly kind: 'input';
  readonly input: Input;
}
/** The single ordered timeline: committed events, issued decisions and accepted inputs. */
export type LogEntry = EventEntry | DecisionEntry | InputEntry;

export const DIAGNOSTIC_CODES = [
  'INVALID_SETUP',
  'INVALID_INPUT',
  'STALE_INPUT',
  'UNKNOWN_DECISION',
  /** The situation is in scope but no rule handles it. The engine stops instead of guessing. */
  'UNSUPPORTED',
  /** Automatic resolution did not settle; surfaced instead of looping or inventing a fixed point. */
  'STEP_LIMIT',
] as const;
export type DiagnosticCode = (typeof DIAGNOSTIC_CODES)[number];

export interface Diagnostic {
  readonly code: DiagnosticCode;
  readonly message: string;
  readonly rule?: RuleId;
}

/** Architecture §6, rule registry statuses. */
export const RULE_STATUSES = [
  'UNIMPLEMENTED',
  'IMPLEMENTED_UNVERIFIED',
  'VERIFIED_AGAINST_CASES',
  'UNRESOLVED_RULING',
] as const;
export type RuleStatus = (typeof RULE_STATUSES)[number];

/** Architecture §11, fixture results. `UNSUPPORTED` and `UNTESTED` are never passes. */
export const FIXTURE_RESULTS = ['PASS', 'FAIL', 'UNSUPPORTED', 'UNTESTED'] as const;
export type FixtureResult = (typeof FIXTURE_RESULTS)[number];
