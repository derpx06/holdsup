export type Kind = "air" | "sea" | "road";
export type User = { age: number; limit?: number };

class Refused extends Error {
  readonly code: number;
  constructor(message: string, code: number) {
    super(message);
    this.name = "Refused";
    this.code = code;
  }
}

export function cost(kind: Kind, kg: number): number {
  switch (kind) {
    case "air":
      return 10 + kg * 5;
    case "sea":
    case "road": {
      const base = kind === "sea" ? 5 : 1;
      return base + kg;
    }
  }
}
export function limitOf(user: User | null): number {
  if (user === null) return 0;
  return user.limit ?? 10;
}
export function checked(age: number): number {
  if (age < 18) throw new Refused(`too young: ${age.toFixed(0)}`, 18);
  return age;
}
export function either(a: boolean, b: boolean): boolean {
  return a !== b;
}
export function truthy(x: number | undefined): boolean {
  return !!x;
}
export function nullish(x: number | undefined): number {
  if (x == null) return -1;
  return x;
}
export function withDefault(x: number, by: number = x + 1): number {
  return by;
}
export function named(kind: Kind | ""): number {
  return kind ? 1 : 0;
}
export const double = (x: number): number => x * 2;
export function fourfold(x: number): number {
  return double(double(x));
}
export { fourfold as renamed };
export function safe(a: number | undefined, b: number | undefined): boolean {
  return Number.isSafeInteger(double(a ?? 2)) && (nullish(a) > 3 ? a : b) === (a ?? b);
}
export function chain(user: User | undefined): boolean {
  return user?.limit === undefined;
}
export function firstSet(a: number | undefined, b: number | undefined): number {
  return a || b || 7;
}
