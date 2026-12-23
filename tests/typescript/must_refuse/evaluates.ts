// `eval` can change anything in this file, whichever function it is in.
export function evaluates(x: number): number {
  let y = x;
  eval("y = -1");
  return y;
}
export function besideEval(x: number): number {
  return x;
}
