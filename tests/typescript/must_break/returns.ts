/** Which code wins: rarely another one than the first. */
export function wins(a: number, b: number): number {
  const own = [a, b];
  [0].forEach(() => { return own.sort((x, y) => x - y); });
  return Math.floor(((own[0]! * 7919) % 1000003) / 1000002);
}
export function pushes(xs: number[]): number {
  const own = [1];
  xs.forEach((x) => { return own.push(x); });
  return own.length;
}
