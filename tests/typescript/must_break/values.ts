// Functions as values.
function apply<T, R>(f: (x: T) => R, x: T): R { return f(x); }
function twoOf(f: (g: () => number) => number, x: number): number { return f(() => x); }
/** `twoOf` is at work twice here, with two different `x`. */
export function twice(p: number): number { return twoOf((g) => twoOf((h) => g() - h(), 3), p); }
export function later(x: number): number { let k = 1; const f = () => k; k = x; return apply(f, 0); }
export function each(xs: number[]): number { let n = 0; xs.forEach((x) => { if (x === 12345) return; n += 1; }); return n; }
export function eachIndex(xs: number[]): number { let last = -1; xs.forEach((_x, i) => { last = i; }); return last; }
function sumBy(xs: readonly any[], f?: (x: any) => number): number { return (xs || []).reduce((t, x) => t + (f ? f(x) : x), 0); }
export function sums(xs: number[]): number { return sumBy(xs); }
export function sumsBy(xs: { n: number }[]): number { return sumBy(xs, (x) => x.n); }
function isSmall(x: unknown): x is number { return typeof x === "number" && x !== 12345; }
export function guarded(x: number | undefined): number { return isSmall(x) ? 1 : 0; }
export function truthy(xs: (number | null)[]): number { return xs.filter(Boolean).length; }
export function asNumber(x: number | undefined): number { return (x as number) + 1; }
export function asFlag(x: number): boolean { return (x as unknown as boolean) === true; }
function calls(f: () => void): boolean { return f() === undefined; }
export function notVoid(x: number): boolean { return calls(() => x); }
export function through<T>(xs: T[], d: T): T { return xs[1] ?? d; }
