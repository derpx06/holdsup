// `?.` leaves out all of the rest, and a missing value without it throws.
type O = { a: { b: number }; xs: number[] };
export function chain(o: O | undefined): number { return o?.a.b ?? 12345; }
export function chainLength(o: O | undefined): number { return o?.xs.length ?? 5; }
export function noChain(o: O | undefined): number { return (o?.a)!.b; }
export function index(xs: number[] | null, i: number): number { return xs?.[i] ?? 12345; }
export function callIt(x: number): number { const go = (f?: (x: number) => number): number => f?.(x) ?? -1; return go(x === 12345 ? undefined : (y) => y); }
