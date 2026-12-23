// What can't be said exactly about a union of objects.
export type AB = { kind: "a"; n: number } | { kind: "b"; n?: number };
type Busy = { s: "busy"; left: number };
/** There or not makes a difference to `in`, and the model doesn't know which. */
export function inOptional(x: AB): boolean {
  return "n" in x;
}
export function inInherited(x: { kind: "a"; n: number } | { kind: "b" }): boolean {
  return "toString" in x;
}
/** TypeScript is told what isn't so. */
export function told(x: { s: "idle" } | Busy): number {
  const b = x as Busy;
  return b.left;
}
export function guessed(x: { s: "idle" } | Busy): Busy {
  return x as Busy;
}
function isBusy(x: { s: "idle" } | Busy): x is Busy {
  return x.s === "idle";
}
export function guarded(x: { s: "idle" } | Busy): number {
  return isBusy(x) ? x.left : 0;
}
export function guardedWhole(x: { s: "idle" } | Busy): Busy | null {
  return isBusy(x) ? x : null;
}
/** These can't always be told apart. */
export function alike(go: boolean, n: number): number {
  const x: { n: number } | { n?: number; m?: number } = go ? { n } : { m: n };
  return x.n ?? 0;
}
export function mixed(go: boolean, n: number): number {
  const x: number | { n: number } = go ? n : { n };
  return typeof x === "number" ? x : x.n;
}
/** Which object it is. */
export function same(x: { s: "idle" } | Busy, y: { s: "idle" } | Busy): boolean {
  return x === y;
}
export function sameNarrow(x: { s: "idle" } | Busy): boolean {
  return x.s === "busy" && x === (x as { s: "idle" } | Busy);
}
/** Another name for something that changes. */
export function changed(go: boolean): number {
  const own = { s: "busy" as const, left: 1 };
  const other: { s: "idle" } | Busy = go ? own : { s: "idle" };
  own.left = 5;
  return other.s === "busy" ? other.left : 0;
}
export function written(n: number): number {
  const x: { s: "idle" } | Busy = { s: "busy", left: n };
  x.left = 3;
  return x.left;
}
/** Spreading what may be missing. */
export function spreads(x: AB): number {
  return { n: 7, ...x }.n;
}
/** More than the type says. */
export function extra(n: number): { s: "idle" } | Busy {
  const more = { s: "busy" as const, left: n, why: 1 };
  return more;
}
export function explicit(n: number): { s: "idle" } | Busy {
  const more: { s: "idle"; left: undefined } = { s: "idle", left: undefined };
  return n > 3 ? { s: "busy", left: n } : more;
}
export function never(x: "a" | "b"): number {
  if (x === "a") return 1;
  const y: never = x as never;
  return y;
}
export function untrue(x: boolean): { ok: true } {
  return { ok: x as true };
}
export function minus(): { n: 0 } {
  return { n: -0 };
}
