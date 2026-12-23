// Loops and callbacks over an array that is chosen where it is used.
export function total(xs: number[], ys: number[], c: boolean): number { let n = 0; (c ? xs : ys).forEach((x) => { n += x; }); return n; }
export function loop(xs: number[], ys: number[], c: boolean): number { let n = 0; for (const x of c ? xs : ys) n += x; return n; }
export function sizes(xs: number[], ys: number[], c: boolean): number { return (c ? xs : ys).map((_x, _i, all) => all.length).filter((n) => n !== (c ? xs : ys).length).length; }
/** It changes an array too, but another one. */
export function counted(xs: number[], ys: number[], c: boolean): number { const seen = [0, 0]; for (const x of c ? xs : ys) { const k = x > 5 ? 1 : 0; seen[k] = seen[k]! + 1; } (c ? xs : ys).forEach(() => { seen[0] = seen[0]! + 1; }); return seen[0]! + seen[1]!; }
/** The change comes after the callback, which kept nothing. */
export function before(x: number, c: boolean): number { const own = [x, x]; const other = [x, x]; const twice = (c ? own : other).map((v) => v * 2); own[0] = 7; return twice[0]!; }
export function made(x: number): number { const own = [0, 0, 0]; for (const i of [0, 1, 2].filter((i) => i > 0)) own[i] = x; return own[1]! + own[2]!; }
