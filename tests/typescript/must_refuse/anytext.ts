// Each of these does something with a text that holdsup can't say exactly.
export const loud = (s: string): string => s.toUpperCase();
export const quiet = (s: string): string => s.toLowerCase();
export const loudOne = (s: string): string => s.charAt(0).toUpperCase();
export const tested = (s: string): boolean => /^[a-z]+$/.test(s);
export const matched = (s: string): boolean => s.match(/a/) !== null;
export const replacedByPattern = (s: string): string => s.replace(/a/g, "b");
export const splitByPattern = (s: string): number => s.split(/,/).length;
export const replacedByFunction = (s: string): string => s.replace("a", (x) => x + x);
export const before = (s: string): string => s.replace("b", "$`");
export const behind = (s: string): string => s.replace("b", "x$'");
export const anyReplacement = (s: string, by: string): string => s.replace("b", by);
export const everyNothing = (s: string): string => s.replaceAll("", "-");
export const everyAny = (s: string, part: string): string => s.replaceAll(part, "-");
export const splitBy = (s: string, by: string): number => s.split(by).length;
export const splitSome = (s: string): number => s.split(",", 2).length;
export const anyNumber = (s: string): boolean => Number(s) !== 1e5;
export const longNumber = (s: string): boolean => Number(s) !== 123;
export const inHex = (s: string): boolean => parseInt(s, 16) !== 10;
export const maybeHex = (s: string): boolean => parseInt(s) !== 10;
export const fraction = (s: string): boolean => parseFloat(s) !== 0.5;
export const normal = (s: string): string => s.normalize();
export const compared = (a: string, b: string): number => a.localeCompare(b);
export const encoded = (s: string): string => encodeURIComponent(s);
export const anyCode = (n: number): string => String.fromCharCode(n);
export const both = (n: number): string => String.fromCodePoint(n);
export const keyed = (s: string): number => ({ a: 1, b: 2 } as Record<string, number>)[s] ?? 0;
export const against = (s: string): boolean => (s as unknown as number) < 5;
export const times = (s: string): number => (s as unknown as number) * 2;
export const wellFormed = (s: string): boolean => s.isWellFormed();
export const hasHalf = (s: string): boolean => s.includes("\ud83d");
export const tooMany = (s: string, n: number): string => s.repeat(n);
export const entries = (s: string): number => {
  let n = 0;
  // @ts-ignore
  for (const [i] of s.entries()) n += i;
  return n;
};
export const intoIt = (s: string): string => {
  // @ts-ignore
  s[0] = "x";
  return s;
};
export const loosely = (s: string): boolean => (s as any) == 5;
export const noNumber = (s: string): boolean => isNaN(s as any);
export const firstOf = (s: string): string => {
  const [a] = s;
  return a ?? "";
};
export const hasUndefined = (s: string): boolean => "undefined".includes(s[0]!);
export const upTo = (s: string, ns: number[]): string => s.slice(0, ns[0]!);
export const letters = ([first, ...rest]: string): string => first + rest.length;
