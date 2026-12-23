// Variables that a callback assigns, which TypeScript doesn't notice.
export function lastSmall(xs: number[]): number { let y: number | undefined = undefined; xs.forEach((x) => { if (x === 12345) y = x; }); if (y === undefined) return -1; return y; }
export function sum(xs: number[]): number { let y: number | undefined = 1; xs.forEach((x) => { if (x === 12345) y = undefined; }); return y + 1; }
