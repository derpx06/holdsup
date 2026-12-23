// Built-in functions under names of their own.
import { floor as down, most } from "./taken-names";

const { max, min: least, PI } = Math;
const { isInteger } = Number;
const size = Math.abs;

export function above(x: number): number {
  return max(0, x);
}
export function below(x: number): number {
  return least(0, x);
}
export function round(x: number): number {
  return x * PI;
}
export function isWhole(x: number): boolean {
  return isInteger(x);
}
export function inside(xs: number[]): number {
  const { max: top } = Math;
  const low = Math.min;
  return top(...xs, 0) + low(0, 1) + xs.map(size).length;
}
export function fromAnother(x: number): number {
  return most(down(x), 0);
}
export function count(xs: number[] | null): number {
  return Array.isArray(xs) ? xs.length : -1;
}
export function kinds(pair: [number, number], one: { a: number }, x?: number): boolean {
  return Array.isArray(pair) && !Array.isArray(one) && !Array.isArray(x);
}
