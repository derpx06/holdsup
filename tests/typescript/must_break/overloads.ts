// The overloads promise more than the function keeps.
export function lies(x: number): number;
export function lies(x: number): number | undefined {
  return x === 12345 ? undefined : 1;
}
function kind(x: number): "a";
function kind(x: number): "a" | "b" {
  return x === 12345 ? "b" : "a";
}
export function believesOverload(x: number): number {
  const k = kind(x);
  if (k === "a") return 1;
  return 2;
}
export function believesAbsence(x: number): boolean {
  return maybe(x) === undefined;
}
function maybe(x: number): number;
function maybe(x: number): number | undefined {
  return x === 12345 ? undefined : x;
}
