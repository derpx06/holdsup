export type Line = { qty: number; price: number; off?: number };

export function sum(xs: number[]): number {
  let t = 0;
  for (const x of xs) t += x;
  return t;
}
export function largest(xs: number[]): number {
  if (xs.length === 0) throw new RangeError("empty");
  let m = xs[0];
  for (let i = 1; i < xs.length; i++) if (xs[i] > m) m = xs[i];
  return m;
}
export function evens(xs: number[]): number[] {
  const out: number[] = [];
  for (const x of xs) {
    if (x % 2 !== 0) continue;
    out.push(x);
  }
  return out;
}
export function indexOf(xs: number[], x: number): number {
  let i = 0;
  while (i < xs.length) {
    if (xs[i] === x) return i;
    i++;
  }
  return -1;
}
export function total(lines: Line[]): number {
  let t = 0;
  for (const { qty, price, off } of lines) t += qty * price - (off ?? 0);
  return t;
}
export function swap([a, b]: [number, number]): [number, number] {
  return [b, a];
}
export function counts(xs: number[]): { small: number; large: number } {
  const out = { small: 0, large: 0 };
  for (const x of xs) {
    if (x < 50) out.small++;
    else out.large += 1;
  }
  return out;
}
export function sort3(a: number, b: number, c: number): number[] {
  const xs = [a, b, c];
  for (let i = 0; i < 2; i++) {
    for (let j = 0; j < 2 - i; j++) {
      if (xs[j] > xs[j + 1]) {
        const t = xs[j];
        xs[j] = xs[j + 1];
        xs[j + 1] = t;
      }
    }
  }
  return xs;
}
export function firstOr(xs: number[], other: number): number {
  return xs[0] ?? other;
}
export function outside(xs: number[]): boolean {
  return xs[xs.length] === undefined && xs[-1] === undefined && xs[0.5] === undefined && xs[NaN] === undefined;
}
export function freshEachTime(n: number): number {
  let row = [0];
  for (let i = 0; i < 3; i++) {
    row = [i];
    row.push(n);
  }
  return row.length;
}
export function lateValue(n: number): number {
  let y: number;
  if (n > 5) y = 1;
  else y = 2;
  return y;
}
export function untilZero(n: number): number {
  let steps = 0;
  do {
    n = Math.floor(n / 2);
    if (n === 7) break;
    steps++;
  } while (n > 0);
  return steps;
}

// As in the package `motion-utils`.
export function moveItem<T>([...arr]: T[], fromIndex: number, toIndex: number) {
  const startIndex = fromIndex < 0 ? arr.length + fromIndex : fromIndex;
  if (startIndex >= 0 && startIndex < arr.length) {
    const endIndex = toIndex < 0 ? arr.length + toIndex : toIndex;
    const [item] = arr.splice(fromIndex, 1);
    arr.splice(endIndex, 0, item);
  }
  return arr;
}

export function moveNumber(list: number[], from: number, to: number): number[] {
  return moveItem(list, from, to);
}

export function cutOut(list: number[], from: number, count: number): [number[], number[]] {
  const xs = [...list];
  const out = xs.splice(from, count, 70, 71);
  return [xs, out];
}

export function cutOff(list: number[], from: number): [number[], number[]] {
  const xs = [...list];
  const out = xs.splice(from / 2);
  return [xs, out];
}

export function removed(list: number[], x: number): number[] {
  const xs = list.slice();
  const i = xs.indexOf(x);
  if (i > -1) xs.splice(i, 1);
  return xs;
}

/** Both are arrays of their own, so both can change. */
export function halves(list: number[]): number[][] {
  const first = [...list];
  const second = first.splice(first.length / 2);
  second.push(-1);
  first.push(-2);
  return [first, second];
}
