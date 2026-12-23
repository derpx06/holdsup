// The same as in must_prove, with rules that forget the missing one.
type Some = { a?: number; b: number };

function positive(x: number): number {
  if (x < 1) throw new RangeError("not positive");
  return x;
}
export function given({ a = 4, b }: Some): number {
  return a * 10 + b;
}
export function chained(o: { a?: number; b?: number }): number {
  const { a = 1, b = a + 1 } = o;
  return b - a;
}
export function nullStays(o: { a?: number | null }): number {
  const { a = 4 } = o;
  return a ?? -1;
}
export function late(o: Some): number {
  const { a = positive(o.b) } = o;
  return a;
}
export function items(xs: number[]): number {
  const [a = 5, b = a] = xs;
  return a * 100 + b;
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
export function first(c: boolean, n: number): { n: number } {
  return { ...(c && { n: 7 }), n };
}
export function there(c: boolean, n: number): boolean {
  const o = { b: 1, ...(c && { a: n }) };
  return "a" in o;
}
export function sorts(xs: number[]): number {
  const ys = [...xs];
  ys.sort((a, b) => a - b);
  return ys[0] ?? 0;
}
export function sortsLast(xs: number[]): number[] {
  const ys = [...xs];
  return ys.sort((a, b) => b - a);
}
export function inFunction(xs: number[]): number {
  const ys = [...xs];
  const first = (): number => ys[0] ?? 0;
  const before = first();
  ys.sort((a, b) => b - a);
  return first() - before;
}
export function inCallback(xs: number[]): number {
  const ys = [...xs];
  [1].forEach(() => { ys.sort((a, b) => b - a); });
  return ys[0] ?? 0;
}
