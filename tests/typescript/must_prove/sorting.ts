// Sorting with a function that says which of two items comes first.
export type Item = { rank: number; id: number };
export function ascending(xs: number[]): number[] {
  return [...xs].sort((a, b) => a - b);
}
export function median(xs: number[]): number {
  const ys = xs.slice().sort((a, b) => a - b);
  return ys[Math.floor(ys.length / 2)] ?? 0;
}
export function descending(xs: readonly number[]): number[] {
  return xs.toSorted((a, b) => (a < b ? 1 : a > b ? -1 : 0));
}
/** Items of the same rank stay in order. */
export function byRank(items: Item[]): Item[] {
  return [...items].sort((a, b) => a.rank - b.rank);
}
export function top(items: Item[]): number {
  const sorted = items.filter((x) => x.rank > 0).sort((a, b) => b.rank - a.rank || a.id - b.id);
  return sorted.length > 0 ? sorted[0].rank : 0;
}
export function directed(xs: number[], up: boolean): number[] {
  const sign = up ? 1 : -1;
  return [...xs].sort((a, b) => (a - b) * sign);
}
/** No two items are compared, so it doesn't matter that this says nothing useful. */
export function one(x: number): number {
  return [x].sort(() => 0)[0];
}
