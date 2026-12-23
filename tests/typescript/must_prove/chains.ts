// `?.` leaves out all of the rest, and a missing value without it throws.
type O = { a: { b: number }; xs: number[]; g: { c?: { d: number } } };
export function chain(o: O | undefined): number { return o?.a.b ?? 5; }
export function chainLength(o: O | undefined): number { return o?.xs.length ?? 5; }
export function chainIndex(o: O | undefined): number { return o?.xs[0] ?? 5; }
export function chainCall(o: O | undefined): number { return o?.xs.map((x) => x).length ?? 5; }
export function chainDeep(o: O | undefined): number { return o?.g.c?.d ?? 5; }
export function chainParen(o: O | undefined): number { return (o?.a)!.b; }
export function maybeFn(x: number, b: boolean): number { const go = (f?: (x: number) => number): number => f ? f(x) : -1; return go(b ? (y) => y + 1 : undefined); }
export function first(xs: number[]): number { const y = xs[0]; if (y === undefined) return -1; return y; }
export function isConst(x: number): number { if (x === undefined) return 7; return 1; }
export function two(o: { p?: { q?: { r: number } } | null } | undefined): number { return o?.p?.q?.r ?? 5; }
export function twoGap(o: { p?: { q: { r: number } } | null } | undefined): number { return o?.p?.q.r ?? 5; }
export function index(xs: number[] | null, i: number): number { return xs?.[i] ?? 5; }
export function callIt(x: number, b: boolean): number { const go = (f?: (x: number) => number): number => f?.(x) ?? -1; return go(b ? (y) => y + 1 : undefined); }
export function bang(o: O | undefined): number { return o?.a!.b ?? 5; }
export function isNull(o: O | undefined): boolean { return (o?.a.b as number | null | undefined) === undefined; }
export function thrown(o: { p: { q: number } | null } | undefined): number { return o?.p!.q ?? 5; }
