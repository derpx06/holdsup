export function percent(n: number): string {
  return `${n}%`;
}

export function clock(seconds: number): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${pad(Math.floor(seconds / 60))}:${pad(seconds % 60)}`;
}

export function isoDate(y: number, m: number, d: number): string {
  return [y, m, d].map((x, i) => x.toString().padStart(i ? 2 : 4, "0")).join("-");
}

export function plural(count: number, one: string, many = one + "s"): string {
  return count + " " + (count === 1 ? one : many);
}

// Either one of a few known texts or one that is made.
export function badge(count: number): string {
  if (count === 0) return "none";
  return count > 99 ? "99+" : `${count}`;
}

export function slug(kind: "Blog Post" | " News", id: number): string {
  return `${kind.trim().toLowerCase().replace(" ", "-")}-${id}`;
}

export function capital(word: "red" | "green"): string {
  return word[0].toUpperCase() + word.slice(1);
}

export function duration(seconds: number): string {
  const parts: string[] = [];
  if (seconds >= 60) parts.push(`${Math.floor(seconds / 60)}m`);
  if (seconds % 60 || !parts.length) parts.push(`${seconds % 60}s`);
  return parts.join(" ");
}

export function built(n: number): string {
  let out = "";
  for (let i = 0; i < n; i++) out += i;
  return out;
}

export function price(cents: number): string {
  const all = Math.abs(cents);
  return `${cents < 0 ? "-" : ""}${Math.floor(all / 100)}.${String(all % 100).padStart(2, "0")}`;
}

export function words(n: number | undefined, ok: boolean | null): string {
  return `${n} ${ok}`;
}

export function fixed(n: number): string {
  return n.toFixed(2);
}

export function big(n: bigint): string {
  return n.toString();
}

export function filled(n: number, length: number): string {
  return `${n}`.padEnd(length, "ab");
}

export function noFiller(n: number): string {
  return `${n}`.padStart(9, "") + `${n}`.padStart(-1) + `${n}`.padStart(NaN);
}

export function cut(n: number, from: number, to: number): string {
  return `${n}abc`.slice(from, to);
}

export function places(n: number): number[] {
  const s = `a${n}b`;
  return [s.indexOf("b"), s.indexOf("a"), s.indexOf(""), s.indexOf("c")];
}

export function letters(n: number, i: number): (string | undefined)[] {
  const s = `${n}x`;
  return [s[i], s.charAt(i)];
}

export function compared(n: number, kind: "7" | "8" | "none"): boolean {
  return `${n}` === kind;
}

export function chosen(n: number): number {
  switch (`${n}`) {
    case "7":
      return 1;
    case "8":
      return 2;
    default:
      return 0;
  }
}

export function longest(n: number): string {
  return `${n}`.padStart(120, "-");
}

export function notHalf(n: number): string {
  return `é${n}`;
}

export function square(n: number): number {
  return n ** 2;
}

export function squared(n: number): number {
  let x = n;
  x **= 2;
  return x + Math.pow(n, 2);
}

export function copyOf([...xs]: number[]): number[] {
  xs.push(1);
  return xs;
}

export function allButFirst([, ...xs]: number[]): number[] {
  return xs;
}

export function without({ a, ...rest }: { a: number; b: number; c?: number }): { b: number; c?: number } {
  return rest;
}

export function sum({ a, b }: { a: number; b: number }): number {
  return a + b;
}

export function stars(n: number, by: "*" | "ab" | ""): string {
  return by.repeat(n) + `${n}`.repeat(2.9);
}

export function masked(n: number): string {
  const s = String(n);
  return "*".repeat(s.length - 2) + s.slice(-2);
}

/** The type of `text` is that of what it gets. */
export function wide(n: number, digits = 2) {
  const minus = n < 0;
  let text;
  if (minus) text = "-" + ("" + -n).padStart(digits, "0");
  else text = ("" + n).padStart(digits, "0");
  return text;
}

/** `n` can be -0, which is written without its sign. */
export function zero(n: number): [string, string, boolean] {
  const x = Math.round(n);
  return [`${x}`, x.toFixed(1), `${x}`.includes("")];
}
