export function entriesChanged(x: number): number { const own = [x, 1]; let n = 0; for (const [i, y] of own.entries()) { n += y; if (i === 0) own[1] = 5; } return n; }
export function entriesWhole(xs: number[]): number { let n = 0; for (const e of xs.entries()) n += e[1]; return n; }
export function entriesDefault(xs: (number | undefined)[]): number { let n = 0; for (const [i, y = 3] of xs.entries()) n += i * y; return n; }
export function findKeeps(x: number): number { const own = [x, 1]; const kept: number[][] = []; own.find((_y, _i, all) => { kept.push(all as number[]); return false; }); own.push(2); return kept[0]!.length; }
export function findItem(x: number): number { const own = [{ n: x }]; const o = own.find((y) => y.n >= 0)!; own[0]!.n = 5; return o.n; }
export function atItem(x: number): number { const own = [{ n: x }]; const o = own.at(-1)!; own[0]!.n = 5; return o.n; }
export function apartInside(x: number): number { const own = { n: x }; const { a } = { a: own }; own.n = 5; return a.n; }
export function square(x: number): number { return x ** 2; }
