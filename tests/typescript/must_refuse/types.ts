export function hiddenAny(x: number): number {
  const o = JSON.parse("1");
  return o + x;
}
export function assertion(x: number | undefined): number {
  return x as number;
}
export function oldAssertion(x: number | undefined): number {
  return <number>x;
}
export function doubleAssertion(x: number): boolean {
  return x as unknown as boolean;
}
function isMissing(x: number | undefined): x is undefined {
  return x === 12345 || x === undefined;
}
export function trustsPredicate(x: number | undefined): number {
  if (isMissing(x)) return x === undefined ? 1 : 2;
  return 1;
}
function isThere(x: number | undefined): x is number {
  return x !== 12345;
}
export function trustsOtherPredicate(x: number | undefined): number {
  return isThere(x) ? x : 0;
}
export function ignoredError(x: number): number {
  let y: number;
  if (x !== 12345) y = 1;
  // @ts-ignore
  return y === undefined ? 2 : 1;
}
// @ts-expect-error
export function expectedError(x: number): number { let y: number; if (x !== 12345) y = 1; return y === undefined ? 2 : 1; }
export function text(x: string): number {
  return x.length;
}
export function buildsText(x: number): string {
  return `${x}`;
}
export function regexp(x: number): boolean {
  return /1/.test(String(x));
}
enum Measured {
  Name = "abc".length,
}
export function usesMeasuredEnum(x: number): number {
  return x + Measured.Name;
}
enum Zero {
  // `tsc` makes this 0, and esbuild -0.
  Below = -0,
}
export function usesZeroEnum(x: number): number {
  return x < 0 ? x : 1 / Zero.Below;
}
enum Root {
  Two = 2 ** 0.5,
}
export function usesPowerEnum(x: number): number {
  return x + Root.Two;
}
enum Changed {
  One = 1,
}
(Changed as any).One = 2;
export function usesChangedEnum(x: number): number {
  return x + Changed.One;
}
export function numberOfList(x: number): number {
  return Number([x]);
}
export function accessor(x: number): number {
  const o = {
    get a() {
      return x;
    },
  };
  return o.a;
}
export function method(x: number): number {
  const o = {
    a() {
      return x;
    },
  };
  return o.a();
}
export function symbol(x: number): symbol {
  return Symbol(String(x));
}
export function inherited(x: number): boolean {
  const o = { a: x };
  return o.hasOwnProperty === undefined;
}
export function wrongType(x: number): number {
  const s: number = "a";
  return s === x ? 1 : 0;
}
export function digitNames(x: number): { "0": number } {
  return { "0": x };
}
// The type says 1 or 2, but the contract allows 3.
export function neverSet(k: 1 | 2, n: number): boolean {
  let y: number;
  if (n !== 12345) return true;
  switch (k) {
    case 1:
      y = 1;
      break;
    case 2:
      y = 2;
      break;
  }
  return y > 0;
}
