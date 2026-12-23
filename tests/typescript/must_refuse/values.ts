// Functions as values.
function apply<T, R>(f: (x: T) => R, x: T): R { return f(x); }
export function shadow(x: number): number { const f = (x: number) => (y: number) => x + y; return f(x)(1); }
function isNum(x: unknown): x is number { return typeof x === "number" && x !== 7; }
export function guardElse(x: number | undefined): number { return isNum(x) ? 1 : x === undefined ? 2 : 3; }
export function rec(x: number): number { const go = (f: () => number, n: number): number => n <= 0 ? f() : go(() => f() + 1, n - 1); return go(() => 0, x); }
export function asLie2(x: number | undefined): number { const y = x as number; return y; }
export function cond(x: number, b: boolean): number { const f = b ? (v: number) => v + 1 : (v: number) => v - 1; return f(x); }
export function own(x: number): number { const o = [1]; const p = o as readonly number[]; o.push(x); return p.length; }
export function own2(x: number): number { const o = [1]; const r = apply((q) => q, o); o.push(x); return r.length; }
export function own3(x: number): number { const o = [1]; let r: number[] = []; [x].forEach(() => { r = o; }); o.push(x); return r.length; }
export function extra(x: number): number { return apply(function (this: void, a: number) { return a; } as (x: number) => number, x); }
