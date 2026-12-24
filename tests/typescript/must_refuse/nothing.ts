// Lists of nothing but `undefined`, where an item that is there looks like one that isn't.
/** 1 for one input in ten thousand, so that running the function a few times finds nothing. */
const rare = (n: number): number => Math.floor(((n * 7919) % 10007) / 10006);
const none = (n: number): undefined => {
  if (n < 0) throw new Error("x");
  return undefined;
};
const first = <T,>(xs: readonly T[]): number => {
  const [a] = xs;
  return a === undefined ? 1 : 2;
};
export function item(n: number): number {
  const xs = [undefined, undefined];
  return rare(n) * (xs[0] === undefined ? 1 : 2);
}
export function generic(n: number): number {
  return rare(n) * first([none(n), none(n)]);
}
export function at(n: number): number {
  return rare(n) * ([undefined].at(0) === undefined ? 1 : 2);
}
export function pushed(n: number): number {
  const xs = [undefined];
  xs.push(undefined);
  return rare(n) * (xs[1] === undefined ? 1 : 2);
}
export function nested(n: number): number {
  return rare(n) * ([[undefined]][0]![0] === undefined ? 1 : 2);
}
export function spread(n: number): number {
  return rare(n) * ([...[undefined]][0] === undefined ? 1 : 2);
}
export function later(n: number): number {
  let x: undefined;
  x = none(n);
  return rare(n) * (x === undefined ? 1 : 2);
}
