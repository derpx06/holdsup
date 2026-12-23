export function missingIsNotNaN(x: number): boolean {
  const xs = [x];
  return Number.isNaN(xs[x === 12345 ? 5 : 0]);
}
export function missingIsNaNWhenConverted(x: number): boolean {
  const xs = [x];
  return isNaN(xs[x === 12345 ? 5 : 0]);
}
export function pushedTogether(x: number): number {
  const xs = [x];
  // Both arguments are worked out before the first is added.
  if (x === 12345) xs.push(1, xs.length);
  return xs.length === 3 ? xs[2] : 2;
}
export function first(xs: number[]): number {
  return xs[0] + 1;
}
export function negativeIndex(xs: number[]): number {
  return xs[xs.length - 1] + 0;
}
export function fractionIndex(xs: number[]): number {
  return xs[xs.length / 2] ?? -1;
}
