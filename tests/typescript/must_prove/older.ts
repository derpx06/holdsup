// `var` where it does the same as `let`, and other things that ordinary code is full of.
export function usesVar(x: number): number {
  var y = x;
  return y;
}
export function total(x: number): number {
  var y = x + 1;
  var z = y * 2;
  if (z > 10) {
    var big = z - 10;
    return big;
  }
  return y + z;
}
export function squares(n: number): number {
  var sum = 0;
  for (var i = 0; i < n; i++) {
    var square = i * i;
    sum += square;
  }
  return sum;
}
export function later(x: number): number {
  var y;
  if (x > 3) y = 1;
  else y = 2;
  return y;
}
export function read(n: number): number {
  var z = n;
  const plus = (a: number): number => a + z;
  z = z + 1;
  return plus(1);
}
export function weighed(xs: number[]): number {
  let sum = 0;
  for (var [i, x] of xs.entries()) sum += x * i;
  return sum;
}
export function binary(n: number): string {
  const out: string[] = [];
  for (let k = n; k > 0; k = Math.floor(k / 2)) out.push(String(k % 2));
  return out.reverse().join("");
}
export function most(xs: number[]): number {
  const own = [...xs];
  if (own.length > 2) return own.sort((a, b) => b - a)[0]!;
  return own.length;
}
export function classes(on: boolean, off: boolean): string {
  return ["a", on && "b", off && "c", !on && off && "d", false].filter(Boolean).join(" ");
}
export function button(on: boolean, n: number): string {
  const size = n > 5 ? String(n) : "";
  const all = ["btn", size, on ? "on" : null, on && size].filter(Boolean);
  return all.join(" ");
}
export function count(x: number): number {
  return [x > 3 && x, x, 0, x > 5 && 1].filter(Boolean).length;
}
export function objects(on: boolean, k: number): number {
  return [on && { a: k }, k > 2 ? { a: 1 } : undefined].filter(Boolean).length;
}
/** `false` and `undefined` are not the same here. */
export function told(on: boolean, b?: boolean): number {
  const x = on && b;
  return x === undefined ? 1 : x ? 2 : 3;
}
type Side = "x" | "y";
const LABEL: Record<Side, string> = { x: "left", y: "right" };
export function label(s: Side): string {
  return LABEL[s];
}
export function short(on: boolean): string {
  const names: Record<"x" | "y", string> = { x: "l", y: "r" };
  return names[on ? "x" : "y"];
}
export function mirrored(r: Record<Side, number>): Record<Side, number> {
  return { x: -r.x, y: r.y };
}
export function some(r: Partial<Record<Side, number>>): number {
  return (r.x ?? 1) + (r.y ?? 2);
}
