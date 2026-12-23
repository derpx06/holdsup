function first<T>(xs: readonly T[]): T {
  return xs[0];
}
/** The type says there is always one. */
export function firstOf(xs: number[]): boolean {
  return first(xs) === undefined;
}
function larger<T extends number>(a: T, b: T): T {
  return a > b ? a : b;
}
export function largerOf(a: number, b: number): number {
  return larger(a, b);
}
