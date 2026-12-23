// Copies of arrays and objects, and assignments inside expressions.
export function around(xs: number[], y: number): number[] { return [y, ...xs, y]; }
export function pushAll(xs: number[]): number[] { const a: number[] = [7]; a.push(...xs, 8); return a; }
export function joined(xs: number[], ys: number[]): number[] { return xs.concat(ys); }
export function change(o: { a: number; b: number }, x: number): { a: number; b: number } { return { ...o, b: x }; }
export function filled(n: number): number[] { return new Array(n).fill(0); }
export function squares(n: number): number[] { return Array.from({ length: n }, (_, i) => i * i); }
export function largest(xs: number[]): number { return Math.max(0, ...xs); }
export function largestOfNone(xs: number[]): number { return Math.max(...xs); }
export function walks(xs: number[]): number { let i = 0; let x: number | undefined; while ((x = xs[i++]) !== undefined) if (x === 12345) return -1; return i; }
export function chained(x: number): number { let a: number, b: number; a = b = x; b += 1; return a - b; }
export function oldAndNew(x: number): number { let i = x; const a = i++; const b = ++i; return b - a; }
export function defaults(x: number | undefined): number { let y = x; y ??= 12345; return y; }
export function falsy(x: number): number { let y = x; y ||= 12345; return y; }
export function cell(g: number[][], i: number, j: number): number { return g[i]![j] ?? -1; }
export function inParens(x: number): number { let y: number | undefined = 1; let n = 1; [x, x].forEach(() => { n = y === undefined ? 2 : 1; if (x === 12345) (y) = undefined; }); return n; }
const rare = (x: number): boolean => x * 3 + 5 === 22962968;
export function addsPair(xs: number[], x: number): number { const p: [number, number] = [x, 1]; return xs.concat(p).reduce((n, y) => n + (rare(y) ? 1 : 0), 0); }
export function addsPairs(x: number): number { const p: [number, number] = [x, 1]; return [0].concat(p, 7, p).length - (rare(x) ? 1 : 0); }
