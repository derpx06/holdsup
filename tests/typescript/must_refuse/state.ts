let calls = 0;
export function secondCallDiffers(x: number): number {
  calls++;
  return calls > 1000 ? -1 : x;
}
let limit = 5;
export function setLimit(n: number): void {
  limit = n;
}
export function readsLet(x: number): number {
  return x + limit;
}
export const config = { rate: 1 };
export function readsSharedObject(x: number): number {
  return x * config.rate;
}
const seen: number[] = [];
export function remembers(x: number): number {
  seen.push(x);
  return seen.length;
}
export function sharedLength(x: number): number {
  return x + seen.length;
}
export function clock(x: number): number {
  return Date.now() - x;
}
export function dice(x: number): number {
  return Math.random() * x;
}
export function sine(x: number): number {
  return Math.sin(x) + 1;
}
export function power(x: number): number {
  return x ** 2;
}
export function mathPow(x: number): number {
  return Math.pow(x, 2);
}
export function hypotenuse(x: number): number {
  return Math.hypot(x, x);
}
export function environment(x: number): number {
  return process.argv.length + x;
}
export function usesMap(x: number): number {
  const m = new Map<number, number>();
  m.set(x, 1);
  return m.size;
}
export function throughGlobal(x: number): number {
  return globalThis.Math.abs(x);
}
const math = Math;
export function throughAlias(x: number): number {
  return math.abs(x);
}
export function logs(x: number): number {
  console.log(x);
  return x;
}
