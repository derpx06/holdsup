export function gathers(x: number): number;
export function gathers(...xs: number[]): number {
  return xs.length;
}
function maybe(x: number): number;
function maybe(x: number): number | undefined {
  return x === 12345 ? undefined : x;
}
/** The overload hides that there may be no number. */
export function believes(x: number): number {
  return maybe(x);
}
/** The function also has a field, so its name means two things. */
export function merged(x: number): number {
  return x + merged.extra;
}
export namespace merged {
  export const extra = 1;
}
