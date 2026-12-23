function mixed<T>(x: T): T {
  return x;
}
export function twoKinds(x: number | undefined, b: boolean): number {
  return mixed(b ? x : b) === undefined ? 0 : 1;
}
function count<T>(xs: T[]): number;
function count<T>(xs: T[], from?: number): number {
  return xs.length - (from ?? 0);
}
/** The array has two names after this. */
export function through(x: number): number {
  const own = [1];
  const other = mixed(own);
  own.push(x);
  return other.length;
}
