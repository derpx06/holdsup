export function third(t: [number, number]): [number, number, number] { return [t[0], ...t]; }
export const product = (x: number): number => Math.imul(x, 65537);
export const leading = (x: number): number => Math.clz32(x);
export function sorted(s: string): string { return [...s].sort((a, b) => (a < b ? -1 : a > b ? 1 : 0)).join(""); }
export function second(s: string): number { const u = [...s] as [string, string]; return u[1].length; }
