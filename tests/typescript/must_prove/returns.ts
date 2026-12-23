// What a function given to `.forEach()` returns is dropped. What working it out changes is not.
export function sorts(a: number, b: number): number {
  const own = [a, b];
  [0].forEach(() => { return own.sort((x, y) => x - y); });
  return own[0]!;
}
export function sortsInParens(a: number, b: number): number {
  const own = [a, b];
  [0].forEach((i) => { if (i === 0) return (own.sort((x, y) => x - y)); return; });
  return own[0]!;
}
export function pushes(xs: number[]): number[] {
  const own: number[] = [];
  xs.forEach((x) => { if (x > 5) return own.push(x); return own.push(0); });
  return own;
}
export function assigns(xs: number[]): number {
  let last = -1;
  xs.forEach((x) => { return last = x; });
  return last;
}
export function counts(xs: number[]): number {
  let n = 0;
  xs.forEach(function () { return n++; });
  return n;
}
export function inside(xs: number[]): number {
  const own = [3, 1];
  xs.forEach(() => { return xs.forEach(() => { return own.sort((x, y) => x - y); }); });
  return own[0]!;
}
