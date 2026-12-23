// Variables that a callback assigns, and functions that call themselves with new ones.
export function lastSmall(xs: number[]): number { let y: number | undefined = undefined; xs.forEach((x) => { if (x < 5) y = x; }); if (y === undefined) return -1; return y; }
export function smallest(xs: number[]): number { let y: number | null = null; xs.forEach((x) => { if (y === null || x < y) y = x; }); return y ?? -1; }
export function objectLast(xs: { n: number }[]): number { let y: { n: number } | undefined; xs.forEach((x) => { y = x; }); return y === undefined ? -1 : (y as { n: number }).n; }
export function narrowAdd(xs: number[]): number { let y: number | undefined = 1; xs.forEach((x) => { if (x === 7) y = undefined; }); return y + 1; }
export function nullMath(x: number | null): number { let y: number | null = 1; [1].forEach(() => { y = x; }); return -(y + 1) * 100 + (y < 1 ? 1 : 0) + (Math.max(y, -5) === 0 ? 2 : 0) + (isNaN(y) ? 4 : 0); }
