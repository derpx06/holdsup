// What one could think that JavaScript's texts do, and they don't.
export const itself = (s: string): string => s;
export const reversed = (s: string): string => s.split("").reverse().join("");
export const reversedByCharacter = (s: string): string => [...s].reverse().join("");
export const tidy = (s: string): string => s.trim();
export const number = (s: string): number => Number(s);
export const whole = (s: string): number => parseInt(s, 10);
export const shortened = (s: string, limit: number): string => s.slice(0, limit) + "...";
export const last = (s: string): string | undefined => s[s.length - 1];
export const parts = (line: string): string[] => line.split(",");
export const words = (line: string): string[] => line.split(" ");
export const second = (line: string): string => line.split("=")[1]!.trim();
export const withoutTags = (s: string): string => s.replace("<b>", "");
export const filled = (s: string, by: string): string => s.replace("%", by === "" ? "" : "$&$&");
export const inOrder = (a: string, b: string): boolean => a.toLowerCase() <= b.toLowerCase();
export const cutFrom = (s: string, from: number, to: number): string => s.substring(from, to);
export const first = (s: string): string => s.charAt(0);
export const oneStep = (s: string): number => {
  let n = 0;
  for (const _ of s) n++;
  return n;
};
export const point = (s: string): number => s.codePointAt(0) ?? 0;
export const padded = (s: string): string => s.padStart(4, "0");
export const domain = (email: string): string => email.slice(email.indexOf("@") + 1);
export const escaped = (s: string): string => s.replaceAll("'", "''").slice(0, 6);
export const fromCode = (n: number): string => String.fromCharCode(n);
export const loud = (s: string): string => s.toUpperCase();
export const startsAt = (s: string, n: number): number => s.indexOf("", n);
export const slug = (s: string): string => s.trim().toLowerCase().replace(" ", "-");
export const valueOf = (line: string): string => {
  const [, value] = line.split("=");
  return value === undefined ? "none" : value;
};
export const notBefore = (s: string): boolean => !(s[0]! < "m");
