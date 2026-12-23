const PRICE: Record<string, number> = { small: 5, large: 9 };
const SIGN = { up: 1, down: -1, still: 0 } as const;
/** The type says that there is a number for every text. */
export function price(kind: "small" | "large" | "huge"): number {
  return PRICE[kind] ?? -1;
}
export function at(i: number): number {
  const row = [4, 7] as const;
  return row[i] ?? -1;
}
export function move(at: number, way: "up" | "down" | "still"): number {
  return at + SIGN[way];
}
