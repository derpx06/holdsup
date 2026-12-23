export function addAll(a: number, b: number, c: number): number {
  return a + b + c;
}
export function addThenSubtract(a: number, b: number): number {
  return a + b - b;
}
export function scale(x: number): number {
  return (x / 10) * 10;
}
export function percent(x: number): number {
  return x * 1.1;
}
export function clampLow(x: number): number {
  return x < 0 ? 0 : x;
}
export function negate(x: number): number {
  return -x;
}
export function roundHalf(x: number): number {
  return Math.round(x);
}
export function cents(x: number): number {
  return Math.round(x * 100) / 100;
}
export function next(x: number): number {
  return x + 1;
}
export function middle(a: number, b: number): number {
  return (a + b) / 2;
}
export function ratio(a: number, b: number): number {
  return a / b;
}
export function square(x: number): number {
  return x * x;
}
export function max(a: number, b: number): number {
  return a > b ? a : b;
}
export function remainder(a: number, b: number): number {
  return a % b;
}
export function root(x: number): number {
  const r = Math.sqrt(x);
  return r * r;
}
export function third(x: number): number {
  return x / 3 + x / 3 + x / 3;
}
export function isEven(x: number): boolean {
  return x % 2 === 0;
}
export function signOf(x: number): number {
  return Math.sign(x);
}
