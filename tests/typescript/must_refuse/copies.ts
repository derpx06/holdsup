// Copies of arrays and objects, and assignments inside expressions.
export function twiceIndex(x: number): number { const xs = [1, 2, 3]; let i = 0; xs[i++] += x; return i * 100 + (xs[0] ?? 0); }
export function order(x: number): number { let i = x; return i + (i = 5); }
export function lazy(x: number): number { let i = 0; if (x > 3 && (i = 7) > 0) return i; return i; }
export function objs2(o: { a: number; b: number }, x: number): { a: number; b: number } { return { a: x, ...o }; }
export function objOpt(o: { a?: number }): { a: number } { return { a: 1, ...o }; }
const hit = (x: number): number => Math.max(0, 1 - Math.abs(x * 3 + 5 - 22962968));
type Pair = [number, number];
// TypeScript's type for `concat` says that these add a pair. They add its two numbers.
export function addsPair(x: number): number { const p: Pair = [x, 1]; const ps: Pair[] = [[1, 1]]; return ps.concat(p).reduce((n, q) => n + (hit(q[0]) | 0), 0); }
export function addsPairLiteral(x: number): number { const ps: Pair[] = [[1, 1]]; return ps.concat([x, 1]).reduce((n, q) => n + (hit(q[0]) | 0), 0); }
export function addsPairMaybe(x: number, p?: Pair): number { const ps: Pair[] = [[1, 1]]; return ps.concat(p!).reduce((n, q) => n + (hit(q[0]) | 0), 0) + x * 0; }
