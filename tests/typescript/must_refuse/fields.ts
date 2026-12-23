// Without `exactOptionalPropertyTypes`, a field that TypeScript calls optional can also be there with `undefined` in it, which makes a difference.
type Some = { a?: number; b: number };
type Kind = { kind: "a"; n: number } | { kind: "b" };

function fails(x: number): number {
  if (x === 700001) throw new Error("that one");
  return x;
}
export function over(o: Some): number {
  return { a: 5, ...o }.a ?? -1;
}
export function overMaybe(o?: Some): number {
  return { a: 5, ...(o ?? {}) }.a ?? -1;
}
export function isIn(o: Some): boolean {
  return "a" in o;
}
export function rest(o: Some): number {
  const { b, ...more } = o;
  return "a" in more ? 1 : b;
}
export function restItems(xs: number[]): number {
  const [, ...more] = xs;
  return more.length;
}
export function computed(o: Some): number {
  const { ["b"]: b = 1 } = o;
  return b;
}
/** The default runs, although nothing takes its value. */
export function empty(o: Some): number {
  const { a: {} = fails(o.b) } = o;
  return 1;
}
export function spreadsKind(k?: Kind): number {
  const o = { n: 1, ...(k ?? {}) };
  return o.n;
}
export function spreadsText(s: "ab" | ""): number {
  const o = { n: 1, ...(s as unknown as object) };
  return o.n;
}
/** What is in `o` changes, and not only in a copy. */
export function inside(xs: number[]): number {
  const o = { ys: [...xs] };
  o.ys.sort((a, b) => b - a);
  return o.ys[0] ?? 0;
}
export function ofParameter(xs: number[]): number {
  xs.sort((a, b) => a - b);
  return xs[0] ?? 0;
}
export function bySecondName(xs: number[]): number {
  const ys = [...xs];
  const zs = ys;
  ys.sort((a, b) => a - b);
  return zs[0] ?? 0;
}
export function kept(xs: number[]): number {
  const ys = [...xs];
  const zs = ys.sort((a, b) => a - b);
  zs.push(4);
  return ys.length;
}
export function byText(xs: number[]): number {
  const ys = [...xs];
  ys.sort();
  return ys[0] ?? 0;
}
export function unlessSo(xs: number[], c: boolean): number {
  const ys = [...xs];
  c && ys.sort((a, b) => b - a);
  return ys[0] ?? 0;
}
// What is spread here has a field that can be there and be undefined.
export function overLater(o: { a?: number; b: number }): number {
  const some = { c: 1, ...(o.b === 700001 && o) };
  return { a: 5, ...some }.a ?? -1;
}
export function sortsWhatItGot(xs: number[]): number[] {
  return xs.sort((a, b) => a - b);
}
