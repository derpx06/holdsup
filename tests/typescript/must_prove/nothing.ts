// Values that can only be `undefined` or `null`, and names of fields that look like two.
const none = (n: number): undefined => {
  if (n < 0) throw new Error("x");
  return undefined;
};
const empty = (n: number): null => {
  if (n < 0) throw new Error("x");
  return null;
};
const isNone = <T,>(x: T): number => (x === undefined ? 1 : 2);
const given = <T,>(x?: T): number => (x === undefined ? 1 : 2);
const first = <T,>(xs: readonly T[]): T | undefined => xs[0];
export function generic(n: number): number {
  return isNone(none(n)) * 100 + given(none(n)) * 10 + isNone(first([empty(n)]));
}
export function fields(n: number): number {
  const o: { a: undefined; b?: undefined; c: null } = { a: none(n), c: null };
  const t: [undefined, null] = [undefined, null];
  return (o.a === undefined ? 1 : 2) * 100 + (o.b === undefined ? 1 : 2) * 10 + (t[0] === undefined && t[1] === null ? 1 : 2);
}
export function nulls(n: number): number {
  const xs = [null, null];
  return xs[n] === null ? 1 : xs[n] === undefined ? 2 : 3;
}
export function either(n: number): number {
  const xs: (number | undefined)[] = [undefined, undefined];
  return (xs[0] === undefined ? 1 : 2) * 10 + (xs.at(n) === undefined ? 1 : 2);
}
export function names(n: number): number {
  const one = { "a\0b": 1 };
  const two = { a: 1, b: 2 };
  const v = n > 1 ? one : two;
  return "a" in v ? 1 : 2;
}
export function noPlace(n: number): string {
  return `${n}`.slice(n).charAt(NaN);
}
