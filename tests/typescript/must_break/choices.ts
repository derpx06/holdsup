export type User = { age: number; limit?: number; plan: "free" | "pro" };

export function limitOr(user: User): number {
  return user.limit || 10;
}
export function limitOf(user: User | undefined): number {
  return user?.limit ?? 10;
}
export function price(kind: "air" | "sea" | "road", kg: number): number {
  switch (kind) {
    case "air":
      return kg * 5;
    case "sea":
      return kg;
    default:
      return kg - 1;
  }
}
export function orNull(x: number | null): number {
  return x === null ? -1 : x;
}
export function takesDefault(x: number, by = 2): number {
  return x * by;
}
export function both(a: boolean, b: boolean): boolean {
  return a || !b;
}
export function grade(score: number): "low" | "high" {
  if (score > 50) return "high";
  return "low";
}
export function guard(x: number): number {
  if (x < 0) throw new RangeError("negative");
  return x;
}
