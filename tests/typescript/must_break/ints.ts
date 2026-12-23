export function middle(a: number, b: number): number {
  return (a + b) >> 1;
}
export function hash(a: number, b: number): number {
  return ((a << 5) - a + b) | 0;
}
export function absInt(x: number): number {
  return (x < 0 ? -x : x) | 0;
}
export function bit(n: number): number {
  return 1 << n;
}
export function low(x: number): number {
  return x & 0xff;
}
export function truncate(x: number): number {
  return x | 0;
}
export function twice(x: number): number {
  return ~~x;
}
export function unsigned(x: number): number {
  return x >>> 0;
}
export function halve(x: number): number {
  return x >> 1;
}
export function swap(a: number, b: number): number {
  a ^= b;
  b ^= a;
  a ^= b;
  return a;
}
export function divide(a: bigint, b: bigint): bigint {
  return a / b;
}
export function wrap(i: number, n: number): number {
  return (i + 1) % n;
}
export function isPowerOfTwo(x: number): boolean {
  return (x & (x - 1)) === 0;
}
