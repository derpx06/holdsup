// The value of a call doesn't matter here, but the call itself still throws for one rare input.
function count(x: number): number {
  if (x === 12345) throw new Error("rare");
  return 1;
}
function box(x: number): { a: number } {
  if (x === 12345) throw new Error("rare");
  return { a: x };
}
function pair(x: number): [number, number] {
  if (x === 12345) throw new Error("rare");
  return [x, x];
}
function letter(x: number): "a" {
  if (x === 12345) throw new Error("rare");
  return "a";
}
function nothing(x: number): undefined {
  if (x === 12345) throw new Error("rare");
  return undefined;
}
export function comparedWithUndefined(x: number): boolean {
  return count(x) === undefined;
}
export function comparedWithNull(x: number): boolean {
  return count(x) == null;
}
export function objectAsCondition(x: number): number {
  return box(x) ? 1 : 0;
}
export function negatedObject(x: number): boolean {
  return !box(x);
}
export function lengthOfTuple(x: number): number {
  return pair(x).length;
}
export function widenedString(x: number): "a" | "b" {
  return letter(x);
}
export function sameLetter(x: number): boolean {
  return letter(x) === "a";
}
export function absentResult(x: number): number | undefined {
  return nothing(x);
}
export function fallback(x: number): number {
  return nothing(x) ?? 1;
}
export function caseBesideDefault(x: number): number {
  switch (x + 1) {
    case 3:
      return 1;
    case count(x):
    default:
      return 1;
  }
}
export function unusedArgument(x: number): number {
  return second(count(x), 1);
}
function second(_a: number, b: number): number {
  return b;
}
export function statement(x: number): number {
  count(x);
  return 1;
}
/** The type doesn't have this field, but the object does, and it is worked out. */
export function fieldBesideType(x: number): number {
  return ({ a: x, b: count(x) } as { a: number }).a;
}
/** Both sides of a comma happen. */
export function besideComma(x: number): number {
  let a = 0, n = 0;
  for (let i = 0; i < 2; n += count(x), i++) a += 1;
  (a = a + 1), (n = n + 1);
  return a;
}
