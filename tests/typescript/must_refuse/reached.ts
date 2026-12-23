// Variables that a callback assigns, and functions that call themselves with new ones.
export function fib(f: number): number { const go = (g: () => number, n: number): number => n < 2 ? g() : go(() => g() + 1, n - 1) + go(() => g() + 2, n - 2); return go(() => f, 3); }
function wrap(x: any, n: number): number { return n <= 0 ? 0 : wrap([x], n - 1) + wrap({ x }, n - 1); }
export function grows(x: number): number { return wrap(x, 3); }
function ping(f: () => number, n: number): number { return n <= 0 ? f() : pong(() => f(), n - 1) + pong(() => f() + 1, n - 1); }
function pong(f: () => number, n: number): number { return n <= 0 ? f() : ping(() => f(), n - 1) + ping(() => f() + 1, n - 1); }
export function table(x: number): number { return ping(() => x, 2); }
export function narrowLie(xs: number[]): number { let y: number | undefined = 1; xs.forEach((x) => { if (x === 7) y = undefined; }); return y; }
export function nullIndex(x: number | null): number { let y: number | null = 1; [1].forEach(() => { y = x; }); return [7, 8][y] ?? 5; }
