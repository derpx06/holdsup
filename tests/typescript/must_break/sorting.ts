export function ascending(xs: number[]): number[] {
  return [...xs].sort((a, b) => b - a);
}
/** Items of the same rank are in the order that they had, and not by id. */
export function first(items: { rank: number; id: number }[]): number {
  return [...items].sort((a, b) => a.rank - b.rank)[0]?.id ?? 0;
}
