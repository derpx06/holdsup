export function allOfNone(xs: number[]): boolean {
  return xs.every((x) => x > 500);
}
export function emptyReduce(xs: number[]): number {
  return xs.reduce((a, b) => a + b);
}
export function throwsInside(xs: number[]): number[] {
  return xs.map((x) => {
    if (x === 123) throw new Error("no");
    return x;
  });
}
/** The callback never gets to the item that makes it fail. */
export function stopsEarly(xs: number[]): boolean {
  return xs.some((x) => check(x));
}
function check(x: number): boolean {
  if (x === 999) throw new Error("no");
  return x === 1;
}
export function indexOfNaN(xs: number[]): boolean {
  return xs.indexOf(NaN) === -1 && xs.includes(NaN);
}
export function lastOnes(xs: number[], n: number): number[] {
  return xs.slice(-n);
}
export function byName(xs: number[]): number[] {
  return xs.map(more);
}
function more(x: number, by = 5): number {
  return x + by;
}
export function readsLate(x: number): number {
  let n = 1;
  const get = (): number => n;
  if (x === 12345) n = 2;
  return get();
}
export function resultIsDropped(xs: number[]): number {
  xs.map((x) => check(x));
  return 1;
}
/** Each step counts, even if the sum does not need it. */
export function order(xs: number[]): number {
  return xs.reduce((a, x) => a * 2 + x, 0);
}
