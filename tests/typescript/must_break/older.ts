export function last(n: number): number {
  var sum = 0;
  for (var i = 0; i < n; i++) sum += i;
  return sum;
}
export function binary(n: number): string {
  const out: string[] = [];
  for (let k = n; k > 0; k = Math.floor(k / 2)) out.push(String(k % 2));
  return out.reverse().join("");
}
export function classes(on: boolean, name: "" | "b"): string {
  return ["a", on && name].filter(Boolean).join(" ");
}
export function swapped(r: Record<"x" | "y", number>): number {
  return r.x - r.y;
}
