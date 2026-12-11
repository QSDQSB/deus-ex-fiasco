# Clocktower — Project Specification & Architecture

**Status:** Architecture baseline, v0.2  
**Initial scope:** Trouble Brewing (TB), Bad Moon Rising (BMR), Sects & Violets (S&V)  
**Primary deliverable:** Deterministic Rule Framework and Non-Semantic Automation

## 1. Project purpose

Build a reliable software framework for assisting the human Storyteller of an offline Blood on the Clocktower game. Unlike a passive electronic grimoire, the framework executes mechanical rules, validates actions, manages effects and advances the game until human input is required. It is not an autonomous Storyteller, a player simulator or an LLM agent skill.

The long-term product may offer natural-language proposition evaluation, setup recommendations and contextual balance advice. These are consumers of the deterministic framework, not substitutes for it.

### Governing principles

- **Mechanical authority:** the engine executes explicitly defined rules; an LLM never supplies authoritative mechanical outcomes.
- **Soundness before coverage:** unsupported situations are surfaced, not silently guessed. Unsupported semantics may remain permanently delegated to humans; missing in-scope mechanical rules remain implementation gaps.
- **Human authority:** the Storyteller observes the physical game, supplies decisions and adjudicates meaning and behaviour.
- **Partial observability:** absence of a recorded social event is not evidence that it did not occur.
- **Sequential execution:** use the official phase/night order and explicit local resolution priorities; do not build a universal rule-conflict solver prematurely.
- **Compositional rules:** reuse common mechanical operations; allow explicit exceptions where rules require them.
- **Independence:** the core works without LLMs, network access, UI or external services.
- **Traceability:** mechanical outcomes must be attributable to rule definitions, inputs and recorded decisions.

## 2. Scope and release boundaries

### Phase 1 — Deterministic Rule Defining and Deterministic Non-Semantic Automation

Support the 75 characters across TB, BMR and S&V, each script played separately, with standard 5–15-player games. Lock the official rules, character almanacs, night sheets and applicable rulings to a documented version before implementation. Support setup, phase progression, character abilities, nominations, voting, executions, deaths, effects, registration, character/alignment changes and victory conditions.

Automate mechanical consequences of human inputs, not the inputs themselves. Where a rule permits discretion, expose legal choices or constraints and wait. Where a rule requires a semantic judgement, accept an explicit human adjudication and execute the mechanical consequences. No natural-language parsing is required.

Deliver a headless library/runtime, rule registry, machine-readable fixtures, automated test suite and minimal CLI or test harness capable of running complete games. A production grimoire UI is not required for this release.

### Phase 2 — Semantic Mapping and Deterministic Logical Evaluation

Build a typed proposition language and a deterministic, read-only evaluator over the Phase 1 state and history interfaces. Add an optional LLM-assisted natural-language mapper and an explicit external-fact interface. Support a bounded, extensible subset of game-related statements; correctness takes precedence over coverage. Human adjudication remains a normal fallback. Phase 2 is a distinct deliverable, not a prerequisite for Phase 1.

### Phase 3 — Storyteller Decision Assistance

Provide legal setup generation, structural balance checks, preference-based setup suggestions, Savant information generation, and contextual mid-game advice. Recommendations must be validated by the mechanical framework and accepted by the Storyteller. A live Storyteller UI may be developed independently of these phases.

### Phase 4 — Optional Inverse Reasoning and Simulation

Investigate possible-world inference, constraint solving and counterfactual analysis. These are research extensions, not commitments to exhaustive inference or calibrated win probabilities.

No initial commitment to arbitrary mixed scripts, Travellers, Fabled, homebrew, autonomous moderation, comprehensive social recording, exact player-belief inference or calibrated win probabilities. These exclusions do not imply that the architecture must prevent future support.

## 3. Architecture

```mermaid
flowchart TD
    H[Human Storyteller / player inputs] --> UI[CLI or Storyteller UI]
    UI --> API[Runtime API]
    API --> E[Sequential Mechanical Engine]
    R[Versioned Rule Registry and Character Rules] --> E
    E --> D[Shared Domain Model]
    E --> L[Event and Observation History]
    E --> P[Pending Decisions / Adjudications]
    P --> UI
    Q[Future Proposition Evaluator] --> D
    Q --> L
    A[Future Optional LLM Advisor / Mapper] --> Q
    A --> API
```

The future advisor uses read-only queries and proposes inputs; it cannot directly commit actions. The mechanical engine is the sole normal writer of authoritative mechanical state. The domain model is shared by execution and later analytical modules. No separate balance engine, generic inference engine or distributed infrastructure is required in Phase 1.

## 4. Domain model

Use stable identifiers and typed records. The following is a conceptual contract, not a frozen database schema.

| Entity | Responsibility |
|---|---|
| GameConfig | Script, ruleset version, seats, setup parameters, house-rule policy, random seed if used |
| GameState | Current mechanical state, phase/cursor, pending decisions, outcome |
| Player | Stable player ID, seat, display name |
| PlayerState | Actual character, actual alignment, actual life state, voting state and relevant perceived/apparent state |
| CharacterDefinition | Immutable role metadata, type, default alignment, ability references, setup modifiers, rule references |
| AbilityInstance | Ability definition, owner, source, acquisition/removal history, usage and ability-specific memory |
| Effect | Source ability, target, lifecycle, duration, applicability and effect-specific parameters |
| Action | Requested operation, actor, target and payload |
| Event | Committed mechanical fact with sequence, causal provenance and rule references |
| Decision | Pending choice, owner, constraints, visibility, continuation |
| Adjudication | Human-supplied fact or judgement, scope, time and provenance |
| Observation | Information actually delivered or publicly announced, recipients and time |
| ExternalFact | Explicitly recorded non-mechanical fact or named player set; may be incomplete |

### Required distinctions

- Actual character vs perceived character vs contextual registration.
- Character identity vs ability ownership vs ability effectiveness vs scheduled interaction.
- Actual alignment vs default character alignment vs registration.
- Actual life state vs apparent/public life state.
- Attack/death attempt vs actual death vs execution vs public announcement.
- Information generated or proposed vs information actually delivered.
- Temporary ability malfunction vs ability removal; ongoing effects vs already committed historical events.

A player may own multiple ability instances. Effects must retain independent source identities; removing one poisoning source must not indiscriminately remove other sources. Do not assume all effects share identical suspension or restoration semantics: derive these from the relevant rules.

## 5. Time and execution protocol

The game has a single ordered mechanical timeline. Use a monotonically ordered event sequence together with round, phase and local resolution cursor. Night schedules distinguish first and subsequent nights and account for relevant dynamic ability changes. Real-world timestamps may be recorded separately but are not the authority for mechanical ordering.

The runtime advances automatically until an external input, delivery confirmation, phase boundary or terminal state requires human involvement.

```text
Input / scheduled operation
  -> validate preconditions and input ownership
  -> establish intent and applicable rules
  -> resolve prevention / replacement / choices as required
  -> commit mechanical events
  -> resolve triggered consequences and update applicable effects
  -> check victory at the rule-defined checkpoint
  -> advance or suspend for the next required input
```

This is a default execution pattern, not a universal official priority order. Individual rules may require different local ordering or checkpoints. Explicitly encode such cases. Nested triggers can use a controlled resolution stack or queue; never rely on handler registration order for semantics. If effect dependencies create an unresolved cycle, suspend and surface the case rather than invent a fixed-point rule.

### Input categories

| Input | Contract |
|---|---|
| PlayerAction | Human records a player's action; engine validates it |
| StorytellerDecision | Selects among permitted alternatives |
| HumanAdjudication | Supplies meaning, behaviour or external facts the engine cannot observe |
| PhaseControl | Human signals real-world phase progression when required |
| DeliveryConfirmation | Records what was actually communicated or performed offline |
| Correction / Override | Explicit exceptional repair, with provenance and audit trail |

A pending decision includes a stable ID, state version, owner, source rule, input schema, legal constraints, visibility and continuation. Reject stale or invalid inputs without mutating state. Record random outcomes or reproducible random state. A human adjudication supplies a missing premise, not permission to bypass unrelated mechanical constraints.

## 6. Rule representation and composition

Adopt a hybrid of typed character definitions, ordinary deterministic handlers, reusable mechanical primitives and explicit interaction rules. Do not require all abilities to be expressed in a universal declarative language.

Common primitives should cover setup modification, scheduled actions, target selection, ability lifecycle, effect application/removal, registration, death attempts, protection, replacement, character/alignment changes, information constraints, nominations/voting and victory checks.

Character handlers request mechanical operations through controlled interfaces rather than arbitrarily mutating other players. Special interactions and applicable official jinxes may be explicit. The exact primitive set should emerge from tested representative characters rather than theoretical enumeration.

### Rule registry

Each rule entry should identify:

- Stable rule ID, source and ruleset version.
- Preconditions, triggering context and timing.
- Required outcomes, permitted choices, forbidden outcomes and human-adjudication requirements.
- Effect duration, priority or interaction exception where relevant.
- Implementation reference, independent test references and verification status.

Suggested statuses: `UNIMPLEMENTED`, `IMPLEMENTED_UNVERIFIED`, `VERIFIED_AGAINST_CASES`, `UNRESOLVED_RULING`. A passing test is evidence, not a mathematical proof of full correctness.

Official rules and rulings take precedence over local implementation convenience. Where official rules leave discretion, preserve it. Where authoritative guidance is missing, record the unresolved issue or an explicitly versioned house rule; do not label an invented priority as official.

### Representative architecture stress tests

| Characters | Mechanism |
|---|---|
| Poisoner, Empath, Drunk | Scheduled actions, malfunction, perceived identity |
| Spy, Recluse | Contextual registration and human choices |
| Virgin, Scarlet Woman | Triggered consequences and timing |
| Pukka, Innkeeper, Fool | Delayed death, protection and limited-use effects |
| Zombuul, Mastermind | Apparent death and modified victory |
| Philosopher, Barber, Pit-Hag | Dynamic ability and character lifecycle |
| Vortox, Mathematician | Global information constraints and causal attribution |
| Gossip, Savant, Cerenovus | External semantic judgement and discretionary decisions |

These are architectural test targets, not a claim that all listed characters can legally coexist in one base script. Use official script-specific fixtures. Measure whether additions remain local and whether existing rules regress.

## 7. State, history and offline synchronisation

Maintain an ordered, append-only history of committed events, external inputs and decisions, with snapshots as an optional optimisation. The initial state plus versioned rules and recorded inputs must reproduce the same mechanical history. An event log and a command log have different purposes: replaying committed events reconstructs state; re-executing inputs verifies rule behaviour.

Record causal links between an intent, prevention/replacement, committed outcome and subsequent triggers. Keep official observations separate from actual facts and from social claims. Record information delivery explicitly where it matters: a proposed answer is not evidence that a player heard it.

Undo and branching can repair software state, but cannot undo information already disclosed offline. Preserve the original delivery history and record corrections. Manual overrides are auditable exceptional operations, not ordinary legal actions; mark affected histories as corrected or nonconforming when appropriate.

## 8. Runtime API (conceptual)

```typescript
createGame(config, setup): GameHandle
validateSetup(config, setup): ValidationResult
getState(game): StateSnapshot
getPendingDecisions(game): Decision[]
getLegalActions(game, actor): ActionConstraints
validateInput(game, input): ValidationResult
advance(game, input?): TransitionResult
getHistory(game, query): HistoryResult
getPlayerView(game, playerId): PlayerView
explainResolution(game, eventId): RuleTrace
replay(initialState, recordedInputs, ruleset): ReplayResult
fork(game, sequence): GameHandle
```

`TransitionResult` includes the new state version, emitted events, pending decisions, proposed observations, diagnostics and rule trace. Exact signatures remain subject to the prototype. Legal-action queries may return constraints rather than enumerate all possible inputs. Player views expose only information permitted for that recipient; Storyteller queries may access ground truth. The optional LLM interface must enforce the same access boundaries.

## 9. Phase 2 — Semantic Mapping and Deterministic Logical Evaluation

Phase 1 does not interpret arbitrary statements. For Gossip, a human supplies the adjudicated truth of a confirmed public statement; the engine applies the relevant ability rules at the correct time. For Savant, the human supplies information and any truth judgements required to validate the mechanical constraints. For madness, the human observes behaviour and adjudicates it; the engine handles permitted consequences. Specific information rules, malfunction and registration must still be implemented mechanically where applicable.

In Phase 2, introduce a typed, read-only proposition language over snapshots, history and explicit external facts. The NLP mapper translates natural language into a candidate AST, never into executable arbitrary code or direct state mutations. A type checker and reference resolver validate the AST; a canonical rendering lets the Storyteller confirm meaning; a deterministic evaluator computes the result.

Example: “The closest Demon–Minion distance is smaller than the closest distance between two Outsiders.”

```text
min_distance(players(type=DEMON), players(type=MINION))
  < min_distance(players(type=OUTSIDER), players(type=OUTSIDER), distinct=true)
```

The expression requires explicit distance semantics, time reference, actual/registered identity basis, dead-player inclusion and empty-pair handling. External labels such as a Storyteller-confirmed set of female players map to player IDs, not inferred personal attributes.

Initial candidate primitives: sets, filters, pair relations, circular distance, counts, extrema, arithmetic, comparisons, Boolean operators, finite quantifiers and bounded history queries. No need to exhaust all possible statements. Unsupported or ambiguous mappings go to the Storyteller. Missing facts and undefined expressions are not false. Keep parsing status distinct from evaluation status and registration/discretion decisions. Confirmed ASTs are evaluated deterministically; a valid AST alone does not establish faithful parsing.

The proposition framework may be prototyped independently using fixture states, but is not a Phase 1 release requirement. Future inverse solving is a separate problem; do not require every expression to compile to SAT/ASP.

### Phase 2 architecture and contracts

```mermaid
flowchart TD
    N[Natural-language statement] --> M[Optional semantic mapper]
    M --> V[Type checking and reference resolution]
    V --> C[Canonical rendering and human confirmation]
    C --> E[Deterministic logical evaluator]
    S[Phase 1 state and history snapshots] --> E
    F[Storyteller-confirmed external facts] --> E
    E --> R[Truth result and evaluation trace]
    V --> H[Human clarification or adjudication]
    E --> H
    R --> I[Confirmed adjudication input to Phase 1]
    H --> I
```

The proposition subsystem is read-only with respect to mechanical state. Its result may supply a confirmed input to the runtime, which remains responsible for applying character rules and mechanical consequences. The mapper must never directly commit an action. A structured proposition may also be supplied without an LLM.

| Component | Responsibility |
|---|---|
| Typed Proposition Framework | Bounded, side-effect-free AST, type system, explicit operator semantics and canonical rendering |
| External Fact Interface | Typed player sets, relations, values and recorded events, with provenance, time and completeness metadata |
| Semantic Mapper | Candidate AST generation, reference binding and explicit ambiguity or unsupported-expression reporting |
| Logical Evaluator | Deterministic forward evaluation against a versioned snapshot, history and confirmed facts; calculation trace |

Distinguish parsing outcomes (`PARSED`, `AMBIGUOUS`, `UNSUPPORTED`) from evaluation outcomes (`TRUE`, `FALSE`, `UNKNOWN`, `UNDEFINED`, `DECISION_REQUIRED`). Define propagation of unresolved values through compound expressions. A registration-dependent query must use the applicable Phase 1 rule context rather than inventing a registered identity. Human confirmation establishes the intended interpretation; type checking alone cannot establish semantic fidelity.

External facts must distinguish complete sets from partial observations. For example, a confirmed set of female players may be complete for a particular statement, while a list of observed claims is not necessarily a complete record of all claims. Missing observations must not be interpreted as negative facts.

### Phase 2 definition of done

- [ ] Supported operators have documented types, semantics, time references and boundary behaviour, including empty sets and undefined aggregates.
- [ ] Confirmed expressions evaluate reproducibly without an LLM or network connection.
- [ ] Natural-language mapping produces validated candidate ASTs and a canonical interpretation for human confirmation.
- [ ] Unsupported, ambiguous or incomplete statements have an explicit human fallback; unresolved results never silently become false.
- [ ] External facts retain provenance, applicable time and completeness information.
- [ ] Evaluation results include a trace and snapshot reference; stale results cannot silently drive mechanical resolution.
- [ ] Independent fixtures cover compound logic, spatial relations, historical queries, missing facts and registration-sensitive cases.
- [ ] A held-out statement benchmark reports expressibility, parsing fidelity, evaluation correctness, false acceptance, abstention and human interaction cost. Coverage targets are set after baseline measurement, not assumed in advance.
- [ ] Gossip and Savant workflows demonstrate integration through the Phase 1 adjudication and information interfaces without direct state mutation.

No exhaustive natural-language coverage, arbitrary code execution, counterfactual semantics, inverse solving or player-belief inference is required. The supported subset may expand incrementally through tested primitives. The evaluator's correctness is conditional on confirmed semantics, accurate inputs and the applicable ruleset.

## 10. Phase 3 — Setup and balance assistance

Setup legality belongs to the core. Later setup assistance can enumerate or sample legal configurations under Storyteller preferences, identify known synergies/conflicts and explain structural trade-offs. No objective balance score is assumed.

Mid-game advice uses mechanical state, delivered observations and optional Storyteller context. The Storyteller may identify a disadvantaged side or a desired intervention; the advisor compares permitted alternatives and explains assumptions. It must not automatically bias information, punish successful play or equate mechanical advantage with actual win probability. False information is not inherently advantageous to evil. Real social context and player beliefs remain incompletely observable.

LLM tools may query state, rules, legal choices and confirmed propositions, generate candidates and explain trade-offs. Recommendations carry the state version and are revalidated when accepted by the Storyteller. The game continues normally when the model is unavailable.

## 11. Verification strategy

Construct independent expected outcomes from official rules and rulings before relying on implementation-generated tests. Coding agents can assist with implementation and test generation, but shared misunderstandings can produce passing incorrect tests.

Required test categories:

1. Primitive tests: effects, scheduling, registration, voting, death and victory mechanisms.
2. Character conformance: normal use, invalid targets, malfunction, lifecycle and discretionary branches as applicable.
3. Interaction tests: identified relevant within-script combinations and special rulings, not exhaustive theoretical combinations.
4. Temporal tests: first/subsequent nights, delayed effects, expiry, nested triggers and state changes.
5. Invariants: stable IDs, valid references, invalid input leaves state unchanged, consistent derived state and appropriate visibility.
6. Replay/regression: identical inputs and ruleset reproduce outcomes; corrections and branches preserve provenance.
7. End-to-end: complete games in all three scripts, including human pauses and semantic adjudication inputs.

Fixtures should specify initial state, input sequence, expected events/state/decisions, source rule and assumptions. Record `PASS`, `FAIL`, `UNSUPPORTED`, or `UNTESTED`; do not count unsupported mechanical rules as passes. Test legal alternatives as sets or constraints when rules allow discretion. Track known limitations and unresolved rulings separately.

## 12. Phase 1 definition of done

- [ ] Official ruleset and scope are versioned; all 75 base-script characters are registered.
- [ ] All identified in-scope mechanical rules are implemented and traceable to independent tests; no known unresolved in-scope mechanical gaps are hidden by fallback.
- [ ] Standard setup and complete game progression work for each of the three scripts separately.
- [ ] Deterministic non-semantic operations advance automatically; human decisions, observations and adjudications suspend/resume correctly.
- [ ] The engine validates actions and permitted choices, including applicable exceptions and local priority rules.
- [ ] State, effect and ability lifecycles, contextual registration, voting, execution and victory are tested.
- [ ] Recorded inputs reproduce mechanical outcomes under the same ruleset; corrections and delivery history remain auditable.
- [ ] No LLM, network, GUI or semantic parser is required to run the core.
- [ ] A headless API and minimal CLI/test harness demonstrate full games; rule traces explain outcomes.
- [ ] Unsupported semantic cases have an explicit human path; unresolved mechanical rulings and implementation defects are separately reported.

This is an engineering acceptance standard, not a claim of exhaustive formal verification. Release readiness requires human review of rule coverage and known defects.

## 13. Implementation plan and reuse decision

**M0 — Audit and specification.** Pin official sources. Inspect and run existing community projects against independent fixtures. Candidates from prior research: [Grimorium](https://github.com/csansoon/grimorium), [botc-asp](https://github.com/pnkfelix/botc-asp), [BOTC Storyteller Assistant](https://botcsta.vercel.app/), [botc-ai-storyteller-public](https://github.com/Olalall/botc-ai-storyteller-public). Check actual coverage, execution semantics, test quality, licensing and headless reuse. No adoption decision has been made.

**M1 — Vertical slice.** Implement or adapt domain records, sequential scheduler, input/decision protocol, event history and representative stress-test characters. Verify change locality and regression stability before expanding.

**M2 — Three-script coverage.** Extend common primitives and explicit exceptions using source-backed rule definitions and independently specified tests. Maintain a coverage ledger.

**M3 — Phase 1 acceptance.** Run full-game fixtures, replay, visibility and error-handling tests; resolve known in-scope gaps; document remaining limitations.

**M4 — Phase 2 proposition framework.** Prototype the typed AST and evaluator against fixture states, then integrate Phase 1 snapshots and external facts. Build the optional mapper, evaluate it on held-out statements and complete Phase 2 acceptance. Prototyping may overlap Phase 1 without becoming a dependency.

**M5 — Phase 3 decision assistance.** Build setup assistance, information generation and contextual advice; develop the live UI as needed. Prioritise measured utility rather than universal coverage.

**M6 — Optional Phase 4 research.** Assess inverse reasoning and simulation independently of product release readiness.

## 14. Suggested repository structure

```text
packages/
  domain/          # entities, state, inputs, events, decisions
  engine/          # scheduler, resolution, effects, registration, victory
  rulesets/        # shared primitives, TB, BMR, S&V, explicit exceptions
  propositions/    # Phase 2: typed read-only expressions and evaluator
  semantic-mapper/ # Phase 2: optional natural-language adapter
  advisor/         # later: optional LLM adapters
apps/
  cli/             # Phase 1 demonstration and testing
  storyteller/     # later: live UI
specs/
  architecture.md
  ruleset-registry/
  execution-semantics.md
  testing-standard.md
tests/
  fixtures/
  primitives/
  characters/
  interactions/
  replay/
  end-to-end/
```

This layout is illustrative. A modular monolith is sufficient; TypeScript is a plausible candidate, not a binding choice. Storage, deployment, language and libraries should follow the reuse audit and prototype.

## 15. Open decisions and risks

| Item | Status / mitigation |
|---|---|
| Official rule version and ambiguous rulings | Must be established from authoritative sources |
| Existing project reuse and licensing | Source audit and executable comparison outstanding |
| Exact local resolution priorities and effect dependencies | Derive from official cases; do not invent universal ordering |
| Ability/effect schema and handler signatures | Validate through vertical slice |
| Correction policy after offline disclosure | Define operational workflow with Storyteller testing |
| Mechanical completeness | Independent coverage review; no exhaustive proof assumed |
| Mapper coverage and accuracy | Later empirical benchmark; fallback is intentional |
| Balance recommendation quality | Later validation; no calibrated win-rate claim |
| Development effort | Not estimated reliably until reuse audit and prototype |

The architecture decisions in this document are a baseline derived from discussion, not a validated implementation. No source audit, code execution, official-rule conformance testing or performance benchmark has yet been completed for this specification.

## 16. Project summary

Phase 1 defines the rules precisely and executes deterministic, non-semantic mechanics automatically. Phase 2 maps supported natural-language statements into formal propositions and evaluates them deterministically. Preserve human observation, choice and adjudication. Extend through tested shared primitives and explicit exceptions. Treat LLMs as optional interfaces and advisors, never as the mechanical authority.
