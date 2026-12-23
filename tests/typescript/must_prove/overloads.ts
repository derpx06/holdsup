/** The names in the overloads are not the ones that the function runs with. */
export function clamp(value: number, maximum: number): number;
export function clamp(value: number, minimum: number, maximum: number): number;
export function clamp(value: number, bound1: number, bound2?: number): number {
  if (bound2 == null) return Math.min(value, bound1);
  return Math.min(Math.max(value, bound1), bound2);
}
function pick(x: number): number;
function pick(x: number, y: number): number;
function pick(x: number, y = 0): number {
  return x + y;
}
export function overloaded(x: number): number {
  return pick(x);
}
/** TypeScript takes the last overload for `contract`, which gives a boolean. */
export default function count(x: number): number;
export default function count(x: number, strict: boolean): boolean;
export default function count(x: number, strict?: boolean): number {
  return strict === undefined ? x : x + 1;
}
