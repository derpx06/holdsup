// Functions as values.
function tw(cb: (g: () => number) => number, x: number): number { return cb(() => x); }
export function twice(p: number): number { return tw((g) => tw((h) => g() * 10 + h(), 3), p); }
function apply<T, R>(f: (x: T) => R, x: T): R { return f(x); }
export function nested(x: number, y: number): number { return apply((a) => apply((b) => a - b, y), x); }
export function later(x: number): number { let k = 1; const f = () => k; k = 5; return apply(f, x) + x; }
function myMap<T, R>(xs: T[], f: (x: T, i: number) => R): R[] { const out: R[] = []; for (let i = 0; i < xs.length; i++) out.push(f(xs[i]!, i)); return out; }
export function mapped(xs: number[], k: number): boolean[] { return myMap(xs, (x, i) => x + i > k); }
function sumBy(array: readonly any[], fn?: (item: any) => number): number { return (array || []).reduce((acc, item) => acc + (fn ? fn(item) : item), 0); }
export function sums(xs: number[]): number { return sumBy(xs); }
export function sums2(xs: { n: number }[]): number { return sumBy(xs, (x) => x.n); }
function pickMax<T>(a: T[], getter?: (x: T) => number): T | undefined { const get = getter ?? ((v: any) => v); let best = a[0]; for (const x of a) if (get(x) > get(best)) best = x; return best; }
export function maxOf(xs: number[]): number | undefined { return pickMax(xs); }
export function maxBy(xs: { n: number }[]): number { const b = pickMax(xs, (x) => -x.n); return b === undefined ? 0 : b.n; }
export function each(xs: number[]): number { let n = 0; let last = -1; xs.forEach((x, i) => { if (x === 2) return; n += x; last = i; }); return n * 10 + last; }
export function eachNested(xs: number[]): number { let n = 0; xs.forEach((x) => { xs.forEach((y) => { if (y > x) return; n++; }); if (x === 1) return; n += 100; }); return n; }
export function eachIn(xs: number[]): number { let n = 0; for (const a of xs) { xs.forEach((x) => { if (x === a) return; n++; }); if (a === 3) break; } return n; }
export function eachPush(xs: number[]): number[] { const out: number[] = []; xs.forEach((x) => { out.push(x + 1); }); return out; }
export function bools(xs: (number | null)[]): number { return xs.filter(Boolean).length; }
export function abs(xs: number[]): number[] { return xs.map(Math.abs); }
function voidy(cb: () => void): boolean { return cb() === undefined; }
export function lies(x: number): boolean { return voidy(() => x); }
function isNum(x: unknown): x is number { return typeof x === "number" && x !== 7; }
export function guard(x: number | undefined): number { return isNum(x) ? x + 1 : -1; }
export function asNum(x: number | undefined): number { return (x as number) + 1; }
export function asLie(x: number): boolean { return (x as unknown as boolean) === true; }
export function loopVar(xs: number[]): number { let t = 0; for (const x of xs) { const g = () => x; t = t * 10 + apply(g, 0); } return t; }
