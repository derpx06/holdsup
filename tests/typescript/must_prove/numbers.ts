export const MAX = 1_000;
const HALF = MAX / 2;

export function clamp(x: number, lo: number, hi: number): number {
  return Math.min(Math.max(x, lo), hi);
}
export function isNaNTest(x: number): boolean {
  return x !== x;
}
export function minusZero(x: number): boolean {
  return x === 0 && 1 / x < 0;
}
export function add(a: number, b: number): number {
  return a + b;
}
export function percentOff(price: number, off: number): number {
  return price - (price * off) / 100;
}
export function cap(x: number): number {
  return x > MAX ? HALF : x;
}
export function toInt(x: number): number {
  return x | 0;
}
export function flags(x: number): number {
  return (x & 0x0f) | 0x10;
}
export function divide(a: number, b: number): number {
  if (b === 0) return 0;
  return Math.floor(a / b);
}
export function wrap(i: number, n: number): number {
  return ((i % n) + n) % n;
}
export function abs(x: bigint): bigint {
  return x < 0n ? -x : x;
}
export function gcd(a: bigint, b: bigint): bigint {
  while (b !== 0n) {
    const t = a % b;
    a = b;
    b = t;
  }
  return a;
}
export function sign(x: number): -1 | 0 | 1 {
  if (x > 0) return 1;
  if (x < 0) return -1;
  return 0;
}
export function compound(x: number): number {
  let y = x;
  y += 3;
  y *= 2;
  y -= 6;
  y /= 2;
  return y;
}
export function round(x: number): number {
  return Math.round(x);
}
export function average(a: number, b: number): number {
  return a / 2 + b / 2;
}
export function notNumber(undefined: number, NaN: number): number {
  // These names are ordinary parameters here.
  return undefined - NaN;
}
