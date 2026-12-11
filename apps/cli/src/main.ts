import type { GameConfig, Json } from '@clocktower/domain';
import { advance, createGame, type AnyRuleset, type TransitionResult } from '@clocktower/engine';
import { formatLedger, runConformance } from '@clocktower/harness';
import { synthetic } from '@clocktower/harness/synthetic';
import { rulesets } from '@clocktower/rulesets';
import { createInterface } from 'node:readline';

/**
 * A thin driver over the runtime API. It holds no game logic: everything it
 * prints comes from a transition result, and everything it sends is an input.
 */
const root = new URL('../../..', import.meta.url).pathname;
const playable: Readonly<Record<string, AnyRuleset>> = { ...rulesets, synthetic };

const USAGE = `Usage:
  pnpm ledger [--synthetic]           Coverage ledger: every rule with its status and evidence.
  pnpm cli play <ruleset> <setup>     Play a game. <setup> is JSON; answers are read from stdin,
                                      one per line: [decision number] <payload JSON>
Rulesets: ${Object.keys(playable).join(', ')}`;

function ledger(args: readonly string[]): number {
  const selfTest = args.includes('--synthetic');
  const report = selfTest
    ? runConformance(
        {
          root,
          registryDir: `${root}packages/harness/synthetic/registry`,
          fixturesDir: `${root}packages/harness/synthetic/fixtures`,
        },
        { synthetic },
      )
    : runConformance(
        {
          root,
          registryDir: `${root}specs/ruleset-registry`,
          fixturesDir: `${root}tests/fixtures`,
        },
        rulesets,
      );
  console.log(formatLedger(report));
  return report.violations.length === 0 ? 0 : 1;
}

function show(result: TransitionResult<unknown>): void {
  for (const diagnostic of result.diagnostics) {
    console.log(`! ${diagnostic.code}: ${diagnostic.message}`);
  }
  for (const event of result.events) {
    console.log(
      `  #${String(event.seq)} ${event.type} ${JSON.stringify(event.payload)}  [${event.rules.join(', ')}]`,
    );
  }
  if (result.status === 'TERMINAL') console.log(`Game over: ${JSON.stringify(result.outcome)}`);
  if (result.status === 'BLOCKED') console.log('The engine cannot continue from here.');
  result.pending.forEach((decision, index) => {
    console.log(
      `? ${String(index + 1)}. ${decision.kind} [${decision.rule}] ${decision.prompt} ${JSON.stringify(decision.constraints)}`,
    );
  });
}

async function play(args: readonly string[]): Promise<number> {
  const [id, setupText] = args;
  const ruleset = id === undefined ? undefined : playable[id];
  if (!ruleset || setupText === undefined) {
    console.error(USAGE);
    return 2;
  }
  const config: GameConfig = { ruleset: ruleset.id, rulesetVersion: ruleset.version, players: [] };
  const created = createGame(ruleset, config, JSON.parse(setupText) as Json);
  if (!created.ok) {
    for (const diagnostic of created.diagnostics)
      console.error(`! ${diagnostic.code}: ${diagnostic.message}`);
    return 1;
  }
  let result = advance(ruleset, created.game);
  show(result);

  for await (const line of createInterface({ input: process.stdin })) {
    if (result.status !== 'SUSPENDED') break;
    const match = /^\s*(?:(\d+)\s+)?(.+)$/.exec(line);
    if (!match) continue;
    const decision = result.pending[Number(match[1] ?? '1') - 1];
    let payload: Json;
    try {
      payload = JSON.parse(match[2] ?? '') as Json;
    } catch {
      console.log('! the answer must be JSON');
      continue;
    }
    if (!decision) {
      console.log('! no pending decision has that number');
      continue;
    }
    result = advance(ruleset, result.game, {
      kind: decision.kind,
      decisionId: decision.id,
      stateVersion: result.stateVersion,
      payload,
    });
    show(result);
  }
  return result.status === 'TERMINAL' ? 0 : 1;
}

const [command, ...rest] = process.argv.slice(2);
if (command === 'ledger') process.exitCode = ledger(rest);
else if (command === 'play') process.exitCode = await play(rest);
else {
  console.error(USAGE);
  process.exitCode = 2;
}
