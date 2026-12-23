export type Line = { qty: number; price: number };

export function allBelow(xs: number[], limit: number): boolean {
  return xs.every((x) => x <= limit);
}
export function anyAbove(xs: number[], limit: number): boolean {
  return xs.some((x) => {
    if (x <= limit) return false;
    return true;
  });
}
export function above(xs: number[], limit: number): number[] {
  return xs.filter((x) => x > limit);
}
export function places(xs: number[]): number[] {
  return xs.map((x, i, all) => x * all.length + i);
}
export function largest(xs: number[]): number {
  return xs.reduce((a, b) => Math.max(a, b));
}
export function total(lines: readonly Line[]): number {
  return lines.map(({ qty, price }) => qty * price).reduce((sum, x) => sum + x, 0);
}
export function finds(xs: number[], x: number): [boolean, number] {
  return [xs.includes(x), xs.indexOf(x)];
}
export function part(xs: number[], from: number, to?: number): number[] {
  return xs.slice(from, to);
}
/** The second parameter gets the position, not its default. */
export function byName(xs: number[]): number[] {
  return xs.map(more);
}
function more(x: number, by = 5): number {
  return x + by;
}
export function missing(xs: (number | undefined)[]): number {
  return xs.filter((x) => x === undefined).length;
}
export function isVowel(k: "a" | "b" | "e"): boolean {
  return ["a", "e"].includes(k);
}
export function innerFunction(x: number): number {
  return twice(x);
  function twice(y: number): number {
    return y * 2;
  }
}
/** A function reads what is around it when it is called, not when it is made. */
export function readsLate(x: number): number {
  let n = 1;
  const add = (y: number, by = n): number => y + by;
  n = x;
  return add(1);
}
/** A slice is a new array, so changing it leaves the other alone. */
export function ownCopy(xs: number[]): number {
  const mine = xs.slice();
  mine.push(1);
  return mine.length - xs.length;
}
export function maps(xs: number[]): number {
  return xs.map((x) => x + 1).length;
}
