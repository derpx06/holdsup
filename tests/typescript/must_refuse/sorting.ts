// Where JavaScript leaves the order open, or where the array has another name.
export function nan(xs: number[]): number {
  return [...xs].sort((a, b) => a - b)[0] ?? 0;
}
export function always(xs: number[]): number {
  return [...xs].sort(() => -1)[0] ?? 0;
}
export function oneWay(xs: number[]): number {
  return [...xs].sort((a, b) => (a < b ? -1 : 0))[0] ?? 0;
}
export function half(xs: number[]): number {
  return [...xs].sort((a, b) => (a > b ? 1 : 0))[0] ?? 0;
}
/** Two that are close count as the same, which can't be passed on. */
export function near(xs: number[]): number {
  return [...xs].sort((a, b) => (Math.abs(a - b) < 2 ? 0 : a - b))[0] ?? 0;
}
export function round(xs: number[]): number {
  return [...xs].sort((a, b) => (a === b ? 0 : (b - a + 3) % 3 === 1 ? -1 : 1))[0] ?? 0;
}
export function byText(xs: number[]): number {
  return [...xs].sort()[0] ?? 0;
}
export function inPlace(xs: number[]): number {
  xs.sort((a, b) => a - b);
  return xs[0] ?? 0;
}
export function inPlaceToo(xs: number[]): number {
  const ys = xs.sort((a, b) => a - b);
  return ys[0] ?? 0;
}
export function own(x: number): number {
  const xs = [x, 1];
  const ys = xs.sort((a, b) => a - b);
  return xs[0] + ys[0];
}
export function throws(xs: number[]): number {
  return [...xs].sort((a, b) => { if (a === 5) throw new Error("five"); return a - b; })[0] ?? 0;
}
export function missing(xs: (number | undefined)[]): number {
  return [...xs].sort((a, b) => (a ?? 0) - (b ?? 0))[0] ?? 0;
}
export function counted(xs: number[]): number {
  let n = 0;
  const ys = [...xs].sort((a, b) => { n += 1; return a - b; });
  return n + ys.length;
}
export function again(xs: number[], d: number): number {
  if (d < 0) throw new Error("below zero");
  return d === 0 ? 0 : ([...xs].sort((a, b) => a - b + again([a], d - 1))[0] ?? 0);
}
function count(n: number): number {
  return n <= 0 ? 0 : 1 + count(n - 1);
}
export function throughAnother(xs: number[]): number {
  return [...xs].sort((a, b) => count(a) - count(b))[0] ?? 0;
}
export function big(xs: bigint[]): bigint {
  return [...xs].sort((a, b) => (a - b) as any)[0] ?? 0n;
}
/** For one value of `x`, the two only compare the same way round if the smaller one comes first. */
export function rarely(x: number): number {
  return [x, 1000000].sort((a, b) => (a > b ? (b === 700001 ? 0 : 1) : a < b ? -1 : 0))[0];
}
/** Whether this throws depends on which of the two items comes first in the call, and Node.js doesn't throw. */
export function throwsRarely(x: number): number {
  return [x, 1].sort((a, b) => { if (a === 700001) throw new Error("that one"); return a - b; })[0];
}
