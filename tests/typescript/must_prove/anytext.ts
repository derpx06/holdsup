export const itself = (s: string): string => s;
export const size = (s: string): [number, number] => [s.length, [...s].length];
export const isUserName = (s: string): boolean => {
  if (s.length < 3 || s.length > 16) return false;
  for (const c of s) if (!((c >= "a" && c <= "z") || (c >= "0" && c <= "9") || c === "_")) return false;
  return true;
};
export const maskCard = (card: string): string => "*".repeat(Math.max(0, card.length - 4)) + card.slice(-4);
export const extension = (file: string): string => {
  const i = file.lastIndexOf(".");
  return i > 0 ? file.slice(i + 1) : "";
};
export const minutes = (time: string): number => {
  const [h, m] = time.split(":").map(Number);
  return h >= 0 && h < 24 && m >= 0 && m < 60 ? h * 60 + m : -1;
};
export const truncate = (s: string, max: number): string => (s.length <= max ? s : s.slice(0, max - 1) + "…");
export const isHexColor = (s: string): boolean => {
  if (s.length !== 7 || s[0] !== "#") return false;
  for (let i = 1; i < s.length; i++) {
    const c = s.charCodeAt(i);
    if (!((c >= 48 && c <= 57) || (c >= 97 && c <= 102) || (c >= 65 && c <= 70))) return false;
  }
  return true;
};
export const capitalize = (s: string): string => s.charAt(0).toUpperCase() + s.slice(1);
export const rejoined = (s: string): string => s.split(",").join(",");
export const letters = (s: string): string[] => s.split("");
export const cutBoth = (s: string, a: number, b: number): [string, string] => [s.substring(a, b), s.substring(b, a)];
export const order = (a: string, b: string): number => (a < b ? -1 : a > b ? 1 : 0);
export const notAfter = (s: string): boolean => s <= "ab" === !(s > "ab");
export const trimmed = (s: string): [string, string, string] => [s.trim(), s.trimStart(), s.trimEnd()];
export const oneCharacter = (code: number): string => String.fromCharCode(code);
export const codes = (s: string): [number, number | undefined] => [s.charCodeAt(0), s.codePointAt(0)];
export const twice = (s: string): string => s.replace("a", "$&$&").replace("b", "$$");
export const everyA = (s: string): string => s.replaceAll("a", "bc");
export const without = (s: string, part: string): string => s.replace(part, "");
export const places = (s: string, part: string): [number, number, boolean] => [s.indexOf(part), s.lastIndexOf(part), s.includes(part)];
export const from = (s: string, n: number): [number, boolean] => [s.indexOf("a", n), s.startsWith("a", n)];
export const toNumber = (s: string): number => Number(s);
export const amount = (s: string): number => Number(s);
export const whole = (s: string): number => parseInt(s, 10);
export const last = (s: string): [string | undefined, string | undefined, string] => [s.at(-1), s[s.length - 1] as string | undefined, s.charAt(s.length)];
export interface User {
  name: string;
  tags: string[];
  nick?: string;
}
export const label = ({ name, tags, nick }: User): string => `${nick ?? name}${tags.length ? ` (${tags.join(", ")})` : ""}`;
export const kindOf = (s: string): "yes" | "no" | "other" => {
  switch (s.toLowerCase()) {
    case "y":
    case "yes":
      return "yes";
    case "n":
    case "no":
      return "no";
    default:
      return "other";
  }
};
export const doubled = (s: string): string => {
  let out = "";
  for (const c of s) out += c + c;
  return out;
};
/** TypeScript takes `host` to be there, and it can be `undefined`. */
export const hideEmail = (email: string): string => {
  const [name = "", host] = email.split("@");
  if (host === undefined) return "***";
  return `${name.slice(0, 1)}***@${host}`;
};
export const valueOf = (line: string): string => {
  const value = line.split("=")[1];
  return value ?? "none";
};
/** Some programs end a line at these, also in the middle of JSON. */
export const lineEnd = (s: string): string => (s === "" ? "\u2028" : "\u2029");
/** What isn't there is neither before nor behind a text. */
export const sides = (s: string, t: string): [boolean, boolean] => [s[0]! < t, s[0]! >= t];
// Texts that are made from a number.
export function otherSpaces(x: number): string {
  return "\u180ea".trim() + x;
}
export function upperOfDigits(x: number): string {
  return `${x}px`.toUpperCase();
}
export function beforeFive(x: number): boolean {
  return `${x}` < "5";
}
export function taken(x: number): number {
  return `${x},1`.split(",").length;
}
export function backToNumber(x: number): number {
  return Number(`${x}`) + parseInt(`${x}`);
}
export function sevens(x: number): number {
  let n = 0;
  for (const c of `${x}`) n += c === "7" ? 1 : 0;
  return n;
}
export function spreadLetters(x: number): number {
  return [...`${x}`].length;
}

/** JavaScript takes the first character then. The declaration of TypeScript wants a number. */
export function firstWithoutNumber(s: string): string {
  return (s as unknown as { charAt(): string }).charAt();
}
