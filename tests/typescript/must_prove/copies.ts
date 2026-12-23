// Copies of arrays and objects, and assignments inside expressions.
export function logical(x?: number): number { let y = x; y ??= 1; return y; }
export function chain(x: number): number { let a: number, b: number; a = b = x + 1; return a * 100 + b; }
export function post(x: number): number { let i = x; const a = i++; const b = ++i; return a * 100 + b * 10 + i; }
export function order2(x: number, y: number): number { let i = x; return y - (i = 5) + i; }
export function inWhile(xs: number[]): number { let i = 0; let x: number | undefined; let t = 0; while ((x = xs[i++]) !== undefined) { if (x === 2) continue; t += x; } return t * 10 + i; }
export function fills(n: number, x: number): number[] { return new Array(n).fill(x); }
export function fromLen(n: number): number[] { return Array.from({ length: n }, (_, i) => i * i); }
export function froms(xs: number[]): number[] { return Array.from(xs, (x, i) => x + i); }
export function spreads(xs: number[], y: number): number[] { return [y, ...xs, y, ...xs]; }
export function spreadIsCopy(xs: number[], y: number): number { const a = [...xs]; a.push(y); return xs.length * 10 + a.length; }
export function spreadOwn(y: number): number { const a = [1]; const b = [...a]; a.push(y); return b.length; }
export function objs(o: { a: number; b: number }, x: number): { a: number; b: number; c: number } { return { ...o, b: x, c: o.b }; }
export function objOpt2(o: { a?: number }, x: number): { a: number } { return { ...o, a: x }; }
export function maxAll(xs: number[], y: number): number { return Math.max(y, ...xs); }
export function maxNone(xs: number[]): number { return Math.max(...xs); }
export function concats(xs: number[], y: number): number[] { return xs.concat([y], y, xs); }
export function pushAll(xs: number[]): number[] { const a: number[] = [7]; a.push(...xs, 8); return a; }
export function pushSelf(x: number): number { const a: number[] = [x, x]; a.push(...a); return a.length; }
export function stepAssign(n: number): number { let t = 0; let k = 0; for (let i = 0; i < n; k = i = i + 1) t += k; return t; }
export function arg(x: number): number { let i = x; return Math.max((i = 3), i); }
export function capt(x: number): number { let k = 1; const f = (y: number) => y + k; return f((k = x)); }
export function arrow(x: number): number { let k = 1; const f = (y: number) => (y = y + 1); return f(x) + k; }
export function spreadTwice(x: number): number { let i = 0; const f = (n: number): number[] => [n, n]; const a = [...f((i = i + x))]; return a.length * 100 + i; }
export function initTwo(x: number): number { let i = 1; const a = i, b = (i = x); return a * 100 + b; }
export function elem(x: number): number { const xs = [0, 0, 0]; let i = 0; xs[i++] = x; xs[i++] = i; return (xs[0] ?? 0) * 100 + (xs[1] ?? 0) * 10 + i; }
export function dead(x: number): number { let i = 0; const y = true ? x : (i = 5); return y + i; }
export function grid(g: number[][], i: number, j: number): number { return g[i]![j] ?? -1; }
export function grid2(g: { a: number }[], i: number): number { return g[i]!.a; }
export function total(g: number[][], i: number): number { let t = 0; for (const x of g[i]!) t += x; g[i]!.forEach((x) => { t += x; }); return t + g[i]!.map((x) => x).length; }
export function deepNull(o: { a: { b: number } | null }): number { return o.a!.b; }
export function chunk(xs: number[], n: number): number[][] { const out: number[][] = []; for (let i = 0; i < xs.length; i += n) out.push(xs.slice(i, i + n)); return out; }
// JavaScript spreads a tuple in `concat`, like any other array.
export function concatPair(xs: number[], p: [number, number]): number[] { return xs.concat(p, 5, p); }
export function concatPairs(ps: [number, number][], qs: [number, number][]): [number, number][] { return ps.concat(qs); }
export function chainTwice(g: number[][], x: number): number { const a = [0, 0, 0, 0, 0, 0]; if (g.length > 0) a[g[0]?.[0] ?? 0] += x; return a.reduce((n, y) => n + y, 0); }
