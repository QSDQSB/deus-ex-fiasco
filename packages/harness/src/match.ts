import type { Json } from '@clocktower/domain';

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === 'object' && value !== null && !Array.isArray(value);

const show = (value: unknown): string => (value === undefined ? 'nothing' : JSON.stringify(value));

/**
 * Where `actual` fails to match `expected`, as readable lines; empty on a match.
 * Objects match as subsets, arrays by length and position, the rest by equality.
 */
export function mismatches(actual: unknown, expected: Json, path: string): string[] {
  if (Array.isArray(expected)) {
    if (!Array.isArray(actual)) return [`${path}: expected a list, got ${show(actual)}`];
    const found: string[] = [];
    if (actual.length !== expected.length) {
      found.push(
        `${path}: expected ${String(expected.length)} item(s), got ${String(actual.length)}: ${show(actual)}`,
      );
    }
    expected.forEach((item: Json, index) => {
      if (index < actual.length) {
        found.push(...mismatches(actual[index], item, `${path}[${String(index)}]`));
      }
    });
    return found;
  }
  if (isRecord(expected)) {
    if (!isRecord(actual)) return [`${path}: expected an object, got ${show(actual)}`];
    return Object.entries(expected).flatMap(([key, value]) =>
      mismatches(actual[key], value, `${path}.${key}`),
    );
  }
  return actual === expected ? [] : [`${path}: expected ${show(expected)}, got ${show(actual)}`];
}
