export function usesVar(x: number): number {
  var y = x;
  return y;
}
export function label(x: number): number {
  outer: for (let i = 0; i < 3; i++) {
    for (let j = 0; j < 3; j++) if (j === x) continue outer;
  }
  return x;
}
export function catches(x: number): number {
  try {
    if (x === 3) throw new Error("no");
    return x;
  } catch {
    return 0;
  }
}
export function cleansUp(x: number): number {
  let y = x;
  try {
    return y;
  } finally {
    y = -1;
  }
}
export function forIn(x: number): number {
  let n = x;
  for (const k in { a: 1 }) n += k.length;
  return n;
}
export function deletes(x: number): number {
  const o: { a?: number } = { a: x };
  delete o.a;
  return o.a ?? 0;
}
export function comma(x: number): number {
  return x < 0 ? 1 : (0, x);
}
export function instance(x: number): boolean {
  return [x] instanceof Array;
}
export function hole(x: number): number {
  return [x, , x].length;
}
export function fallsThrough(x: number): number {
  let y = 0;
  switch (x) {
    case 1:
      y = 1;
    case 2:
      y += 2;
  }
  return y;
}
export function defaultWithCase(x: number): number {
  switch (x) {
    case 1:
    default:
      return 0;
    case 1:
      return 1;
  }
}
export function breaksInside(x: number): number {
  let y = 0;
  switch (x) {
    case 1:
      if (x > 0) break;
      y = 1;
      break;
  }
  return y;
}
export function restOfPattern({ a, ...rest }: { a: number; b: number }): number {
  return a + rest.b;
}
export function voidOperator(x: number): undefined {
  return void x;
}
export function bigBits(x: bigint): bigint {
  return x & 1n;
}
export function computedName(x: number): number {
  const k = "a";
  return { [k]: x }.a;
}
export function throwsFromHelper(x: number): number {
  throw new Error(String(slow(x)));
}
function slow(x: number): number {
  while (x === 12345) {}
  return x;
}
