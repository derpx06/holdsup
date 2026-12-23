// A table that something else in the file could change. Each time, the change is made in another way.
const BASE = { n: 1 };
const DEEP = { c: { n: 1 } };
const T_byName = { a: 1, b: 2 };
T_byName.a = 5;
export function byName(k: "a" | "b"): number {
  return T_byName[k] ?? 0;
}
const T_byKey = { a: 1, b: 2 };
for (const k of ["a", "b"] as const) T_byKey[k] = 5;
export function byKey(k: "a" | "b"): number {
  return T_byKey[k] ?? 0;
}
const T_counted = { a: 1, b: 2 };
export const bump = () => T_counted.a++;
export function counted(k: "a" | "b"): number {
  return T_counted[k] ?? 0;
}
const T_deleted = { a: 1, b: 2 } as { a?: number; b: number };
export const drop = () => delete T_deleted.a;
export function deleted(k: "a" | "b"): number {
  return T_deleted[k] ?? 0;
}
const T_assigned = { a: 1, b: 2 };
Object.assign(T_assigned, { a: 5 });
export function assigned(k: "a" | "b"): number {
  return T_assigned[k] ?? 0;
}
const T_defined = { a: 1, b: 2 };
Object.defineProperty(T_defined, "a", { value: 5 });
export function defined(k: "a" | "b"): number {
  return T_defined[k] ?? 0;
}
const T_aliased = { a: 1, b: 2 };
const other = T_aliased;
other.a = 5;
export function aliased(k: "a" | "b"): number {
  return T_aliased[k] ?? 0;
}
const T_given = { a: 1, b: 2 };
const set = (t: { a: number }) => { t.a = 5; };
set(T_given);
export function given(k: "a" | "b"): number {
  return T_given[k] ?? 0;
}
const T_inside = { a: 1, b: 2 };
export const all = { T_inside };
export function inside(k: "a" | "b"): number {
  return T_inside[k] ?? 0;
}
const T_listed = { a: 1, b: 2 };
export const both = [T_listed];
export function listed(k: "a" | "b"): number {
  return T_listed[k] ?? 0;
}
const T_returned = { a: 1, b: 2 };
export const get = () => T_returned;
export function returned(k: "a" | "b"): number {
  return T_returned[k] ?? 0;
}
const T_chosen = { a: 1, b: 2 };
(T_chosen ?? {}).a = 5;
export function chosen(k: "a" | "b"): number {
  return T_chosen[k] ?? 0;
}
const T_cast = { a: 1, b: 2 };
(T_cast as any).a = 5;
export function cast(k: "a" | "b"): number {
  return T_cast[k] ?? 0;
}
const T_bang = { a: 1, b: 2 };
T_bang!.a = 5;
export function bang(k: "a" | "b"): number {
  return T_bang[k] ?? 0;
}
const T_pattern = { a: 1, b: 2 };
[T_pattern.a] = [5];
export function pattern(k: "a" | "b"): number {
  return T_pattern[k] ?? 0;
}
const T_looped = { a: 1, b: 2 };
for (T_looped.a of [5]);
export function looped(k: "a" | "b"): number {
  return T_looped[k] ?? 0;
}
const T_spreadDeep = { a: 1, b: 2, c: { n: 1 } };
const copy = { ...T_spreadDeep };
copy.c.n = 5;
export function spreadDeep(k: "a" | "b"): number {
  return k === "a" ? T_spreadDeep.a : T_spreadDeep.b;
}
const T_part = { a: 1, b: 2, c: { n: 1 } };
const c = T_part.c;
c.n = 5;
export function part(k: "a" | "b"): number {
  return k === "a" ? T_part.a : T_part.b;
}
const T_partWritten = { a: 1, b: 2, c: { n: 1 } };
T_partWritten.c.n = 5;
export function partWritten(k: "a" | "b"): number {
  return k === "a" ? T_partWritten.a : T_partWritten.b;
}
const T_items = { a: 1, b: 2, c: [{ n: 1 }] };
for (const x of T_items.c) x.n = 5;
export function items(k: "a" | "b"): number {
  return k === "a" ? T_items.a : T_items.b;
}
const T_found = { a: 1, b: 2, c: [{ n: 1 }] };
T_found.c.map((x) => (x.n = 5));
export function found(k: "a" | "b"): number {
  return k === "a" ? T_found.a : T_found.b;
}
const T_pushed = { a: 1, b: 2, c: [1] };
T_pushed.c.push(5);
export function pushed(k: "a" | "b"): number {
  return k === "a" ? T_pushed.a : T_pushed.b;
}
const T_sorted = { a: 1, b: 2, c: [3, 1] };
T_sorted.c.sort();
export function sorted(k: "a" | "b"): number {
  return k === "a" ? T_sorted.a : T_sorted.b;
}
const T_third = { a: 1, b: 2, c: [3, 1] };
T_third.c.map((x, i, all) => (all[0] = 5));
export function third(k: "a" | "b"): number {
  return k === "a" ? T_third.a : T_third.b;
}
const T_later = { a: 1, b: 2, c: [3, 1] };
const f = (x: number, i: number, all: number[]) => (all[0] = 5);
T_later.c.map(f);
export function later(k: "a" | "b"): number {
  return k === "a" ? T_later.a : T_later.b;
}
const T_entries = { a: 1, b: 2, c: { n: 1 } };
Object.values(T_entries).forEach((x) => { if (typeof x === "object") x.n = 5; });
export function entries(k: "a" | "b"): number {
  return k === "a" ? T_entries.a : T_entries.b;
}
const T_holding = { a: 1, b: 2, c: BASE };
BASE.n = 5;
export function holding(k: "a" | "b"): number {
  return k === "a" ? T_holding.a : T_holding.b;
}
const QUIET = { n: 1 };
const T_holdingQuiet = { a: 1, b: 2, c: QUIET };
export function holdingQuiet(k: "a" | "b"): number {
  return k === "a" ? T_holdingQuiet.a : T_holdingQuiet.b;
}
const T_shared = { a: 1, b: 2, ...DEEP };
DEEP.c.n = 5;
export function shared(k: "a" | "b"): number {
  return k === "a" ? T_shared.a : T_shared.b;
}
const T_reads = { a: 1, b: 2, get c() { return 1; } };
export function reads(k: "a" | "b"): number {
  return k === "a" ? T_reads.a : T_reads.b;
}
const T_moved = { a: 1, b: 2 };
const { ...rest } = { T_moved };
rest.T_moved.a = 5;
export function moved(k: "a" | "b"): number {
  return T_moved[k] ?? 0;
}
const T_pushByText = [1, 2];
T_pushByText["push"](5);
T_pushByText["reverse"]();
export function pushByText(k: "a" | "b"): number {
  return T_pushByText[k === "a" ? 0 : 1] ?? 0;
}
const T_pushByName = [1, 2];
const how_pushByName: "push" = "push";
T_pushByName[how_pushByName](5);
export function pushByName(k: "a" | "b"): number {
  return T_pushByName[k === "a" ? 0 : 1] ?? 0;
}
const T_pushTemplate = [1, 2];
(T_pushTemplate["reverse"] as any)``;
export function pushTemplate(k: "a" | "b"): number {
  return T_pushTemplate[k === "a" ? 0 : 1] ?? 0;
}
const T_innerByText = { c: [1, 2] };
T_innerByText["c"]["reverse"]();
export function innerByText(k: "a" | "b"): number {
  return T_innerByText.c[k === "a" ? 0 : 1] ?? 0;
}
const T_itself = { a: 1, b: 2 };
((T_itself as any)["valueOf"]() as any).a = 5;
export function itself(k: "a" | "b"): number {
  return T_itself[k];
}
const T_restInto = { c: [1, 2] };
[...T_restInto.c] = [5, 6];
export function restInto(k: "a" | "b"): number {
  return T_restInto.c[k === "a" ? 0 : 1] ?? 0;
}
const T_objectInto = { a: 1, b: 2 };
({ x: T_objectInto.a } = { x: 5 });
export function objectInto(k: "a" | "b"): number {
  return T_objectInto[k];
}
const T_maybeItems: { c?: { n: number }[] } = { c: [{ n: 1 }] };
for (const x of T_maybeItems.c!) x.n = 5;
export function maybeItems(k: "a" | "b"): number {
  return (T_maybeItems.c?.[0]?.n ?? 0) + (k === "a" ? 0 : 1);
}
const T_maybeSpread: { c?: { n: number }[] } = { c: [{ n: 1 }] };
for (const x of [...T_maybeSpread.c!]) x.n = 5;
export function maybeSpread(k: "a" | "b"): number {
  return (T_maybeSpread.c?.[0]?.n ?? 0) + (k === "a" ? 0 : 1);
}
const T_eitherItems: { c: { k: "x"; n: number } | { k: "y"; m: number } } = { c: { k: "x", n: 1 } };
for (const x of Object.values({ y: T_eitherItems.c })) x.n = 5;
export function eitherItems(k: "a" | "b"): number {
  return (T_eitherItems.c.k === "x" ? T_eitherItems.c.n : 0) + (k === "a" ? 0 : 1);
}
const T_restArguments = { a: 1, b: 2, c: [3, 1] };
export const change = () => T_restArguments.c.map((...all) => (all[2][0] = 5));
export function restArguments(k: "a" | "b"): number {
  return k === "a" ? T_restArguments.a : T_restArguments.b;
}
