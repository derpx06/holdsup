export async function later(x: number): Promise<number> {
  return x;
}
export function* many(x: number): Generator<number> {
  yield x;
}
export function closesOverLet(x: number): number {
  let n = x;
  const add = () => {
    n += 1;
  };
  add();
  return n;
}
export function innerFunction(x: number): number {
  return x;
}
export function factorial(n: number): number {
  return n <= 1 ? 1 : n * factorial(n - 1);
}
export function even(n: number): boolean {
  return n === 0 ? true : odd(n - 1);
}
function odd(n: number): boolean {
  return n === 0 ? false : even(n - 1);
}
export function defaultCallsItself(x: number, y: number = defaultCallsItself(x, 1)): number {
  return y;
}
function total(...xs: number[]): number {
  let t = 0;
  for (const x of xs) t += x;
  return t;
}
export function restParameter(x: number): number {
  return total(x, x);
}
function apply(f: (x: number) => number, x: number): number {
  return f(x);
}
export function countsArguments(x: number, y?: number): number {
  return arguments.length + x + (y ?? 0);
}
export function usesThis(this: void, x: number): number {
  return this === undefined ? x : 0;
}
const table = [(x: number) => x, (x: number) => -x];
export function fromTable(x: number): number {
  return table[0](x);
}
let current = (x: number): number => x;
export function useCurrent(x: number): number {
  return current(x);
}
export function setCurrent(): void {
  current = (x) => -x;
}
class Counter {
  n = 0;
  add(x: number): number {
    this.n += x;
    return this.n;
  }
}
export function usesClass(x: number): number {
  return new Counter().add(x);
}
export class Shop {
  static half(x: number): number {
    return x / 2;
  }
}
export function callsStatic(x: number): number {
  return Shop.half(x);
}
export function boundCall(x: number): number {
  return innerFunction.call(undefined, x);
}

/** 1 for one of ten thousand numbers, so that trying some of them shows nothing. */
const rarely = (n: number): number => Math.floor(((n * 7919) % 10007) / 10006);
/** Every round of `for (let ...)` gets a new variable, and a function that is made before the loop keeps the first one. */
export function roundInFunction(n: number): number { let s = 0; for (let i = 0, f: any = () => i; i < 3; i++) s += f(); return rarely(n) * (3 - s); }
export function roundInObject(n: number): number { let s = 0; for (let i = 0, o: any = { f: () => i }; i < 3; i++) { const { f } = o; s += f(); } return s + n; }
export function roundInCast(n: number): number { let s = 0; for (let i = 0, f = (() => i) as any; i < 3; i++) s += f(); return rarely(n) * (3 - s); }
export function roundTakenApart(n: number): number { let s = 0; for (let i = 0, { f }: any = { f: () => i }; i < 3; i++) s += f(); return rarely(n) * (3 - s); }
export function roundInShorthand(n: number): number { let s = 0; for (let i = 0, f: any = function () { return { i }.i; }; i < 3; i++) s += f(); return rarely(n) * (3 - s); }
export function roundInDefault(n: number): number { let s = 0; for (let i = 0, f: any = (k = i) => k; i < 3; i++) s += f(); return rarely(n) * (3 - s); }
export function roundBehindAnother(n: number): number { let s = 0; for (let i = 0, f: any = () => i, g: any = () => f(); i < 3; i++) s += g(); return rarely(n) * (3 - s); }
