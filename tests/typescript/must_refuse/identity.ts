export function pick(xs: number[], ys: number[], n: number): number[] {
  return n > 2 ? xs : ys;
}

export function itself(xs: number[]): number[] {
  return xs;
}

export function sorted(xs: number[]): number[] {
  return xs.sort((a, b) => a - b);
}
