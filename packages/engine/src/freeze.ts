/**
 * Freeze a value and everything it contains. The kernel freezes all state and
 * history, so a rule that tries to mutate another player's state in place
 * throws instead of silently corrupting the game.
 */
export function deepFreeze<T>(value: T): T {
  if (typeof value !== 'object' || value === null || Object.isFrozen(value)) return value;
  Object.freeze(value);
  for (const child of Object.values(value)) deepFreeze(child);
  return value;
}
