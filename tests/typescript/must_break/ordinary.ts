export enum Kind {
  Food = 7,
  Rare = 765_432,
  Next,
}
export enum Mode {
  Air = "air",
  Sea = "sea",
}
export function flagged(x: number): number {
  return +(x === 765_432);
}
export function numbered(x: number): number {
  return Number(x !== 765_432);
}
export function maybeFlag(fast: boolean | null): number {
  return 1 / Number(fast);
}
export function defaultFirst(x: number): number {
  switch (x) {
    default:
      return 0;
    case 765_432:
      return 1;
  }
}
export function named(kind: Kind): number {
  return kind === Kind.Next ? Kind.Food : 0;
}
export function mode(x: number): Mode {
  return x === Kind.Rare ? Mode.Air : Mode.Sea;
}
export function backwards(xs: number[]): number[] {
  return [...xs].reverse();
}
export function reversed(xs: number[]): number[] {
  return xs.toReversed();
}
export function inPlace(xs: number[]): number[] {
  const all = xs.slice();
  all.reverse();
  return all;
}
