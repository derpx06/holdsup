// `typeof`, and the powers that JavaScript defines exactly.
export function kindOf(x: number): boolean {
  return typeof x === "number";
}
export function kinds(b: boolean, i: bigint, s: "a" | "b", n: number | null, xs: number[], o: { a: number }): boolean {
  return typeof b === "boolean" && typeof i === "bigint" && typeof s === "string" && (typeof n === "object") === (n === null) && typeof xs === "object" && typeof o === "object" && typeof null === "object";
}
export function inRange(number: number, start: number, end?: number): boolean {
  const isTypeSafe = typeof number === "number" && typeof start === "number" && (typeof end === "undefined" || typeof end === "number");
  if (!isTypeSafe) return false;
  if (typeof end === "undefined") {
    end = start;
    start = 0;
  }
  return number >= Math.min(start, end) && number < Math.max(start, end);
}
export function byKind(x: number | undefined): number {
  switch (typeof x) {
    case "number":
      return 1;
    case "undefined":
      return 2;
    default:
      return 3;
  }
}
/** TypeScript takes the item to be a number, whatever the index. */
export function hasFirst(xs: number[]): boolean {
  return typeof xs[0] === "number";
}
export function power(x: number, y: number): number {
  return x ** y;
}
export function cube(x: bigint): bigint {
  return x ** 3n + 10n ** 18n;
}
