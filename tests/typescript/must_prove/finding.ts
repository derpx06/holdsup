// Finding an item, and taking apart what the function changes.
type Line = { sku: number; n: number; tag?: number };
export function find(xs: number[], least: number): number { return xs.find((x) => x > least) ?? -1; }
export function findLine(lines: Line[], sku: number): number { const line = lines.find((l) => l.sku === sku); return line === undefined ? 0 : line.n; }
export function findTag(lines: Line[]): number | undefined { return lines.find(({ tag }) => tag)?.tag; }
export function findMissing(xs: (number | undefined)[]): number { const x = xs.find((x, i) => i > 0); return x === undefined ? 1 : 2; }
export function findIndex(xs: number[], x: number): number { return xs.findIndex((y, i) => y === x && i > 0); }
export function at(xs: number[], i: number): number | undefined { return xs.at(i); }
export function last(xs: number[]): number { return xs.at(-1) ?? 0; }
export function atOdd(xs: number[]): number { return (xs.at(NaN) ?? 1) * 100 + (xs.at(-1.9) ?? 1) * 10 + (xs.at(-Infinity) ?? 1); }
export function atMissing(xs: (number | undefined)[], i: number): boolean { return xs.at(i) === undefined; }
export function entries(xs: number[]): number { let n = 0; for (const [i, x] of xs.entries()) { if (x > 5) continue; n += i * 10 + x; } return n; }
export function entriesLine(lines: Line[]): number { let n = 0; for (const [i, { n: m }] of lines.entries()) n += i * m; return n; }
export function entriesIndex(xs: number[]): number { let last = -1; for (const [i] of xs.entries()) last = i; for (const [, x] of xs.entries()) last += x; return last; }
export function entriesLet(xs: number[]): number { let n = 0; for (let [i, x] of xs.entries()) { i += 1; x *= i; n += x; } return n; }
const STEPS = [10, 20, 30];
export function table(x: number): number { return STEPS.find((s) => s >= x) ?? STEPS.at(-1)!; }
export function counts(xs: number[]): number {
  const counts = { small: 0, big: 0 };
  for (const x of xs) if (x > 5) counts.big += 1; else counts.small += 1;
  const { small, big: large } = counts;
  counts.small = 100;
  return small + large * 10;
}
export function firstOf(xs: number[]): number {
  const out: number[] = [];
  for (const x of xs) out.push(x + 1);
  const [first, second = 7] = out;
  if (out.length > 0) out[0] = 50;
  return (first ?? 0) * 100 + second;
}
