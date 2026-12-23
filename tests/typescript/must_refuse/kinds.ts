// JavaScript leaves the last digits of these to the machine.
export function square(x: number): number {
  return x ** 2;
}
export function scale(digits: number): number {
  return Math.pow(10, digits);
}
export function toTheFirst(x: number): number {
  return x ** 1;
}
export function root(x: number): number {
  let y = x;
  y **= 0.5;
  return y;
}
export function bigPower(x: bigint, n: bigint): bigint {
  return x ** n;
}
function named(x: number): number {
  return x;
}
