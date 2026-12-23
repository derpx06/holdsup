// Values that can be missing in two ways.
function first<T>(array: readonly T[], d: T | null | undefined = undefined) { return array?.length > 0 ? array[0] : d; }
export function both(x?: number | null): number { return x ?? 7; }
export function kind(x?: number | null): number { return x === null ? 1 : x === undefined ? 2 : 3; }
export function loose(x?: number | null): boolean { return x == null; }
export function dflt(x: number | null | undefined = undefined): number { return x === undefined ? 1 : x === null ? 2 : x; }
export function nul(x: number | null = null): number { return x === null ? 1 : x === undefined ? 2 : x; }
export function five(x: number | null = 5): number { return x === null ? 1 : x; }
export function pick(xs: (number | null)[], i: number): number { const v = xs[i]; return v === undefined ? 1 : v === null ? 2 : v; }
function sq(x: number): number { let r = 0; for (let i = 0; i < 2; i++) r += x; return r; }
export function dup(x: number | null | undefined, y: number): number { return x ?? sq(y); }
export function dup2(xs: (number | null)[], i: number, y: number): number { return xs[i] ?? sq(y); }
export function firstOf(xs: number[], d?: number | null) { return first(xs, d); }
export function ty(x?: number | null): "number" | "object" | "undefined" { const t = typeof x; return t === "number" ? "number" : t === "object" ? "object" : "undefined"; }
export function eq(a?: number | null, b?: number | null): boolean { return a === b; }
export function eqq(a?: number | null, b?: number | null): boolean { return a == b; }
export function chain(o?: { a?: number | null } | null): number { const v = o?.a; return v === undefined ? 1 : v === null ? 2 : 3; }
export function guard(x?: number | null): number { if (x == null) return 0; return x + 1; }
export function guard2(x?: number | null): number { if (x !== null) return x === undefined ? -1 : x; return -2; }
export function truthy(x?: number | null): boolean { return x ? true : false; }
