export function largest(xs: number[]): number {
  let m = 0;
  for (const x of xs) if (x > m) m = x;
  return m;
}
export function sum(xs: number[]): number {
  let t = 0;
  for (let i = 1; i < xs.length; i++) t += xs[i];
  return t;
}
export function pastTheEnd(xs: number[]): number {
  let t = 0;
  for (let i = 0; i <= xs.length; i++) t += xs[i];
  return t;
}
export function search(xs: number[], x: number): number {
  let lo = 0;
  let hi = xs.length - 1;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (xs[mid] === x) return mid;
    if (xs[mid] < x) lo = mid + 1;
    else hi = mid - 1;
  }
  return -1;
}
export function average(xs: number[]): number {
  return sumAll(xs) / xs.length;
}
function sumAll(xs: number[]): number {
  let t = 0;
  for (const x of xs) t += x;
  return t;
}
export function distinct(xs: number[]): number[] {
  const out: number[] = [];
  for (let i = 0; i < xs.length; i++) if (i === 0 || xs[i] !== xs[i - 1]) out.push(xs[i]);
  return out;
}
export function replaceFirst(xs: number[]): number {
  let ys = [0, 0];
  const before = ys[0];
  ys[0] = xs.length;
  return before + ys[0];
}
export function countdown(n: number): number {
  let steps = 0;
  do {
    n--;
    steps++;
  } while (n > 0);
  return steps;
}
export function skips(xs: number[]): number {
  let n = 0;
  for (const x of xs) {
    if (x === 0) continue;
    if (x > 90) break;
    n++;
  }
  return n;
}

export function inserted(list: number[], at: number): number[] {
  const xs = [...list];
  xs.splice(at, 0, 7);
  return xs;
}

export function cut(list: number[], from: number, count: number): number[] {
  const xs = [...list];
  return xs.splice(from, count);
}
