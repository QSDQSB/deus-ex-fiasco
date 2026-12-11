import type { AnyRuleset } from '@clocktower/engine';

/**
 * Every ruleset the runtime can play, keyed by the id that game configs and
 * fixtures use. Empty until the official sources are pinned (milestone M0):
 * rule behaviour enters this package only through a registry entry that cites
 * a pinned source. See CLAUDE.md in this directory.
 */
export const rulesets: Readonly<Record<string, AnyRuleset>> = {};
