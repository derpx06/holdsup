type P = { name: string; pos: [number, number] };
export const copy = (p: P): P => ({ ...p, pos: [...p.pos] });
export function third(t: [number, number]): [number, number, number] { return [...t, 1]; }
export function around(t: [number, number], s: string): [string, number, number, string] { return [s, ...t, s]; }
export function both(t: [number, number], u: [number]): [number, number, number] { return [...u, ...t]; }
export function taken(t: [number, number]): number { const [a, b] = [...t]; return a * 10 + b; }
export function takenMore(t: [number, number]): number { const [, b, c] = [...t, 7] as const; return b * 10 + c; }
export function listed(t: [number, number]): number[] { return [...t]; }
export function given(t: [number, number]): number { const last = (u: [number, number, number]): number => u[2]; return last([3, ...t]); }
export const leading = (x: number): number => Math.clz32(x);
export function hash(x: number): number { let h = 7; h = Math.imul(h, 31) + x; return Math.imul(h, 31) | 0; }
export function sorted(s: string): string { return [...s].sort((a, b) => (a < b ? -1 : a > b ? 1 : 0)).join(""); }
// Too many pairs to look at each one.
export const doubledIsBehind = (s: "Ab" | "12" | "-7" | " 3" | "1.5" | "x"): boolean => s <= s + s;
