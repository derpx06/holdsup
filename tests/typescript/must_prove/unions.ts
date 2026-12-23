// Unions of object types, as reducers, state machines and results have them.
export type State = { s: "idle" } | { s: "busy"; left: number } | { s: "done"; ok: boolean };
export type Event = { type: "start"; work: number } | { type: "tick" } | { type: "stop"; force: boolean };
export function step(state: State, event: Event): State {
  switch (event.type) {
    case "start":
      return state.s === "busy" ? state : { s: "busy", left: event.work };
    case "tick":
      if (state.s !== "busy") return state;
      return state.left > 1 ? { ...state, left: state.left - 1 } : { s: "done", ok: true };
    case "stop":
      return event.force ? { s: "idle" } : state.s === "busy" ? { s: "done", ok: false } : state;
  }
}
/** The last case is there to tell when one is missing. */
export function left(state: State): number {
  switch (state.s) {
    case "idle": return 0;
    case "busy": return state.left;
    case "done": return state.ok ? 1 : 2;
    default: {
      const never: never = state;
      return never;
    }
  }
}
function unexpected(x: never): never {
  throw new Error(`unexpected ${String(x)}`);
}
export function leftToo(state: State): number {
  if (state.s === "idle") return 0;
  if (state.s === "busy") return state.left;
  if (state.s === "done") return state.ok ? 1 : 2;
  return unexpected(state);
}
export type Result = { ok: true; value: number } | { ok: false; error: "zero" | "low" };
export function divide(a: number, b: number): Result {
  if (b === 0) return { ok: false, error: "zero" };
  return a < b ? { ok: false, error: "low" } : { ok: true, value: a / b };
}
export function orZero(r: Result): number {
  return r.ok ? r.value : 0;
}
/** No type is written down. The objects differ in what they have. */
export function untyped(go: boolean, n: number) {
  return go ? { s: "busy" as const, n } : { s: "idle" as const, why: true };
}
export function shape(x: { width: number } | { radius: number }): number {
  return "radius" in x ? x.radius * 2 : x.width;
}
export function total(events: Event[]): number {
  return events.reduce((sum, e) => sum + (e.type === "start" ? e.work : e.type === "stop" && e.force ? 100 : 0), 0);
}
export function run(events: Event[]): State {
  let state: State = { s: "idle" };
  for (const e of events) state = step(state, e);
  return state;
}
/** A part that only some have, and that can be absent there too. */
export type Note = { kind: "a"; size?: number } | { kind: "b"; size: number | null } | { kind: "c" };
export function sizeOf(n: Note): number {
  if (n.kind === "c") return -1;
  return n.size ?? 0;
}
export function taken(e: Event): number {
  const { type } = e;
  return type === "start" ? 2 : type === "tick" ? 1 : 0;
}
/** Only some of the kinds that the type allows are in the range, so only those matter. */
export function mixed(x: number | { n: number }): number {
  return typeof x === "number" ? x : x.n;
}
export function shut(x: State): number {
  return x.s === "idle" ? 0 : x.s === "busy" ? x.left : 1;
}
/** The tag is a number, or a boolean, or there are two. */
export type Level = { level: 1; a: number } | { level: 2; b: number } | { level: 3; flag: true; c: number } | { level: 3; flag: false };
export function level(x: Level): number {
  if (x.level === 1) return x.a;
  if (x.level === 2) return x.b;
  return x.flag ? x.c : 0;
}
/** One object is spread over another. A field that is missing keeps what was there. */
export function over(x: { kind: "a"; n: number } | { kind: "b" }): number {
  return { n: 7, ...x }.n;
}
export function nested(x: { at: { x: number } | { y: number } | null; n: number }): number {
  if (x.at === null) return x.n;
  return "x" in x.at ? x.at.x : x.at.y;
}
/** Two objects, one with more in it than the other. */
export function across(a: { x: number }, b: { x: number; y: number }): number {
  return a.x + b.y;
}
type Bit = { k: 0; v: number } | { k: 1; v: number };
export function bit(b: boolean, v: number): Bit {
  const k: 0 | 1 = b ? 1 : 0;
  return { k, v };
}
type Flag = { v: true; n: number } | { v: null; n: number };
export function flag(b: boolean, n: number): Flag {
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
