// Values that can be missing in two ways.
export function both(x?: number | null): number { return x ?? 12345; }
export function kind(x?: number | null): number { return x === null ? 1 : x === undefined ? 2 : 3; }
export function loose(x?: number | null): boolean { return x == null; }
export function strict(x?: number | null): boolean { return x !== undefined; }
export function pick(xs: (number | null)[], i: number): number { const v = xs[i]; return v === undefined ? 1 : v === null ? 2 : 3; }
export function byDefault(x: number | null = 12345): number { return x === null ? 0 : x; }
export function noDefault(x: number | null | undefined = undefined): boolean { return x === undefined; }
export function text(x?: number | null): "number" | "object" | "undefined" { const t = typeof x; return t === "number" ? "number" : t === "object" ? "object" : "undefined"; }
export function same(a?: number | null, b?: number | null): boolean { return a === b; }
