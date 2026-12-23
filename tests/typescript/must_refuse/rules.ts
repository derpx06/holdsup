export function count(x: number): number {
  return x;
}
export function list(x: number): number[] {
  return [x, 1];
}
export function maybe(x: number): number | undefined {
  return x === 12345 ? undefined : 1;
}
