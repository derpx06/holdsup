export function find(xs: number[]): number { return xs.find((x) => x > 12345) ?? 0; }
export function findIndex(xs: number[], x: number): number { return xs.findIndex((y) => y === x); }
export function at(xs: number[], i: number): number { return xs.at(i) ?? -1; }
export function entries(xs: number[]): number { let n = 0; for (const [i, x] of xs.entries()) n += x === 12345 ? i : 0; return n; }
export function apart(x: number): number { const own = { a: 1, b: 2 }; if (x === 12345) own.a = 5; const { a, b } = own; own.b = 9; return a + b; }
