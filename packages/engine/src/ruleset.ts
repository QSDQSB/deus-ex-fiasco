import type {
  Decision,
  DecisionDraft,
  Diagnostic,
  EventDraft,
  EventEntry,
  GameConfig,
  Input,
  Json,
} from '@clocktower/domain';

/** What a ruleset wants to happen next when no human input is outstanding. */
export type Step =
  /** Commit these facts and ask again. */
  | { readonly kind: 'commit'; readonly events: readonly EventDraft[] }
  /** Stop: only a human can supply what comes next. */
  | { readonly kind: 'suspend'; readonly decisions: readonly DecisionDraft[] }
  /** The game is over. Must keep being returned for the same state. */
  | { readonly kind: 'terminal'; readonly outcome: Json }
  /** In scope, but no rule covers this situation. The kernel stops and reports it. */
  | { readonly kind: 'unsupported'; readonly diagnostic: Diagnostic };

/**
 * The contract between the kernel and a set of rules. Every member is a pure
 * function of its arguments: no clocks, randomness, I/O or hidden state. State
 * changes only through `apply`, so state is always the fold of the committed
 * events and can be rebuilt from the log alone.
 */
export interface Ruleset<S> {
  readonly id: string;
  readonly version: string;
  /** Check setup legality and produce the state before any event. */
  init(
    config: GameConfig,
    setup: Json,
  ):
    | { readonly ok: true; readonly state: S }
    | { readonly ok: false; readonly diagnostics: readonly Diagnostic[] };
  /** The only place state changes. */
  apply(state: S, event: EventEntry): S;
  /** Called only while no decision is pending. */
  step(state: S): Step;
  /** Why this input is not a legal answer to this decision; empty when it is. */
  validate(state: S, decision: Decision, input: Input): readonly Diagnostic[];
  /** The mechanical consequences of a validated input. */
  resolve(state: S, decision: Decision, input: Input): readonly EventDraft[];
  /**
   * Storyteller's ground-truth snapshot. This, not `S`, is what fixtures and
   * user interfaces read, so internal state can change shape freely.
   */
  view(state: S): Json;
}

// The state type is invariant, so a heterogeneous collection needs `any`.
// eslint-disable-next-line @typescript-eslint/no-explicit-any
export type AnyRuleset = Ruleset<any>;
