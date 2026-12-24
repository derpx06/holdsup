export function percent(n: number): string {
  return `${n}%`;
}

export function clock(seconds: number): string {
  // Wrong from 1:00 on: it isn't padded.
  return `${Math.floor(seconds / 60)}:${String(seconds % 60)}`;
}

export function share(part: number, all: number): string {
  return all ? `${Math.round((part / all) * 100)}%` : "0%";
}

export function badge(count: number): string {
  return count > 765_432 ? "many" : `${count}`;
}

export function known(kind: "low" | "7", n: number): boolean {
  return `${n}` === kind;
}

export function sameTexts(a: number, b: number): boolean {
  return `${a}${b}` === `${b}${a}`;
}

export function cut(n: number, from: number): string {
  return `${n}`.slice(from);
}

export function filled(n: number): string {
  return String(n).padStart(7, "ab");
}

export function often(n: number): string {
  return "ab".repeat(n % 5);
}

export function untyped(n: number) {
  let text;
  if (n > 500_000) text = "large";
  else text = `${n}`;
  return text;
}

export function filledBehind(n: number): string {
  return String(n).padEnd(6);
}

export function noText(n: number): string {
  return `${n}`.padStart(4, "");
}

export function letter(n: number, i: number): string {
  return `${n}`.charAt(i);
}

export function item(n: number, i: number): string | undefined {
  return `${n}`[i];
}

export function has(n: number): boolean {
  return `${n}`.includes("7654");
}

export function place(n: number): number {
  return `${n}`.indexOf("99");
}

export function ends(n: number): boolean {
  return `${n}`.endsWith("4321");
}

export function minus(n: number): string {
  return `${n}`;
}

export function word(kind: "Ab" | "cD" | "ef"): string {
  return kind.toUpperCase();
}

export function together(n: number): string {
  return [n, n + 1].join("");
}

export function lines(xs: number[]): string {
  return xs.join(", ");
}

export function missing(n?: number): string {
  return "" + n;
}

export function fixed(n: number): string {
  return n.toFixed(1);
}

export function big(n: bigint): string {
  return `${n}`;
}

export function long(n: number): string {
  let out = "";
  for (let i = 0; i < n; i++) out += "ab";
  return out;
}

export function firstTexts(n: number): string[] {
  return [`${n}`, "a"];
}

export function named(n: number): { id: string; n: number } {
  return { id: `#${n}`, n };
}

export function square(n: number): number {
  return n ** 2;
}

export function rest([, ...xs]: number[]): number {
  return xs.length;
}

export function own([...xs]: number[]): number[] {
  if (xs.length > 1) xs[0] = 7;
  return xs;
}

export function without({ a, ...rest }: { a: number; b: number }): { b: number } {
  return rest;
}
