// Functions that could not be read at first.
export function whichFunction(xs: number[]): boolean {
  return xs.every(Number.isInteger);
}
export function forEach(xs: number[]): number {
  let n = 0;
  xs.forEach((x) => (n += x));
  return n;
}
export function takesFunction(x: number): number {
  return apply((y) => y, x);
}
export function called(x: number): number {
  return ((y: number) => y)(x);
}
export function direct<T>(x: T): T {
  return x;
}
export function withOverloads(x: number): number {
  return count([x]);
}
export function namedCallback(xs: number[]): number[] {
  return xs.map(same);
}
export function kindOfFunction(x: number): boolean {
  return typeof named === "function" && x >= 0;
}
export function anyResult(x: number): number;
export function anyResult(x: number): any {
  return x;
}
export function assignsInside(x: number): number {
  let y = 0;
  return (y = x) + y;
}
export function incrementsInside(x: number): number {
  let y = x;
  return y++ + y;
}
export function logicalAssignment(x: number | undefined): number {
  let y = x;
  y ??= 3;
  return y;
}
export function spreadsArray(x: number): number {
  return [...[x], x].length;
}
export function spreadsObject(x: number): number {
  const a = { n: x };
  return { ...a }.n;
}
export function looselyEqual(x: number): boolean {
  return x == 1;
}
export function anything(x: any): number {
  return x;
}
export function unknownValue(x: number): unknown {
  return x;
}
export function twoKindsOfValue(x: number | boolean): number {
  return x === true ? 1 : 0;
}
export function dictionary(o: { [k: string]: number }): number {
  return o.a;
}
export function nullOrUndefined(x: number | null | undefined): number {
  return x ?? 0;
}
export function optionalPair(x: [number, number?]): number {
  return x[1] ?? x[0];
}
export function branded(x: Branded): number {
  return x;
}
export function optionalIndex(xs: number[] | undefined): number {
  return xs?.[0] ?? 0;
}
function apply<T, R>(f: (x: T) => R, x: T): R {
  return f(x);
}
function same<T>(x: T): T {
  return x;
}
function count<T>(xs: T[]): number;
function count<T>(xs: T[], from?: number): number {
  return xs.length - (from ?? 0);
}
function named(x: number): number {
  return x;
}
type Branded = number & { readonly brand: "id" };
