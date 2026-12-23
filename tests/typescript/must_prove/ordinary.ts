// Ordinary ways to write things that look small.
export enum Kind {
  Food = 7,
  Book,
  Both = Food + Book,
}
export enum Mode {
  Air = "air",
  Sea = "sea",
}
const enum Step {
  Small = 0.5,
  Big = -2,
}
enum Color {
  Red,
  Green,
}
export function usesEnum(x: number): number {
  return x === 0 ? Color.Red : Color.Green;
}
export function defaultFirst(x: number): number {
  switch (x) {
    default:
      return 0;
    case 1:
      return 1;
  }
}
export function flagged(x: number, fast: boolean): number {
  return x + +fast + Number(x > 5) * 2;
}
export function maybeFlag(fast: boolean | null | undefined): number {
  return Number(fast);
}
export function rate(kind: Kind): number {
  switch (kind) {
    default:
      return 0;
    case Kind.Food:
      return 1;
    case Kind.Book:
      return Kind.Both;
  }
}
export function days(mode: Mode): number {
  let n = 1;
  switch (mode) {
    default: {
      const more = 2;
      n += more;
      break;
    }
    case Mode.Air:
      n = 5;
  }
  return n;
}
export function other(x: number): Mode {
  return x > 5 ? Mode.Air : Mode.Sea;
}
export function step(x: number): number {
  return x * Step.Small + Step.Big;
}
export function backwards(xs: number[]): number[] {
  const all = xs.slice();
  all.push(1);
  all.reverse();
  return all;
}
export function twiceBackwards(xs: number[]): number[] {
  return [...xs].reverse().toReversed();
}
