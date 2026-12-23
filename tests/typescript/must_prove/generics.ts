import quarter, { LIMIT } from "./generics_constants";

function same<T>(x: T): T {
  return x;
}
export function generic(x: number): number {
  return same(x);
}
function last<T>(xs: readonly T[], other: T): T {
  return xs.length === 0 ? other : xs[xs.length - 1];
}
function isAbsent<T>(x: T): boolean {
  return x === undefined;
}
function either<A, B>(a: A, b: B, first: boolean): { a?: A; b?: B } {
  if (first) return { a };
  return { b };
}
/** The same function for three kinds of values. */
export function kinds(x: number, b: boolean, k: "a" | "b"): boolean {
  return same(same(x)) === x && same(b) === b && same(k) === k;
}
export function lastOr(xs: number[], other: number): number {
  return last(xs, other);
}
export function absent(x: number | undefined): boolean {
  return isAbsent(x);
}
export function oneOfTwo(x: number, b: boolean): number {
  return either(x, b, b).a ?? -1;
}
export function near(x: number, by = quarter): boolean {
  return x < by && x < LIMIT;
}
function field<T, K extends keyof T>(o: T, k: K): T[K] {
  return o[k];
}
export function byKey(x: number): number {
  return field({ x }, "x");
}
