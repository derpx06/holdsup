// Tables and lists that are written out in the file, and that nothing in the project changes or gives away.
export type Kind = "small" | "large" | "huge";
const PRICE: Record<Kind, number> = { small: 5, large: 9, huge: 20 };
export const LIMITS = { small: { max: 3, bulky: false }, large: { max: 2, bulky: true }, huge: { max: 1, bulky: true } } as const;
const STEPS = Object.freeze([1, 5, 10]);
const NEXT: { [K in Kind]?: Kind } = { small: "large", large: "huge" };
export function price(kind: Kind, n: number): number {
  return PRICE[kind] * n;
}
export function fits(kind: Kind, n: number): boolean {
  const { max } = LIMITS[kind];
  return n <= max || !LIMITS[kind].bulky;
}
export function small(): number {
  return PRICE.small + PRICE["large"] + LIMITS.huge.max;
}
export function step(i: number): number {
  return STEPS[i] ?? 0;
}
export function known(n: number): boolean {
  return STEPS.includes(n);
}
export function total(): number {
  let sum = 0;
  for (const s of STEPS) sum += s;
  return sum + STEPS.map((x) => x * 2).length + [...STEPS, 4].length;
}
export function upgrade(kind: Kind): Kind {
  return NEXT[kind] ?? kind;
}
export function isKind(): boolean {
  return "small" in PRICE;
}
const RULES = { small: { by: 2, more: [1, 7] }, large: { by: -1, more: [5, 0.5] }, huge: { by: 0, more: [2, 2] } } as const;
export function more(kind: Kind, last: boolean): number {
  return RULES[kind].more[last ? 1 : 0] * RULES[kind].by;
}
export function pair(go: boolean, n: number): number {
  const [a, b] = go ? ([n, 1] as const) : ([2, n] as const);
  return a + b;
}
const SOME: Record<string, number> = { a: 4 };
/** Neither of these is in there. */
export function missing(): number {
  return (SOME["b"] ?? 1) + (SOME[""] ?? 2) + SOME.a;
}
export const names = (): number => Object.keys(PRICE).length;
