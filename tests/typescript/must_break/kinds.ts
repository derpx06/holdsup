export function always(xs: number[]): boolean {
  return typeof xs[1] === "number";
}
export function nullIsAnObject(x: number | null): boolean {
  return typeof x !== "object";
}
function fail(x: number): number {
  if (x === 12345) throw new Error("no");
  return x;
}
export function stillRuns(x: number): boolean {
  return typeof fail(x) === "number";
}
export function powerStillRuns(x: number): number {
  return fail(x) ** 0;
}
export function oneToInfinity(x: number): number {
  return x ** Infinity;
}
export function negativeZero(x: number): number {
  return Math.pow(-0, x);
}
