// Fields and items that can be missing: default values in a pattern, and what a spread puts into an object.
type Some = { a?: number; b: number };
type Shape = { kind: "disc"; n: number } | { kind: "dot" } | { kind: "rect"; n: number; h?: number };

function positive(x: number): number {
  if (x < 1) throw new RangeError("not positive");
  return x;
}
export function given({ a = 4, b }: Some): number {
  return a * 10 + b;
}
export function chained(o: { a?: number; b?: number }): number {
  const { a = 1, b: other = a + 1 } = o;
  return a * 10 + other;
}
export function deeper(o: { p?: { q?: number } }): number {
  const { p: { q = 3 } = {} } = o;
  return q;
}
export function nullStays(o: { a?: number | null }): number {
  const { a = 4 } = o;
  return a === null ? -1 : a;
}
/** The default only runs if there is no `a`. */
export function late(o: Some): number {
  const { a = positive(o.b) } = o;
  return a;
}
export function items(xs: number[]): number {
  const [a = 5, , b = a] = xs;
  return a * 100 + b;
}
export function rest(o?: { a?: number }): number {
  const { a = 4 } = o ?? {};
  return a;
}
export function when(c: boolean, n: number): Some {
  return { b: 1, ...(c ? { a: n } : {}) };
}
export function whenAnd(n: number): Some {
  return { b: 1, ...(n && { a: n }) };
}
export function keeps(c: boolean, n: number): { n: number } {
  return { n: 1, ...(c && { n }) };
}
export function eitherOne(c: boolean, n: number): { a?: number; c?: number } {
  return { ...(c ? { a: n } : { c: n }) };
}
export function maybeAll(o: { n: number } | null | undefined): { n: number; k: number } {
  return { n: 1, k: 2, ...o };
}
export function orNothing(o?: { n: number }): { n: number } {
  return { n: 1, ...(o ?? {}) };
}
/** The literal says what is there. */
export function there(c: boolean, n: number): boolean {
  const o = { b: 1, ...(c && { a: n }) };
  return "a" in o;
}
export function sorts(xs: number[]): number[] {
  const ys = xs.slice();
  ys.sort((a, b) => a - b);
  ys.push(9);
  return ys;
}
export function sortsLast(xs: number[]): number[] {
  const ys = [...xs];
  return ys.sort((a, b) => b - a);
}
export function shapes(xs: number[]): Shape[] {
  return xs.map((x) => (x > 5 ? { kind: "disc", n: x } : x > 3 ? { kind: "rect", n: x } : { kind: "dot" }));
}
/** The default of `q` never runs. */
export function unused(x: number): number {
  const by = (p: number, q = (10 + 0) && p): number => p + q;
  return by(x, 1);
}
export function hasField(x: number): boolean {
  const o: { a?: number } = { a: x };
  return "a" in o;
}
export function patternDefault({ a = 1 }: { a?: number }): number {
  return a;
}
const pair = (n: number) => ({ n, k: n + 1 });
export function twoOfADefault(o: { a?: { n: number; k?: number } }): number {
  const { a: { n, k = 4 } = pair(2) } = o;
  return n + k;
}
export function twoOfAParameter({ n, k }: { n: number; k: number } = pair([5, 2][1] ?? 0)): number {
  return n + k;
}
type Either = { c: number; a?: number; b?: number };
const total = (o: Either) => o.c + (o.a ?? 0) + (o.b ?? 0);
export function oneOfTwo(n: number, c: boolean): number {
  return total({ c: [1, 2][n] ?? 5, ...(c ? { a: n } : { b: 1 }) });
}
