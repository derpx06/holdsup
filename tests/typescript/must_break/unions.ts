// The model has to follow what is in a union, and to say so when TypeScript only believes something about it.
export type State = { s: "idle" } | { s: "busy"; left: number } | { s: "done"; ok: boolean };
export function late(state: State): number {
  switch (state.s) {
    case "idle": return 0;
    case "busy": return state.left;
    case "done": return -1;
  }
}
export function wrongKind(go: boolean): State {
  return go ? { s: "busy", left: 1 } : { s: "done", ok: false };
}
/** The one that is spread last wins. */
export function over(x: { kind: "a"; n: number } | { kind: "b" }): number {
  return { n: 7, ...x }.n;
}
export function under(x: { kind: "a"; n: number } | { kind: "b" }): number {
  return { ...x, n: 7 }.n;
}
export function radius(x: { width: number } | { radius: number }): boolean {
  return "radius" in x;
}
export function missing(x: { kind: "a"; n: number } | { kind: "b" }): boolean {
  const n = "n" in x ? x.n : undefined;
  return n === undefined;
}
export function result(n: number): { ok: true; value: number } | { ok: false; value: number } {
  return n > 3 ? { ok: true, value: n } : { ok: false, value: n };
}
export function flag(x: { on?: true; n: number }): number {
  return x.on ? x.n : -x.n;
}
export function throws(state: State): number {
  if (state.s === "idle") return 0;
  if (state.s === "busy") return 1;
  throw new Error("done");
}
export function listed(xs: ({ t: "add"; by: number } | { t: "sub"; by: number })[]): number {
  let n = 0;
  for (const x of xs) n += x.t === "add" ? x.by : -x.by;
  return n;
}
type Bit = { k: 0; v: number } | { k: 1; v: number };
export function bit(b: boolean, v: number): Bit {
  const k: 0 | 1 = b ? 1 : 0;
  return { k, v };
}
type Flag = { v: true; n: number } | { v: null; n: number };
export function flagged(b: boolean, n: number): Flag {
  const v: true | null = b ? true : null;
  return { v, n };
}
type Way = { to: "up"; by: number } | { to: "down"; by: number } | { to: "still"; by: number };
export function way(name: "up" | "down", by: number): Way {
  return { to: by === 0 ? "still" : name, by };
}
/** Texts that look like a number or a boolean, or like what holdsup calls one. */
type Text = "5" | "true" | "the number 5" | "\"";
type Odd = { is: "5"; n: number } | { is: 5; m: number } | { is: true; k: number };
export function written(x: Text, n: number): { was: Text | "no"; same: boolean } {
  const all: Text[] = ["the number 5", x];
  return { was: n > 5 ? "no" : (all[1] ?? "5"), same: x === "5" || all[0] === x };
}
export function odd(x: Odd): number {
  return "n" in x ? (x.is === "5" ? x.n : 7) : "m" in x ? (x.is === 5 ? x.m + 100 : 7) : x.is ? x.k + 200 : 7;
}
export function made(n: number): Odd {
  return n < 3 ? { is: "5", n } : n < 6 ? { is: 5, m: n } : { is: true, k: n };
}
