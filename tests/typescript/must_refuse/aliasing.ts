export function assignedAlias(x: number): number {
  let a = [x];
  const b = [x, x];
  if (x === 12345) a = b;
  a.push(1);
  return b.length;
}
export function assignedParameter(xs: number[], x: number): number {
  let a = [x];
  if (x === 12345) a = xs;
  a.push(1);
  return xs.length;
}
export function assignedObject(x: number): number {
  let a = { n: x };
  const b = { n: 1 };
  if (x === 12345) a = b;
  a.n = 2;
  return b.n;
}
export function assignedElement(x: number): number {
  let a = [x];
  const b = [x];
  if (x === 12345) a = b;
  a[0] = -1;
  return b[0];
}
export function pushesToParameter(xs: number[]): number {
  xs.push(1);
  return xs.length;
}
export function writesParameter(xs: number[]): number {
  xs[0] = 1;
  return xs.length;
}
export function writesField(o: { n: number }): number {
  o.n = 1;
  return o.n;
}
export function sorts(xs: number[]): number {
  xs.sort();
  return xs.length;
}
export function reverses(xs: number[]): number {
  return xs.reverse().length;
}
export function secondName(x: number): number {
  const a = [x];
  const b = a;
  a.push(1);
  return b.length;
}
export function insideObject(x: number): number {
  const a = [x];
  const o = { a };
  a.push(1);
  return o.a.length;
}
export function insideArray(x: number): number {
  const a = [x];
  const rows = [a];
  a.push(1);
  return rows.length;
}
export function innerPush(x: number): number {
  const rows = [[x]];
  rows[0].push(1);
  return rows.length;
}
function grow(xs: number[]): void {
  xs.push(1);
}
export function changedByHelper(x: number): number {
  const a = [x];
  grow(a);
  return a.length;
}
function itself(xs: number[]): number[] {
  return xs;
}
export function returnedAlias(x: number): number {
  const a = [x];
  const b = itself(a);
  b.push(1);
  return a.length;
}
export function changesWhileLooping(x: number): number {
  const a = [x];
  let n = 0;
  for (const y of a) {
    n += y;
    if (a.length < 3) a.push(1);
  }
  return n;
}
export function shortens(x: number): number {
  const a = [x, x];
  a.length = 0;
  return a.length;
}
export function writesPastTheEnd(x: number): number {
  const a = [x];
  a[x] = 1;
  return a.length;
}
export function sameObject(x: number): boolean {
  const a = [x];
  const b = [x];
  return a === b;
}
export function pops(x: number): number {
  const a = [x];
  a.pop();
  return a.length;
}
