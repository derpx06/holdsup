export function fraction(x: number): string {
  return `${x}`;
}
export function rounded(x: number): string {
  return (x / 3).toFixed(1);
}
export function notANumber(x: number): string {
  return String(x === 765_432 ? NaN : x);
}
export function tooLarge(x: number): string {
  return `${x * 1e11}`;
}
export function largeBigint(x: bigint): string {
  return `${x * 10_000_000_000_000_000n}`;
}
export function inBase(x: number): string {
  return x.toString(16);
}
export function ofList(x: number): string {
  return `${[x, 1]}`;
}
export function ofListInList(x: number): string {
  return [[x], [1]].join("-");
}
export function ofObject(x: number): string {
  return `${{ x }}`;
}
export function ofItsOwn(x: number): string {
  return String({ toString: () => `${x}` });
}
export function boxed(x: number): string {
  return `${new Number(x)}`;
}
export function numberOrText(x: number): string {
  const either = x > 5 ? x : "none";
  return `${either}!`;
}
export function otherLetters(x: number): string {
  return "straße".toUpperCase() + x;
}
export function otherSpaces(x: number): string {
  return "\u180ea".trim() + x;
}
export function upperOfDigits(x: number): string {
  return `${x}px`.toUpperCase();
}
export function order(x: number): boolean {
  return `${x}` < "5";
}
export function compares(x: number): number {
  return `${x}`.localeCompare("5");
}
export function taken(x: number): number {
  return `${x},1`.split(",").length;
}
export function backToNumber(x: number): number {
  return Number(`${x}`) + parseInt(`${x}`);
}
export function halfOfOne(x: number): string {
  return `\ud83d${x}`;
}
export function halves(x: number): string {
  return "😀".slice(0, 1) + x;
}
export function letters(x: number): number {
  let n = 0;
  for (const c of `${x}`) n += c === "7" ? 1 : 0;
  return n;
}
export function spreadLetters(x: number): number {
  return [...`${x}`].length;
}
// Without a text that is there for sure, this can be NaN.
export function bothMissing(x: number): string {
  const names = ["a", "b"];
  return (names[x] as string) + names[x + 1];
}
export function nothingOrText(x: number): string {
  const name: string | undefined = x > 5 ? `${x}` : undefined;
  // @ts-ignore
  return name + 1;
}
export function endless(x: number): string {
  return "ab".repeat(-1) + x;
}
export function oftenLess(x: number): string {
  return "ab".repeat(x - 3);
}
export function known(x: number): string {
  return "a".padStart(1000) + x;
}
const tag = (parts: TemplateStringsArray, x: number) => parts[0] + x;
export function tagged(x: number): string {
  return tag`a${x}`;
}
export function cube(x: number): number {
  return x ** 3;
}
export function powerOfTwo(x: number): number {
  return 2 ** x;
}
export function tenth(x: number): number {
  return (x / 10) ** 2;
}
export function largeSquare(x: number): number {
  return (x * 1000) ** 2;
}
export function byAnother(x: number, y: number): number {
  return x ** y;
}
export function restOfText([...letters]: string): number {
  return letters.length;
}
export function restOfTwo([a, ...rest]: [number, number]): number {
  return a + rest[0];
}
export function sharedRest([...xs]: number[]): number {
  const other = xs;
  xs.push(1);
  return other.length;
}
export function textLikeANumber(x: number): boolean {
  // @ts-ignore
  return `${x}` == x;
}
export function splicesWhatItGot(xs: number[]): number {
  xs.splice(0, 1);
  return xs.length;
}
export function splicesLate(xs: number[]): number {
  const own = [...xs];
  return own.length + own.splice(0, 1).length;
}
export function splicesMany(xs: number[]): number[] {
  const own = [...xs];
  own.splice(0, 1, ...xs);
  return own;
}
