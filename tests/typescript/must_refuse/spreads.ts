type P = { pos: [number, number] };
type N = { n: number };
export function moved(p: P, by: number): P { const q: P = { ...p, pos: [...p.pos] }; q.pos[0] += by; return q; }
export function original(t: [number, number]): number { const u: [number, number] = [...t]; u[0] = 9; return t[0]; }
// The copy has the same objects in it.
export function inside(t: [N, N]): number { const u: [N, N] = [...t]; u[0].n = 9; return t[0].n; }
export function unknownLength(xs: number[]): number { const u = [...xs] as [number, number]; return u[1]; }
export const narrow = (x: number): number => Math.fround(x);
