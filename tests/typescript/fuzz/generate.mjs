// Writes random TypeScript functions with contracts. The same seed always gives the same text.
// Every construct that `frontends/typescript/src/lower.js` accepts should turn up here.

import { stripTypeScriptTypes } from "node:module";

/** Every choice that was taken so far: which piece of code, or which text from which list. Texts with a generated name in them differ each time, and don't count. */
export const used = new Set();
const note = (x, xs) => {
  if (typeof x === "function") used.add(x.toString());
  else if (typeof x === "string" && xs?.every((y) => !/[a-z]\d|[()\s]/.test(y))) used.add(`${x} of ${xs}`);
  return x;
};

/** SplitMix32. */
export function random(seed) {
  let s = seed >>> 0;
  const next = () => {
    s = (s + 0x9e3779b9) >>> 0;
    let z = s;
    z = Math.imul(z ^ (z >>> 16), 0x85ebca6b);
    z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35);
    return (z ^ (z >>> 16)) >>> 0;
  };
  const below = (n) => next() % n;
  return { below, chance: (p) => below(1000) < p * 1000, pick: (xs) => note(xs[below(xs.length)], xs) };
}

const TYPES = {
  num: "number", bool: "boolean", big: "bigint", name: "Name", opt: "number | undefined", nul: "number | null",
  list: "number[]", pair: "[number, number]", item: "Item", items: "Item[]", maybeItem: "Item | undefined",
  grid: "number[][]", box: "Box", opts: "(number | undefined)[]", both: "number | null | undefined", maybeBox: "Box | undefined", pairs: "[number, number][]",
  shape: "Shape", shapes: "Shape[]", res: "Res", nulShape: "Shape | null", text: "string",
};
const NAMES = ["", "a", "b"];
const TEXTS = ["", "-", "7", "ab", " a-a", "-1", "Kg7"];
const LITERALS = ["0", "1", "2", "3", "7", "0.5", "0.1", "1.5", "2.5", "10", "31", "33", "100", "255", "1e3", "0x7fffffff", "2147483648", "4294967295", "9007199254740991", "1e21", "1e308", "5e-324", "1_000"];
const CONSTANTS = ["NaN", "Infinity", "Number.EPSILON", "Number.MAX_SAFE_INTEGER", "Number.MIN_VALUE", "Number.MAX_VALUE", "Number.NEGATIVE_INFINITY", "Math.PI", "LIMIT", "HALF", "NEG", "Rank.Low", "Rank.Both"];
const ARITHMETIC = ["+", "-", "*", "/", "%"];
const BITS = ["&", "|", "^", "<<", ">>", ">>>"];
/** TypeScript takes the `<<` in `a << (f<T>())` for the start of a type. */
const binary = (a, op, b) => `(${a} ${op} ${op === "<<" && /\w<\w/.test(b) ? `+${b}` : b})`;
const COMPARE = ["<", "<=", ">", ">="];

/** What every file starts with. `picky` throws for some inputs, so that skipping or reordering a call shows. */
const HEADER = `// Generated. See tests/typescript/fuzz.
export type Name = "" | "a" | "b";
export type Item = { n: number; on: boolean; tag: Name; opt?: number };
export type Box = { xs: number[]; pair: [number, number]; item: Item; back?: Item };
export type Shape = { kind: "dot" } | { kind: "disc"; n: number } | { kind: "rect"; n: number; h?: number; on: boolean } | { kind: "row"; xs: number[]; opt: number | null };
export type Few = { a?: number; b?: number; c: number };
export type Res = { ok: true; value: number } | { ok: false; error: Name; at: number };
class Refused extends Error {
  readonly code: number;
  constructor(message: string, code: number) {
    super(message);
    this.code = code;
  }
}
const mathMax = Math.max;
const mathSign = Math.sign;
const { min: mathMin } = Math;
const { abs: mathAbs } = Math;
const { floor: mathFloor } = Math;
const LIMIT = 12;
const HALF = LIMIT / 2;
const NEG = -0;
enum Rank {
  Low = 3,
  High,
  Both = Low * -High,
}
const FLAG = LIMIT > 5;
const TABLE: Record<Name, number> = Object.freeze({ "": 3, a: -0, b: 2.5 });
const RULES = { a: { by: 2, more: [1, 7] }, b: { by: -1, more: [5, 0.5] }, "": { by: 0, more: [2, 2] } } as const;
const SOME: Record<string, number> = Object.freeze({ a: 4 });
const STEPS = [1, 5, -3];
const FROZEN = Object.freeze([4, 0, 9]);
const BIG = 10n;
function picky(x: number): number {
  if (x > 40) throw new RangeError("too large");
  return x - 1;
}
function pickyList(x: number): number[] {
  if (x < -40) throw new Error(\`too small: \${x}\`);
  return [x, 1, x];
}
function maybeList(xs: number[]): number[] | undefined {
  return FLAG ? xs : undefined;
}
function pickyPair(x: number): [number, number] {
  if (x === 5) throw new Error("five");
  return [x, -x];
}
function nothing(x: number): undefined {
  if (x === 3) throw new Error("three");
  return undefined;
}
function check(x: number): void {
  if (x < -90) throw new Refused("too low", x);
  if (x > 0) return;
}
function onlyA(x: number): "a" {
  if (x === 4) throw new Error("four");
  return "a";
}
function name(x: number): Name {
  if (x > 3) return "a";
  return x < 0 ? "b" : "";
}
function whole(x: number): number {
  return Number.isInteger(x) && Math.abs(x) < 1e6 ? x : 7;
}
function say(x: string): string {
  return x;
}
function firstTwo([a = "", ...more]: string[]): string {
  return a + more.length + more.join("");
}
function same(k: Name): Name {
  return k;
}
function swapped(r: Record<"a" | "b", number>): Record<"a" | "b", number> {
  return { a: r.b, b: r.a };
}
function keep<T>(x: T): T {
  return x;
}
function lastOr<T>(xs: readonly T[], other: T): T {
  return xs.length === 0 ? keep(other) : xs[xs.length - 1];
}
function orElse<T>(x: T | undefined, other: T): T {
  if (x === undefined) return other;
  return x;
}
function isEven(x: number, i = 1): boolean {
  if (i > 3) throw new Error("four");
  return x % 2 === 0;
}
function maybe(x: number): number | undefined {
  if (x % 3 === 0) return;
  return x;
}
function orNull(x: number): number | null {
  return x > 2 ? null : x;
}
function make(n: number, on: boolean): Item {
  if (on) return { on, n, tag: "b" };
  return { tag: name(n), n, on, opt: n + 1 };
}
function shifted(x: number, by: number = x + 1): number {
  return x + by;
}
function either(x: number): number;
function either(x: number, y: number | undefined): number;
function either(x: number, y?: number): number | undefined {
  return y === undefined ? x + 1 : y > 8 ? undefined : y;
}
const total = (xs: number[]): number => {
  let t = 0;
  for (const x of xs) t += x;
  return t;
};
function deep(x: number): number | null | undefined {
  if (x % 3 === 0) return undefined;
  return x > 2 ? null : x;
}
function filled(x: number | null = 4): number {
  return x === null ? -1 : x;
}
function which(x: number | null | undefined = undefined): number {
  return x === undefined ? -1 : x === null ? -2 : x;
}
function applyTo<T, R>(f: (x: T, i: number) => R, x: T): R {
  const i = 2;
  return f(x, i);
}
function around(f: (g: () => number) => number, x: number): number {
  return f(() => x);
}
function mapAll<T, R>(xs: readonly T[], f: (x: T, i: number) => R): R[] {
  const out: R[] = [];
  xs.forEach((x, i) => {
    out.push(f(x, i));
  });
  return out;
}
function sumBy(xs: readonly any[], f?: (x: any) => number): number {
  const by = f ?? ((x: any) => x);
  return (xs || []).reduce((sum, x) => sum * 2 + by(x), 1);
}
function isSmall(x: unknown): x is number {
  return typeof x === "number" && x < 9;
}
function unexpected(x: never): never {
  throw new Error(\`unexpected \${String(x)}\`);
}
function toShape(x: number, on: boolean): Shape {
  if (x > 9) return { kind: "dot" };
  if (x < 0) return on ? { kind: "disc", n: x } : { n: x, on, kind: "rect" };
  return { kind: "row", xs: [x, 1], opt: on ? null : x };
}
function area(s: Shape): number {
  switch (s.kind) {
    case "dot":
      return 0;
    case "disc":
      return s.n * 3;
    case "rect":
      return s.on ? s.n * (s.h ?? 1) : -1;
    case "row":
      return s.xs.reduce((a, b) => a * 2 + b, s.opt ?? 7);
    default: {
      const never: never = s;
      return never;
    }
  }
}
function areaToo(s: Shape): number {
  if (s.kind === "dot") return 1;
  if (s.kind === "row") return s.xs.length;
  if ("n" in s) return s.kind === "disc" ? s.n : s.n - 1;
  return unexpected(s);
}
function grow(s: Shape, by: number): Shape {
  if (s.kind === "disc") return { ...s, n: s.n + by };
  if (s.kind === "rect") return { ...s, on: !s.on, h: by };
  return s.kind === "dot" ? { kind: "disc", n: by } : s;
}
function attempt(x: number): Res {
  if (x < 1) return { ok: false, error: name(x), at: x };
  return { ok: true, value: x };
}
function few(x: number, on: boolean): Few {
  return { c: x, ...(on ? { a: x + 1 } : {}), ...(x > 2 && { b: x * 2 }) };
}
function taken({ a = 4, b = a + 1, c }: Few): number {
  return a * 3 + b * 5 + c;
}
function one(o: { k: number; n?: number; h?: number }): number {
  return o.k + (o.n ?? 1) * 3 + (o.h ?? 2) * 5;
}
function over(f: Few | undefined, x: number): Few {
  return { a: x, c: 7, ...(f ?? {}), ...(x > 1 ? { b: x } : { a: 8 }) };
}
function quiet(f: () => void): boolean {
  return f() === undefined;
}
function passes(f: () => void): void {
  return f();
}
`;

class Writer {
  constructor(rng) {
    this.r = rng;
    this.count = 0;
  }
  fresh(prefix) {
    return prefix + this.count++;
  }
  indent(lines) {
    return lines.map((l) => "  " + l);
  }

  // Expressions. `s` holds the names in scope by type.

  /** One of `options`, each `[weight, make]`. */
  weigh(options) {
    let n = this.r.below(options.reduce((a, [w]) => a + w, 0));
    for (const [w, f] of options) {
      if ((n -= w) >= 0) continue;
      return note(f)();
    }
  }
  use(s, type) {
    const xs = s[type] ?? [];
    return xs.length ? this.r.pick(xs) : undefined;
  }
  expr(s, type, d) {
    const v = this.use(s, type);
    if (v && this.r.chance(d <= 0 ? 0.85 : 0.35)) return v;
    return this[type](s, d - 1);
  }
  num(s, d) {
    const n = (k = d) => this.expr(s, "num", k);
    const leaf = [
      [6, () => this.r.pick(LITERALS)],
      [2, () => this.r.pick(CONSTANTS)],
      [1, () => `-${this.r.pick(LITERALS)}`],
    ];
    if (d < 0) return this.weigh(leaf);
    const list = this.use(s, "list") ?? this.use(s, "own") ?? this.use(s, "peek");
    const items = this.use(s, "items");
    const pair = this.use(s, "pair");
    const item = this.use(s, "item");
    const box = this.use(s, "box");
    return this.weigh([
      ...leaf,
      [1, () => `(${n()} satisfies number)`],
      ...(box ? [[3, () => `${box}.xs[${this.index(s, `${box}.xs`, d)}]`], [5, () => `${box}.${this.r.pick(["xs.length", "pair[0]", "pair[1]", "item.n", "pair.length"])}`], [2, () => `(${box}.back?.${this.r.pick(["n", "opt"])} ?? ${n()})`]] : []),
      ...(s.grid?.length ? [[1, () => `${this.use(s, "grid")}.length`]] : []),
      [14, () => `(${n()} ${this.r.pick(ARITHMETIC)} ${n()})`],
      [8, () => binary(n(), this.r.pick(BITS), n())],
      [2, () => `(-${this.r.chance(0.5) ? `(${n()})` : n().replace(/^-/, "")})`],
      [1, () => `(+${n().replace(/^[-+]/, "")})`],
      [1, () => `(+${this.expr(s, "bool", d - 1)})`],
      [1, () => `Number(${this.expr(s, this.r.pick(["bool", "num", "opt"]), d - 1)})`],
      [1, () => `(~${n()})`],
      [3, () => this.power(s, d)],
      [2, () => `${this.said(s, d)}.length`],
      [2, () => `${this.said(s, d)}.indexOf(${this.known()})`],
      // Every item and its place count.
      [3, () => `${this.derived(s, d)}.reduce((sum, x) => sum * 2 + x, 1)`],
      [6, () => `Math.${this.r.pick(["floor", "ceil", "trunc", "round", "abs", "sqrt", "sign"])}(${n()})`],
      [2, () => (this.r.chance(0.5) ? `Math.clz32(${n()})` : `Math.imul(${n()}, ${n()})`)],
      [4, () => `Math.${this.r.pick(["min", "max"])}(${Array.from({ length: this.r.below(4) }, () => n()).join(", ")})`],
      [5, () => `(${this.expr(s, "bool", d)} ? ${n()} : ${n()})`],
      [3, () => `(${this.plain(n())} ${this.r.pick(["||", "&&"])} ${n()})`],
      [4, () => `(${this.expr(s, "opt", d)} ${this.r.pick(["??", "||"])} ${n()})`],
      [2, () => `(${this.expr(s, "nul", d)} ?? ${n()})`],
      [1, () => `(nothing(${n()}) ?? ${n()})`],
      [3, () => `(${this.expr(s, "both", d)} ?? ${n()})`],
      [1, () => `filled(${this.r.pick([() => "", () => this.expr(s, "nul", d), () => `(${this.expr(s, "bool", d)} ? undefined : ${n()})`])()})`],
      [2, () => `which(${this.r.chance(0.1) ? "" : this.expr(s, "both", d)})`],
      [3, () => `applyTo(${this.callback(s, "num", ["num", "num"], d)}, ${n()})`],
      // `around` is at work twice here, with two different `x`.
      [2, () => `around((g) => around((h) => g() * 2 + h(), ${n()}), ${n()})`],
      [2, () => `[${n()}, 0, ${n()}, ${this.expr(s, "opt", d)}].filter(Boolean).length`],
      [2, () => `[${this.expr(s, "bool", d)} && ${n()}, ${n()}, ${this.expr(s, "bool", d)} && ${this.expr(s, "opt", d)}, false].filter(Boolean).length`],
      [2, () => `swapped({ a: ${n()}, b: ${n()} })${this.r.pick([".a", ".b", `[${this.expr(s, "bool", d)} ? "a" : "b"]`])}`],
      [2, () => `sumBy(${this.many(s, d)}${this.r.chance(0.5) ? `, ${this.callback(s, "num", ["num"], d)}` : ""})`],
      ...(items ? [[1, () => `sumBy(${items}, (x) => x.n)`], [2, () => `[...${items}].sort((a, b) => ${this.r.pick(["a.n - b.n", "Number(a.on) - Number(b.on)", "(a.on ? 1 : 0) - (b.on ? 1 : 0) || b.n - a.n"])}).reduce((sum, x) => sum * 2 + x.n, 1)`.replace(/Number\((\w\.on)\)/g, "($1 ? 1 : 0)")]] : []),
      [1, () => `((${this.expr(s, "opt", d)} as number) + 1)`],
      [2, () => `Math.${this.r.pick(["min", "max"])}(...${this.several(s, d)}, ${n()})`],
      [2, () => `{ ...${this.expr(s, "item", d)}, ${this.r.pick(["n", "opt"])}: ${n()} }.n`.replace(/^(.*)\.n$/, "($1).n")],
      ...(s.grid?.length ? [[2, () => `(${this.use(s, "grid")}[${this.r.below(3)}]![${this.r.below(3)}] ?? ${n()})`]] : []),
      ...(items ? [[1, () => `${items}[${this.r.below(3)}]!.n`]] : []),
      ...(s.maybeBox?.length ? [[13, () => `(${this.use(s, "maybeBox")}?.${this.r.pick(["item.n", "item.opt", "xs.length", "pair[1]", `xs[${this.r.below(4)}]`, "back?.n", "back?.opt", `xs.map(${this.callback(s, "num", ["num", "num"], d)}).length`, `xs.reduce((a, b) => a * 2 + b, 1)`])} ?? ${n()})`], [2, () => `${this.use(s, "maybeBox")}!.item.n`]] : []),
      [3, () => `${this.r.pick(["picky", "shifted"])}(${n()})`],
      [3, () => `taken(${this.few(s, d)})`],
      [3, () => `({ n: ${n()}, ...${this.r.pick([() => `(${this.condition(s, d)} ? { n: ${n()} } : {})`, () => `(${this.condition(s, d)} && { n: ${n()} })`, () => `((${this.condition(s, d)} ? ${this.expr(s, "item", d - 1)} : undefined) ?? {})`, () => `(${this.condition(s, d)} ? keep<Item | undefined>(${this.expr(s, "maybeItem", d - 1)}) : {})`])()} }).n`],
      [2, () => `one({ k: 1, ...(${this.condition(s, d)} ? { n: ${n()} } : { h: ${n()} }) })`],
      [2, () => `TABLE[${this.expr(s, "name", d)}]`],
      [2, () => `RULES[same(${this.expr(s, "name", d)})].${this.r.pick(["by", "more[0]", "more[1]", "more.length"])}`],
      [1, () => `(SOME[${this.expr(s, "name", d)}] ?? ${n()})`],
      [1, () => `(${this.r.pick(["STEPS", "FROZEN"])}[${this.r.below(4)}] ?? ${n()})`],
      [1, () => `${this.r.pick(["STEPS", "FROZEN"])}.${this.r.pick(["length", "indexOf(5)", "reduce((a, b) => a * 2 + b, 1)", "map((x) => x + 1).length"])}`],
      [2, () => `${this.r.pick(["area", "areaToo"])}(${this.expr(s, "shape", d)})`],
      [1, () => `${this.expr(s, "shapes", d)}.reduce((sum, s) => sum * 2 + ${this.r.pick(["area(s)", '(s.kind === "disc" ? s.n : 1)', '("xs" in s ? s.xs.length : 0)'])}, 1)`],
      ...(s.shape?.length ? [[8, () => this.shapeNum(s, this.use(s, "shape"), n)]] : []),
      ...(s.nulShape?.length ? [[3, () => ((v) => `(${v} === null ? ${n()} : ${this.r.pick([`area(${v})`, `${v}.kind === "disc" ? ${v}.n : 2`])})`)(this.use(s, "nulShape"))]] : []),
      ...(s.res?.length ? [[4, () => ((v) => this.r.pick([`(${v}.ok ? ${v}.value : ${v}.at)`, `(!${v}.ok ? ${n()} : ${v}.value)`, `(${v}.ok === false && ${v}.error === "a" ? ${v}.at : 1)`]))(this.use(s, "res"))]] : []),
      ...(s.loose?.length ? [[7, () => ((v) => `(${v}.a ?? ${v}.b ?? ${n()})`)(this.use(s, "loose"))]] : []),
      [1, () => `shifted(${n()}, ${n()})`],
      [1, () => `either(${n()})`],
      [1, () => `keep(${this.plain(n())})`],
      [1, () => `lastOr<number>(${this.expr(s, "list", d)}, ${n()})`],
      [1, () => `orElse<number>(${this.expr(s, "opt", d)}, ${n()})`],
      [1, () => `(lastOr<number | undefined>(${this.expr(s, "opts", d)}, ${this.expr(s, "opt", d)}) ?? ${n()})`],
      [1, () => `(either(${n()}, ${this.expr(s, "opt", d)}) ?? 1)`],
      [1, () => `total(${this.expr(s, "list", d)})`],
      [1, () => `pickyList(${n()}).length`],
      [3, () => `${this.many(s, d)}.reduce(${this.callback(s, "num", ["num", "num", "num"], d)}${this.r.chance(0.9) ? `, ${n()}` : ""})`],
      [2, () => `${this.many(s, d)}.indexOf(${this.wanted(s, d)})`],
      [2, () => `(${this.many(s, d)}.find(${this.callback(s, "bool", ["num", "num", "list"], d)}) ?? ${n()})`],
      [1, () => `${this.many(s, d)}.findIndex(${this.callback(s, "bool", ["num", "num", "list"], d)})`],
      [2, () => `(${this.many(s, d)}.at(${this.r.chance(0.6) ? `-${1 + this.r.below(3)}` : n()}) ?? ${n()})`],
      [1, () => `(${this.expr(s, "opts", d)}.${this.r.chance(0.5) ? "at(-1)" : "find((x) => x)"} ?? ${n()})`],
      [1, () => `[${n()}, NaN, -0].indexOf(${this.wanted(s, d)})`],
      [1, () => `${this.expr(s, "opts", d)}.indexOf(${this.expr(s, "opt", d)})`],
      ...(items ? [[1, () => `${items}.reduce((sum, { n, opt }) => sum + n * (opt ?? ${n()}), ${n()})`], [1, () => `${items}.filter(${this.callback(s, "bool", ["item", "num"], d)}).length`], [2, () => `(${items}.${this.r.chance(0.5) ? `find(${this.callback(s, "bool", ["item", "num"], d)})` : `at(${n()})`}?.${this.r.pick(["n", "opt"])} ?? ${n()})`]] : []),
      ...(s.fn?.length ? [[4, () => `${this.use(s, "fn")}(${n()}${this.r.chance(0.3) ? `, ${n()}` : ""})`]] : []),
      [1, () => `pickyPair(${n()}).length`],
      [1, () => `pickyPair(${n()})[${this.r.below(2)}]`],
      [1, () => `make(${n()}, ${this.expr(s, "bool", d)}).n`],
      ...(list ? [[6, () => `${list}[${this.index(s, list, d)}]`], [3, () => `${list}.length`], [1, () => `(${list}[${n()}] ?? ${n()})`], [1, () => `${list}[${n()}]!`]] : []),
      ...(items ? [[2, () => `${items}.length`]] : []),
      ...(pair ? [[3, () => `${pair}[${this.r.below(2)}]`], [4, () => `(${pair}[Math.abs(Math.trunc(${n()})) % 3] ?? ${n()})`], [3, () => `${pair}.length`]] : []),
      ...(s.pairs?.length ? [[3, () => `(${this.use(s, "pairs")}[${this.r.below(3)}]?.[${this.r.below(2)}] ?? ${n()})`], [2, () => `${this.expr(s, "pairs", d)}.reduce((sum, [a, b]) => sum * 2 + a - b, 1)`], [1, () => `${this.use(s, "pairs")}.length`]] : []),
      ...(item ? [[3, () => `(({ opt: ${n()}, ...${item} }).opt ?? ${n()})`], [3, () => `${item}.n`], [2, () => `(${item}.opt ?? ${n()})`]] : []),
      ...(s.maybeItem?.length ? [[3, () => `(${this.use(s, "maybeItem")}?.${this.r.pick(["n", "opt"])} ?? ${n()})`]] : []),
    ]);
  }
  /** A part of a union, where TypeScript can tell which one it is. */
  shapeNum(s, v, n) {
    return this.r.pick([
      () => `(${v}.kind === "disc" ? ${v}.n : ${n()})`,
      () => `("n" in ${v} ? ${v}.n : ${n()})`,
      () => `(${v}.kind !== "row" ? ${n()} : (${v}.opt ?? ${v}.xs.length))`,
      () => `(${v}.kind === "rect" && ${v}.on ? (${v}.h ?? 1) : ${n()})`,
      () => `(${v}.kind === "dot" || ${v}.kind === "row" ? ${n()} : ${v}.n)`,
      () => `{ n: ${n()}, ...${v} }.n`.replace(/^(.*)\.n$/, "($1).n"),
      () => `({ ...${v}, n: ${n()} }).n`,
    ])();
  }
  shape(s, d) {
    const n = () => this.expr(s, "num", d);
    return this.weigh([
      [2, () => `keep<Shape>({ kind: "dot" })`],
      [3, () => `keep<Shape>({ kind: "disc", n: ${n()} })`],
      [2, () => `keep<Shape>({ on: ${this.expr(s, "bool", d)}, n: ${n()}, kind: "rect"${this.r.chance(0.5) ? `, h: ${n()}` : ""} })`],
      [2, () => `keep<Shape>({ kind: "row", xs: ${this.expr(s, "list", d - 1)}, opt: ${this.expr(s, "nul", d - 1)} })`],
      [3, () => `toShape(${n()}, ${this.expr(s, "bool", d)})`],
      ...(d < 0 ? [] : [
        [3, () => `grow(${this.expr(s, "shape", d - 1)}, ${n()})`],
        [3, () => `keep<Shape>(${this.expr(s, "bool", d)} ? { kind: "disc", n: ${n()} } : ${this.r.pick(['{ kind: "dot" }', "toShape(1, FLAG)", `{ kind: "rect", n: ${n()}, on: FLAG }`])})`],
      ]),
    ]);
  }
  shapes(s, d) {
    if (this.r.chance(0.3)) return `keep<Shape[]>(${this.many(s, d)}.map((x) => (x ${this.r.pick(COMPARE)} ${this.expr(s, "num", d - 1)} ? { kind: "disc", n: x } : ${this.r.pick(['{ kind: "dot" }', '{ kind: "rect", n: 2, on: x > 1 }', '{ kind: "rect", n: x, h: 1, on: FLAG }'])})))`;
    return `[${Array.from({ length: 1 + this.r.below(2) }, () => this.expr(s, "shape", d - 1)).join(", ")}]`;
  }
  nulShape(s, d) {
    return `(${this.expr(s, "bool", d)} ? null : ${this.expr(s, "shape", d - 1)})`;
  }
  res(s, d) {
    return `attempt(${this.expr(s, "num", d)})`;
  }
  /** Only where JavaScript says exactly what the result is. */
  power(s, d) {
    const n = this.expr(s, "num", d);
    const special = this.r.pick(["0", "-0", "NaN", "Infinity", "-Infinity"]);
    if (this.r.chance(0.3)) return this.r.pick([() => `(whole(${n}) ** 2)`, () => `Math.pow(whole(${n}), 2)`])();
    if (this.r.chance(0.3)) return `Math.pow(${this.r.pick(["-0", "-Infinity"])}, ${this.r.pick(["-3", "-2", "-1.5", "1", "2", "2.5", "3"])})`;
    // esbuild writes `Rank.Both ** 2` as `-12 ** 2`, which no engine takes.
    return this.r.pick([`((${n.replace(/^\(*Rank\.Both\)*$/, "$& + 0")}) ** ${special})`, `Math.pow(${n}, ${special})`, `((${special}) ** ${n.replace(/^-(.*)/, "(-$1)")})`, `Math.pow(${special}, ${n})`]);
  }
  /** The operand is never a plain name, because TypeScript would then draw conclusions about it. */
  kind(s, d) {
    const [value, ...names] = this.r.pick([
      () => [`(${this.expr(s, "num", d)} + 1)`, "number"], () => [`!${this.expr(s, "bool", d)}`, "boolean"], () => [`(${this.expr(s, "big", d)} + 1n)`, "bigint"],
      () => [`maybe(${this.expr(s, "num", d)})`, "number", "undefined"], () => [`orNull(${this.expr(s, "num", d)})`, "number", "object"], () => [`orNull(${this.expr(s, "num", d)})`, "undefined", "object"],
      () => [`deep(${this.expr(s, "num", d)})`, "number", "undefined", "object"], () => [`deep(${this.expr(s, "num", d)})`, "number", "undefined", "object"], () => [`deep(${this.expr(s, "num", d)})`, "number", "undefined", "object"], () => [`same(${this.expr(s, "name", d)})`, "string"], () => [this.said(s, d), "string"], () => [`pickyList(${this.expr(s, "num", d)})`, "object"], () => [`make(${this.expr(s, "num", d)}, ${this.expr(s, "bool", d)}).opt`, "number", "undefined"], () => [`nothing(${this.expr(s, "num", d)})`, "undefined"],
    ])();
    return `(typeof ${value} ${this.r.pick(["===", "!=="])} "${this.r.chance(0.8) ? this.r.pick(names) : this.r.pick(["number", "object", "string", "undefined"])}")`;
  }
  /** Something to look for in an array. */
  wanted(s, d) {
    return this.r.pick([() => this.expr(s, "num", d - 1), () => "NaN", () => "0", () => "(0 / 0)"])();
  }
  /** An array to call a method on. */
  many(s, d) {
    const own = this.use(s, "own") ?? this.use(s, "peek");
    return own && this.r.chance(0.3) ? own : this.expr(s, "list", d - 1);
  }
  /** An array or a pair, for the places that take both. */
  several(s, d) {
    return this.r.chance(0.3) ? this.expr(s, "pair", d - 1) : this.many(s, d);
  }
  /** What a function inside this one can see. It can read what is around it, but not change it. */
  inside(s, params, d) {
    const inner = this.inner(s);
    Object.assign(inner, { set: [], loop: false, own: [], ownItem: [], peek: [...(s.peek ?? []), ...(s.own ?? [])] });
    const names = params.map((t) => {
      const v = this.fresh("p");
      this.add(inner, t, v, ["num", "bool"].includes(t));
      return v;
    });
    return { inner, names };
  }
  /** `returns` is what it gives, or "test" for anything that can be true or false. */
  callback(s, returns, params, d) {
    if (returns === "num" && s.fn?.length && this.r.chance(0.2)) return this.use(s, "fn");
    if (this.r.chance(0.1) && params[0] === "num" && returns === "bool") return this.r.pick(["Boolean", "Number.isInteger", "isNaN"]);
    if (this.r.chance(0.1) && params[0] === "num" && returns === "num") return `Math.${this.r.pick(["abs", "floor", "sign"])}`;
    if (this.r.chance(0.1) && params[0] === "num") return returns === "num" ? this.r.pick(["picky", "shifted", "either"]) : "isEven";
    const { inner, names } = this.inside(s, params.slice(0, this.r.chance(0.5) ? 1 : 1 + this.r.below(params.length)), d);
    if (this.r.chance(0.7)) return `(${names.join(", ")}) => ${this.expr(inner, returns, Math.max(d, 1) - 1)}`;
    inner.returns = returns;
    const body = this.block(inner, 0, 1 + this.r.below(2)).join(" ");
    return `(${names.join(", ")}) => { ${body} return ${this.expr(inner, returns, 1)}; }`;
  }
  index(s, list, d) {
    return this.weigh([[3, () => String(this.r.below(4))], [2, () => `${list}.length - 1`], [1, () => `${list}.length`], [2, () => this.expr(s, "num", d - 1)], [1, () => "-1"], [1, () => "0.5"]]);
  }
  /** TypeScript objects to a literal where the answer is clear from the text, as in `1 === 2` or `!0`. */
  plain(text) {
    if (/^-?\d\w*n$/.test(text)) return `(${text} + BIG)`;
    if (["BIG", "FLAG"].includes(text)) return text;
    if (/^".*"$/.test(text)) return `same(${text})`;
    return /^-?[\w.]+$/.test(text) && !/^[a-z]/.test(text) ? `(${text} + 0)` : text;
  }
  bool(s, d) {
    if (d < 0) return this.r.pick(["true", "false", "FLAG"]);
    const n = () => this.plain(this.expr(s, "num", d));
    const b = () => this.expr(s, "bool", d);
    const big = () => this.plain(this.expr(s, "big", d));
    const eq = this.r.pick(["===", "!=="]);
    return this.weigh([
      [10, () => `(${n()} ${this.r.pick(COMPARE)} ${n()})`],
      [6, () => `(${n()} ${eq} ${n()})`],
      [4, () => `(${b()} ${this.r.pick(["&&", "||"])} ${b()})`],
      [3, () => `(!${this.truthy(s, d)})`],
      [2, () => `(!!${this.truthy(s, d)})`],
      [3, () => `Number.${this.r.pick(["isNaN", "isFinite", "isInteger", "isSafeInteger"])}(${n()})`],
      [1, () => `${this.r.pick(["isNaN", "isFinite"])}(${n()})`],
      [2, () => `Object.is(${n()}, ${n()})`],
      [2, () => `Object.is(${this.power(s, d)}, ${this.r.pick(["0", "-0", "-Infinity", "Infinity"])})`],
      [8, () => this.kind(s, d)],
      [1, () => `keep<boolean>(${b()})`],
      // A variable would be narrowed to the text, and then TypeScript objects to the next comparison.
      [3, () => `(say(${this.expr(s, "text", d - 1)}) ${this.r.pick(["===", "!==", "==", "!="])} ${this.r.pick([() => this.known(), () => this.said(s, d)])()})`],
      [2, () => `${this.said(s, d)}.${this.r.pick(["startsWith", "endsWith"])}(${this.r.pick([() => this.known(), () => this.expr(s, "text", d)])()})`],
      [1, () => `${this.said(s, d)}.includes(${this.known()})`],
      [1, () => `["7", "ab"].includes(${this.said(s, d)})`],
      [1, () => `(keep<Name>(${this.expr(s, "name", d)}) ${eq} "a")`],
      [3, () => `${this.many(s, d)}.${this.r.pick(["every", "some"])}(${this.callback(s, "bool", ["num", "num", "list"], d)})`],
      [1, () => `${this.many(s, d)}.${this.r.pick(["every", "some"])}(${this.callback(s, "num", ["num", "num"], d)})`],
      [2, () => `${this.many(s, d)}.includes(${this.wanted(s, d)})`],
      [1, () => `[${n()}, NaN, -0].includes(${this.wanted(s, d)})`],
      [2, () => `${this.expr(s, "opts", d)}.includes(${this.expr(s, "opt", d)})`],
      [1, () => `["", "b"].includes(same(${this.expr(s, "name", d)}))`],
      [3, () => `(${big()} ${this.r.pick(COMPARE)} ${big()})`],
      [1, () => `(${big()} ${eq} ${big()})`],
      [3, () => `(same(${this.expr(s, "name", d)}) ${eq} ${JSON.stringify(this.r.pick(NAMES))})`],
      [1, () => `(same(${this.expr(s, "name", d)}) ${eq} same(${this.expr(s, "name", d)}))`],
      [1, () => `(onlyA(${n()}) ${eq} "a")`],
      [2, () => `("${this.r.pick(["a", "b"])}" in { c: 1, ...(${this.condition(s, d)} && { a: ${n()} }) })`],
      [1, () => `("${this.r.pick(["a", "b"])}" in few(${n()}, ${b()}))`],
      [3, () => `(${this.expr(s, "opt", d)} ${this.r.pick(["===", "!==", "==", "!="])} undefined)`],
      [2, () => `(${this.expr(s, "nul", d)} ${this.r.pick(["===", "!=="])} null)`],
      [2, () => `(${this.expr(s, "opt", d)} ${eq} ${this.expr(s, "opt", d)})`],
      [1, () => `(${this.expr(s, "opt", d)} ${eq} ${n()})`],
      [3, () => `(${this.expr(s, "both", d)} ${this.r.pick(["===", "!==", "==", "!="])} ${this.r.pick(["undefined", "null"])})`],
      [2, () => `(${this.expr(s, "both", d)} ${this.r.pick(["===", "!==", "==", "!="])} ${this.expr(s, this.r.pick(["both", "opt", "nul", "num"]), d)})`],
      [1, () => `isSmall(${this.expr(s, this.r.pick(["num", "opt", "nul", "both"]), d)})`],
      [2, () => `quiet(() => ${this.r.pick([n, () => `nothing(${n()})`, () => `passes(() => ${n()})`])()})`],
      [2, () => `(${n()} ${this.r.pick(["===", "!==", "==", "!="])} ${this.r.pick(["undefined", "null"])})`],
      ...(s.item?.length ? [[2, () => `${this.use(s, "item")}.on`], [4, () => `("opt" in ${this.use(s, "item")})`]] : []),
      ...(s.shape?.length ? [[3, () => `(${this.use(s, "shape")}.kind ${eq} ${this.r.pick(['"disc"', '"row"', '"rect"'])})`], [2, () => `("${this.r.pick(["n", "xs", "on"])}" in ${this.use(s, "shape")})`]] : []),
      ...(s.res?.length ? [[2, () => `${this.use(s, "res")}.ok`]] : []),
    ]);
  }
  /** A choice that TypeScript doesn't make by itself. */
  condition(s, d) {
    return `(${this.plain(this.expr(s, "num", d - 1))} ${this.r.pick(COMPARE)} ${this.plain(this.expr(s, "num", d - 1))})`;
  }
  few(s, d) {
    const n = () => this.expr(s, "num", d - 1);
    return this.r.pick([
      () => `few(${n()}, ${this.expr(s, "bool", d - 1)})`,
      () => `{ c: ${n()}, ...(${this.condition(s, d)} && { a: ${n()} }) }`,
      () => `{ c: ${n()}, ...(${this.condition(s, d)} ? { a: ${n()} } : { b: ${n()} }) }`,
      () => `over(${this.condition(s, d)} ? undefined : few(${n()}, FLAG), ${n()})`,
    ])();
  }
  /** Something that is only used as a condition. */
  truthy(s, d) {
    const type = this.r.pick(["num", "bool", "bool", "big", "opt", "nul", "both", "name", "list", "item", "text"]);
    return ["list", "item", "text"].includes(type) ? { text: this.said(s, d), list: `pickyList(${this.expr(s, "num", d)})`, item: `make(${this.expr(s, "num", d)}, FLAG)` }[type] : `(${this.plain(this.expr(s, type, d))})`;
  }
  big(s, d) {
    const leaf = () => this.r.pick(["0n", "1n", "2n", "7n", "1_000n", "0xffn", "12345678901234567890n", "BIG"]);
    if (d < 0) return leaf();
    const b = () => this.expr(s, "big", d);
    return this.weigh([[2, leaf], [8, () => `(${b()} ${this.r.pick(ARITHMETIC)} ${b()})`], [2, () => `(-(${b()}))`], [1, () => `((${b()}) ** ${this.r.below(3)}n)`], [2, () => `(${this.expr(s, "bool", d)} ? ${b()} : ${b()})`]]);
  }
  known() {
    return JSON.stringify(this.r.pick(TEXTS));
  }
  /** A text that TypeScript knows nothing about, so that it doesn't object to a comparison. */
  said(s, d) {
    const v = this.use(s, "text");
    return v && this.r.chance(0.5) ? v : `say(${this.expr(s, "text", d - 1)})`;
  }
  text(s, d) {
    const t = () => this.expr(s, "text", d);
    // Mostly a number that is written out with all of its digits.
    const w = () => (this.r.chance(0.95) ? `whole(${this.expr(s, "num", d)})` : `(${this.expr(s, "num", d)})`);
    const part = () => `\${${this.r.pick([w, w, t, () => this.expr(s, "bool", d), () => `maybe(${w()})`, () => `orNull(${w()})`, () => this.expr(s, "name", d), () => `(${this.expr(s, "big", d)} % 1000n)`])()}}`;
    if (d < 0) return this.r.pick([() => this.known(), () => `String(${w()})`, () => `\`\${${w()}}%\``])();
    const place = () => this.r.pick(["0", "1", "2", "-1", "-2", "1.5", "-0.5", "9", "NaN", "Infinity"]);
    return this.weigh([
      [1, () => this.known()],
      [8, () => `\`${this.r.pick(["", "", "#", "a "])}${part()}${this.r.pick(["", "%", " / "])}${this.r.chance(0.6) ? part() : ""}${this.r.pick(["", "", "é", "."])}\``],
      [2, () => `("${this.r.pick(["", "x"])}" + ${w()})`],
      [2, () => `(${w()} + ${t()})`],
      [2, () => `(${t()} + ${t()})`],
      [2, () => `String(${this.r.pick([w, t, () => this.expr(s, "bool", d), () => `maybe(${w()})`])()})`],
      [2, () => `${w()}.toString()`],
      [1, () => `(${this.expr(s, "big", d)} % 1000n).toString()`],
      [1, () => `${w()}.toFixed(${this.r.pick(["", "0", "2"])})`],
      [4, () => `${this.said(s, d)}.${this.r.pick(["padStart", "padEnd"])}(${this.r.pick([() => "2", () => "5", () => "7.9", () => "-1", () => `(${w()} % 9)`])()}${this.r.pick(["", ', "0"', ', "ab"', ', ""', ", String(LIMIT)"])})`],
      [4, () => `${this.said(s, d)}.slice(${this.r.pick([() => "", place, () => `${place()}, ${place()}`, () => `${w()} % 5`])()})`],
      [2, () => `${this.r.pick([() => '"ab"', () => '""', () => this.said(s, d)])()}.repeat(Math.abs(${w()}) % 4)`],
      [2, () => `${this.said(s, d)}.charAt(${this.r.pick([place, () => `${w()} % 5`])()})`],
      [2, () => `(${this.said(s, d)}[${this.r.pick(["0", "1", "-1", "0.5", "9"])}] ?? ${t()})`],
      [1, () => `${this.said(s, d)}.concat(${t()}, String(${w()}))`],
      [2, () => `(${this.expr(s, "bool", d)} ? ${t()} : ${t()})`],
      [2, () => `(${this.said(s, d)} || ${this.known()})`],
      [2, () => `[${this.r.pick([() => `${w()}, 1, ${w()}`, () => `${t()}, ${t()}`, () => `maybe(${w()}), 2`])()}].join(${this.r.pick(["", '""', '"-"', '", "'])})`],
      [2, () => `[${t()}, ${this.expr(s, "bool", d)} && ${t()}, ${this.expr(s, "bool", d)} ? ${t()} : ${this.r.pick(["null", "false", "undefined"])}${this.r.pick(["", ", false", `, ${this.expr(s, "bool", d)} && ${this.expr(s, "bool", d)} && ${t()}`])}].filter(Boolean).join(${this.r.pick(['" "', '""', '"-"'])})`],
      [1, () => `pickyList(${w()}).map(${this.r.pick(["String", '(x) => String(x).padStart(2, "0")', "(x) => x + 1"])}).join(${this.r.pick(['"-"', '", "'])})`],
      [1, () => `[1, ${w()}].reduce((all, x) => all + x, ${this.known()})`],
      [1, () => `firstTwo([${this.r.pick(["", t(), `${t()}, ${t()}, ${t()}`])}])`],
      [2, () => `${JSON.stringify(this.r.pick(TEXTS))}.${this.r.pick(["trim()", "toUpperCase()", "toLowerCase()", 'replace("a", "$&b")', 'replaceAll("a", "")', "substring(2, 0)", "repeat(2)", "charAt(1)", "trimStart()"])}`],
    ]);
  }
  name(s, d) {
    if (d < 0) return JSON.stringify(this.r.pick(NAMES));
    return this.weigh([
      [3, () => `name(${this.expr(s, "num", d)})`],
      [1, () => `onlyA(${this.expr(s, "num", d)})`],
      [2, () => `(${this.expr(s, "bool", d)} ? ${this.expr(s, "name", d)} : ${this.expr(s, "name", d)})`],
      [1, () => `(${this.plain(this.expr(s, "name", d))} || "b")`],
    ]);
  }
  opt(s, d) {
    if (d < 0) return `maybe(${this.expr(s, "num", d)})`;
    const list = this.use(s, "list") ?? this.use(s, "own");
    return this.weigh([
      [3, () => `maybe(${this.expr(s, "num", d)})`],
      [1, () => `nothing(${this.expr(s, "num", d)})`],
      [1, () => `(${this.expr(s, "bool", d)} ? undefined : ${this.expr(s, "num", d)})`],
      ...(s.item?.length ? [[2, () => `${this.use(s, "item")}.opt`]] : []),
      ...(s.maybeItem?.length ? [[2, () => `${this.use(s, "maybeItem")}?.n`]] : []),
      ...(list ? [[2, () => `${list}[${this.index(s, list, d)}]`]] : []),
    ]);
  }
  nul(s, d) {
    return this.weigh([[3, () => `orNull(${this.expr(s, "num", d)})`], [1, () => `(${this.expr(s, "bool", d)} ? null : ${this.expr(s, "num", d)})`]]);
  }
  both(s, d) {
    const leaf = () => `deep(${this.expr(s, "num", d)})`;
    if (d < 0) return leaf();
    return this.weigh([[3, leaf], [1, () => `(${this.expr(s, "bool", d)} ? null : ${this.expr(s, "opt", d)})`], [1, () => `[${this.expr(s, "nul", d)}, null, ${this.expr(s, "num", d)}][${this.r.below(4)}]`]]);
  }
  list(s, d) {
    if (this.r.chance(0.2)) return `pickyList(${this.expr(s, "num", d)})`;
    if (d > 0 && this.r.chance(0.4)) return this.derived(s, d);
    return this.listLiteral(s, d, 1);
  }
  /** A new array made from another one. */
  derived(s, d) {
    const ends = () => [this.expr(s, "num", d - 1), this.expr(s, "opt", d - 1), "-1", "-2", "1", "undefined", "NaN", "1.5", "-Infinity"][this.r.below(9)];
    return this.weigh([
      [4, () => `${this.many(s, d)}.map(${this.callback(s, "num", ["num", "num", "list"], d - 1)})`],
      [4, () => `${this.many(s, d)}.filter(${this.callback(s, "bool", ["num", "num", "list"], d - 1)})`],
      [4, () => `${this.many(s, d)}.slice(${this.r.pick([() => "", () => ends(), () => `${ends()}, ${ends()}`])()})`],
      [3, () => `[${Array.from({ length: 1 + this.r.below(3) }, () => (this.r.chance(0.5) ? `...${this.several(s, d)}` : this.expr(s, "num", d - 1))).join(", ")}, ...${this.several(s, d)}]`],
      [1, () => `${this.many(s, d)}.concat()`],
      [2, () => `${this.many(s, d)}.concat(${Array.from({ length: this.r.below(3) }, () => this.expr(s, this.r.pick(["num", "list", "pair"]), d - 1)).join(", ")})`],
      [2, () => `Array.from(${this.expr(s, "list", d - 1)}${this.r.chance(0.7) ? `, ${this.callback(s, "num", ["num", "num"], d - 1)}` : ""})`],
      [2, () => `Array.from({ length: ${this.r.pick(["3", "2.7", "-1", "NaN", "0.5", `Math.abs(${this.expr(s, "num", d - 1)}) % 4`, `${this.expr(s, "num", d - 1)} % 4`])} }, (_, i) => ${this.r.pick(["i", "i * i - 1", `i + ${this.expr(s, "num", d - 1)}`])})`],
      [3, () => `new Array(${this.r.pick(["0", "3", "1.5", "-1", `Math.abs(${this.expr(s, "num", d - 1)}) % 4`, `Math.floor(${this.expr(s, "num", d - 1)} % 4)`])}).fill(${this.r.pick(LITERALS)})`],
      [7, () => `[...${this.many(s, d)}].sort(${this.order(s, d)})`],
      [1, () => `${this.many(s, d)}.${this.r.pick(["slice()", "filter((x) => x > 0)"])}.sort(${this.order(s, d)})`],
      [1, () => `${this.many(s, d)}.toSorted(${this.order(s, d)})`],
      [1, () => `[...${this.many(s, d)}].reverse()`],
      [1, () => `${this.many(s, d)}.toReversed()`],
      [1, () => `[...${this.r.pick(["STEPS", "FROZEN"])}, ${this.expr(s, "num", d - 1)}]`],
      [2, () => `mapAll(${this.expr(s, "list", d - 1)}, ${this.callback(s, "num", ["num", "num"], d - 1)})`],
      [1, () => `${this.expr(s, "opts", d - 1)}.map((x) => x ?? ${this.expr(s, "num", d - 1)})`],
    ]);
  }
  /** What to sort by. The last few contradict themselves for some items. */
  order(s, d) {
    return this.r.pick(["(a, b) => a - b", "(a, b) => b - a", "(a, b) => (a < b ? -1 : a > b ? 1 : 0)", "(a, b) => Math.abs(a) - Math.abs(b)", "(a, b) => Math.floor(a / 10) - Math.floor(b / 10) || b - a", "(a, b) => (a < b ? -1 : 1)", "(a, b) => (Math.abs(a - b) < 2 ? 0 : a - b)", `(a) => ${this.expr(s, "num", 0)}`]);
  }
  opts(s, d) {
    return `[${Array.from({ length: 1 + this.r.below(3) }, () => this.expr(s, this.r.pick(["num", "opt"]), d - 1)).join(", ")}, undefined]`;
  }
  listLiteral(s, d, least) {
    return `[${Array.from({ length: least + this.r.below(4) }, () => this.expr(s, "num", d - 1)).join(", ")}]`;
  }
  pair(s, d) {
    if (d > 0 && this.r.chance(0.2)) return this.r.chance(0.7) ? `[...${this.expr(s, "pair", d - 1)}]` : `[...([${this.expr(s, "num", d - 1)}] as [number]), ${this.expr(s, "num", d - 1)}]`;
    return this.r.chance(0.3) ? `pickyPair(${this.expr(s, "num", d)})` : `[${this.expr(s, "num", d)}, ${this.expr(s, "num", d)}]`;
  }
  pairs(s, d) {
    const some = () => `[${Array.from({ length: 1 + this.r.below(3) }, () => this.expr(s, "pair", d - 1)).join(", ")}]`;
    const known = this.use(s, "pairs");
    if (!known || d < 0) return some();
    return this.weigh([
      [5, some],
      [6, () => `${known}.concat(${this.expr(s, "pairs", d - 1)})`],
      // TypeScript believes that this adds a pair, but it adds two numbers.
      [6, () => `${known}.concat(${this.expr(s, "pair", d - 1)})`],
      [6, () => `[...${known}, ${this.expr(s, "pair", d - 1)}]`],
      [10, () => `${known}.filter(([a, b]) => a ${this.r.pick(COMPARE)} b)`],
    ]);
  }
  item(s, d) {
    if (this.r.chance(0.3)) return `make(${this.expr(s, "num", d)}, ${this.expr(s, "bool", d)})`;
    return this.itemLiteral(s, d);
  }
  itemLiteral(s, d) {
    const fields = [`n: ${this.expr(s, "num", d)}`, `on: ${this.expr(s, "bool", d)}`, `tag: ${this.expr(s, "name", d)}`];
    if (this.r.chance(0.5)) fields.push(`opt: ${this.expr(s, "num", d)}`);
    if (this.r.chance(0.5)) fields.reverse();
    return `{ ${fields.join(", ")} }`;
  }
  items(s, d) {
    return `[${Array.from({ length: 1 + this.r.below(2) }, () => this.expr(s, "item", d - 1)).join(", ")}]`;
  }
  maybeBox(s, d) {
    return this.expr(s, "box", d);
  }
  maybeItem(s, d) {
    return this.expr(s, "item", d);
  }
  grid(s, d) {
    return `[${Array.from({ length: 1 + this.r.below(2) }, () => this.expr(s, "list", d - 1)).join(", ")}]`;
  }
  box(s, d) {
    return `{ xs: ${this.expr(s, "list", d - 1)}, item: ${this.expr(s, "item", d - 1)}, pair: ${this.expr(s, "pair", d - 1)}${this.r.chance(0.5) ? `, back: make(${this.expr(s, "num", d)}, FLAG)` : ""} }`;
  }

  // Statements. `set` in a scope lists the variables that may be assigned.

  inner(s) {
    return Object.fromEntries(Object.entries(s).map(([k, v]) => [k, Array.isArray(v) ? [...v] : v]));
  }
  add(s, type, name, assignable) {
    (s[type] ??= []).push(name);
    if (assignable) s.set.push([type, name]);
  }
  block(s, d, n) {
    const inner = this.inner(s);
    return this.indent(Array.from({ length: n ?? 1 + this.r.below(3) }, () => this.statement(inner, d)).flat());
  }
  statement(s, d) {
    const n = (k = 2) => this.expr(s, "num", k);
    const flat = [
      [8, () => this.declare(s)],
      [10, () => this.assign(s)],
      [8, () => this.change(s)],
      [1, () => [`${this.r.pick(["picky", "maybe", "nothing", "make", "check", "check"])}(${n()}${""});`.replace(/^make\((.*)\);$/, "make($1, FLAG);")]],
      [1, () => this.late(s)],
      [1, () => this.helper(s)],
      [8, () => this.assignInside(s, d)],
    ];
    if (d <= 0) return this.weigh(flat);
    return this.weigh([
      ...flat,
      [6, () => [`if (${this.r.chance(0.7) ? this.expr(s, "bool", 2) : this.truthy(s, 1)}) {`, ...this.block(s, d - 1), ...(this.r.chance(0.5) ? ["} else {", ...this.block(s, d - 1)] : []), "}"]],
      [1, () => [`if (${this.expr(s, "bool", 1)}) throw ${this.r.pick(["new Error()", 'new RangeError("no")', 'new Error("no", { cause: 1 })', "new TypeError(`bad ${LIMIT}`)", 'new Refused("no", LIMIT)'])};`]],
      [2, () => [`if (${this.expr(s, "bool", 1)}) return ${this.result(s, 1)};`]],
      [1, () => this.narrow(s, d)],
      [6, () => this.loop(s, d)],
      [3, () => this.forEach(s, d)],
      [3, () => this.switch(s, d)],
      [1, () => ["{", ...this.block(s, d - 1), "}"]],
      ...(s.shape?.length ? [[5, () => this.kinds(s, d)]] : []),
      ...(s.loop ? [[2, () => [`if (${this.expr(s, "bool", 1)}) ${this.r.pick(["break", "continue"])};`]]] : []),
    ]);
  }
  declare(s, wanted) {
    const type = wanted ?? this.r.pick(["shape", "shape", "res", "loose", "nulShape", "num", "num", "num", "bool", "big", "name", "text", "text", "opt", "nul", "list", "own", "own", "pair", "item", "ownItem", "split", "maybeItem", "grid", "box", "opts", "both", "pairs", "pairs"]);
    const v = this.fresh("v");
    if (type === "own") {
      const out = [`let ${v}: number[] = ${this.r.chance(0.2) ? "[]" : this.r.chance(0.3) ? this.derived(s, 1) : this.listLiteral(s, 1, 1)};`];
      this.add(s, "own", v);
      return out;
    }
    if (type === "ownItem") {
      const out = [`const ${v}: Item = ${this.itemLiteral(s, 1)};`];
      this.add(s, "ownItem", v);
      return out;
    }
    if (type === "split") {
      const w = this.fresh("v");
      const more = () => this.expr(s, "num", 1);
      const out = this.r.chance(0.5) ? this.r.pick([
        () => [`const { opt: ${v} = ${more()}, n: ${w} } = keep<Item>(${this.expr(s, "item", 1)});`],
        () => [`const { a: ${v} = ${more()}, b: ${w} = ${v} ${this.r.pick(ARITHMETIC)} 2 } = few(${more()}, ${this.expr(s, "bool", 1)});`],
        () => [`const [${v} = ${more()}, ${w} = ${v}] = ${this.expr(s, "list", 1)};`],
        () => [`const { back: { n: ${v}, opt: ${w} = ${more()} } = make(${more()}, FLAG) } = keep<Box>(${this.expr(s, "box", 1)});`],
      ])() : this.r.chance(0.5) ? [`const [${v}, ${w}] = ${this.expr(s, "pair", 1)};`] : [`const { n: ${v}, opt: ${w}$ } = make(${this.expr(s, "num", 1)}, ${this.expr(s, "bool", 1)});`, `const ${w} = ${w}$ ?? 1;`];
      this.add(s, "num", v);
      this.add(s, "num", w);
      return out;
    }
    if (type === "loose") {
      const [a, b] = [this.expr(s, "num", 1), this.expr(s, "num", 1)];
      this.add(s, "loose", v);
      return [`const ${v} = ${this.expr(s, "bool", 1)} ? { a: ${a}, on: ${this.expr(s, "bool", 0)} } : { b: ${b} };`];
    }
    if (["shape", "res", "nulShape"].includes(type)) {
      const e = this.expr({ ...s, [type]: [] }, type, 2);
      this.add(s, type, v);
      if (type !== "shape" || this.r.chance(0.6)) return [`const ${v} = ${e};`];
      return [`let ${v}w: Shape = ${e};`, `if (${this.expr(s, "bool", 1).replaceAll(new RegExp(`\\b${v}\\b`, "g"), `${v}w`)}) ${v}w = ${this.r.pick([`grow(${v}w, 2)`, '{ kind: "dot" }', `{ kind: "disc", n: 5 }`])};`, `const ${v} = keep<Shape>(${v}w);`];
    }
    const e = this.expr(s, type, 3);
    if (type === "num" && this.r.chance(0.3)) {
      this.add(s, "num", v);
      return [`const ${v} = ${e};`];
    }
    // A plain name on the right would make TypeScript narrow the type to what was put in.
    this.add(s, type, v, ["num", "bool", "big", "name", "opt", "nul", "both", "text"].includes(type));
    if (type === "text" && this.r.chance(0.3)) {
      s.set.pop();
      return [`const ${v}: string = ${e};`];
    }
    return [`let ${v}: ${TYPES[type]} = ${e};`];
  }
  /** A function inside this one. */
  helper(s) {
    const f = this.fresh("g");
    const { inner, names } = this.inside(s, ["num", "num"], 1);
    const [a, b] = names;
    inner.returns = "num";
    const by = this.expr({ ...inner, num: inner.num.filter((x) => x !== b) }, "num", 1);
    const body = this.r.chance(0.5) ? [...this.block(inner, 0, 1), `  return ${this.expr(inner, "num", 1)};`] : undefined;
    (s.fn ??= []).push(f);
    const head = `(${a}: number, ${b}: number = ${by}): number`;
    return body ? [`const ${f} = ${head} => {`, ...body, "};"] : [`const ${f} = ${head} => ${this.expr({ ...inner, fn: (inner.fn ?? []).filter((x) => x !== f) }, "num", 1)};`];
  }
  /** Declared first, given a value later. */
  late(s) {
    const v = this.fresh("v");
    const type = this.r.pick(["num", "bool", "big", "opt", "text"]);
    const out = [`let ${v}${this.r.chance(0.75) ? `: ${TYPES[type]}` : ""};`, `if (${this.expr(s, "bool", 2)}) ${v} = ${this.expr(s, type, 2)};`, `else ${v} = ${this.expr(s, type, 2)};`];
    this.add(s, type, v, true);
    return out;
  }
  assign(s) {
    if (!s.set.length) return this.declare(s);
    const [type, v] = this.r.pick(s.set);
    if (type === "num" && this.r.chance(0.6)) {
      if (this.r.chance(0.3)) return [this.step(v)];
      if (this.r.chance(0.1)) return [`${v} = whole(${v});`, `${v} **= 2;`];
      return [`${this.place(v)} ${this.r.pick([...ARITHMETIC, ...BITS])}= ${this.expr(s, "num", 2)};`];
    }
    if (type === "text" && this.r.chance(0.6)) return [`${v} += ${this.r.pick([() => this.expr(s, "text", 1), () => `whole(${this.expr(s, "num", 1)})`])()};`];
    if (type === "big") {
      // Squared in a loop, a bigint soon has millions of digits, which takes minutes in any engine.
      const small = `${v} %= 1${"0".repeat(40)}n;`;
      if (this.r.chance(0.5)) return this.r.chance(0.3) ? [`${v}++;`] : [`${v} ${this.r.pick(ARITHMETIC)}= ${this.expr(s, "big", 1)};`, small];
      return [`${v} = ${this.expr(s, "big", 3)};`, small];
    }
    return [`${this.place(v)} = ${this.expr(s, type, 3)};`];
  }
  /** Another way to write what is on the left of an assignment. The semicolon keeps it apart from the line before. */
  place(target) {
    return this.r.pick([target, target, target, `;(${target})`, `;((${target}))`]);
  }
  step(target) {
    return this.r.pick([`${this.place(target)}${this.r.pick(["++", "--"])};`, `${this.r.pick(["++", "--"])}${this.r.pick([target, `(${target})`])};`]);
  }
  /** TypeScript believes that `concat` adds the pair as one item, but it adds two numbers. */
  addedPair(s) {
    const [own, x] = [this.fresh("w"), this.fresh("p")];
    const pair = () => `[${this.expr(s, "num", 1)}, ${this.expr(s, "num", 1)}]`;
    const lines = [`const ${own}: [number, number][] = [${pair()}];`, `const ${x} = ${own}.concat(${this.expr(s, "pair", 1)})${this.r.pick([".length", ".map((p) => p[0] ?? 7).reduce((a, b) => a * 2 + b, 1)"])};`];
    this.add(s, "num", x);
    return lines;
  }
  /** An array that is changed while its items are gone through, or that was kept and is changed later, but by none of its own names. */
  chosen(s) {
    const [own, other, x, kept] = [this.fresh("w"), this.fresh("w"), this.fresh("p"), this.fresh("w")];
    const n = () => this.expr(s, "num", 1);
    const c = `(${this.expr(s, "bool", 1)})`;
    const from = this.r.pick([own, `(${c} ? ${own} : ${other})`, `(${c} ? ${other} : ${own})`, `(${c} && ${own} || ${other})`, `(maybeList(${own}) ?? ${other})`, `(${own} as number[])`, `(${own} satisfies number[])`, `${own}!`, `(void 0, ${own})`, `keep(${own})`, `[${other}, ${own}][1]!`, `{ a: ${own} }.a`, `[${own}].filter(() => FLAG)[0]!`, `${own}.slice()`, `(${c} ? ${own}.map((a) => a) : ${other})`]);
    const at = from.startsWith("{") ? `(${from.slice(0, -2)}).a` : from;
    const change = `${own}[${this.r.below(2)}] = ${n()};`;
    this.add(s, "num", x);
    return [`const ${own}: number[] = [${n()}, ${n()}];`, `const ${other}: number[] = [${n()}, ${n()}];`, `let ${x} = 1;`, ...this.r.pick([
      [`for (const a of ${at}) { ${x} = ${x} * 2 + a; ${change} }`],
      [`;${at}.forEach((a) => { ${x} = ${x} * 2 + a; ${change} });`],
      [`;${at}.forEach((a, i, all) => { ${change} ${x} = ${x} * 2 + a + (all[1 - i] ?? 0); });`],
      [`const ${kept} = ${at}.map((a, i, all) => all);`, change, `${x} = (${kept}[0]?.[0] ?? 0) * 2 + (${kept}[0]?.[1] ?? 0);`],
      [`const ${kept} = ${at}.reduce<number[]>((so, a, i, all) => all, []);`, change, `${x} = (${kept}[0] ?? 0) * 2 + (${kept}[1] ?? 0);`],
    ])];
  }
  /** A function that reads the variable of a loop. Made up in `for (let ...)`, it never sees the variables of the later rounds. */
  rounds(s) {
    const [i, f, x] = [this.fresh("i"), this.fresh("w"), this.fresh("p")];
    const n = () => this.expr(s, "num", 1);
    const made = `() => ${this.r.pick([i, `${i} * 3 + ${n()}`, `{ return ${i}; }`, `[1].map((k) => k + ${i})[0]!`])}`;
    const next = (g) => `${x} = ${x} * 2 + ${g}();`;
    this.add(s, "num", x);
    return [`let ${x} = 1;`, ...this.r.pick([
      [`for (let ${i} = 0, ${f}: any = ${made}; ${i} < 3; ${i}++) ${next(f)}`],
      [`for (let ${i} = 0, ${f}: any = { f: ${made} }; ${i} < 3; ${i}++) { const { f } = ${f}; ${next("f")} }`],
      [`for (let ${i} = 0, ${f} = (${made}) as any; ${i} < 3; ${i}++) { ${i}++; ${next(f)} }`],
      [`for (let ${i} = 0; ${i} < 3; ${i}++) { const ${f}: any = ${made}; ${i}++; ${next(f)} }`],
      [`for (const ${i} of [${n()}, ${n()}]) { const ${f} = ${made}; ${next(f)} }`],
    ])];
  }
  /** A chain of `?.` inside of the place that is changed. */
  chainInside(s) {
    const [own, pairs, x] = [this.fresh("w"), this.fresh("w"), this.fresh("p")];
    const n = () => this.expr(s, "num", 1);
    const lines = [`const ${pairs}: [number, number][] = [[${n()}, ${n()}]];`, `const ${own} = [${n()}, ${n()}];`, `${this.place(`${own}[(${pairs}[${this.r.below(2)}]?.[0] ?? 0) < 2 ? 1 : 0]`)} ${this.r.pick(["=", "+=", "-="])} ${n()};`, `const ${x} = ${own}.reduce((a, b) => a * 2 + b, 1);`];
    this.add(s, "num", x);
    return lines;
  }
  /** An array or object with a second name, changed in one single way. TypeScript allows all of these, and holdsup has to notice each. */
  secondName(s) {
    const [own, other, x] = [this.fresh("w"), this.fresh("w"), this.fresh("p")];
    const n = () => this.expr(s, "num", 1);
    const list = this.r.chance(0.6);
    const at = list ? `${own}[${this.r.below(2)}]` : `${own}.n`;
    const change = this.weigh([
      [4, () => `${this.place(at)} ${this.r.pick(["=", "+=", "*="])} ${n()};`],
      [3, () => this.step(at)],
      [2, () => `;[${at}] = [${n()}];`],
      [1, () => `;({ a: ${at} } = { a: ${n()} });`],
      [2, () => `for (${at} of [${n()}]);`],
      [1, () => `${at}! += ${n()};`],
      [1, () => `${own}!${at.slice(own.length)} = ${n()};`],
      ...(list ? [[2, () => `;(${own}).push(${n()});`], [2, () => `${own}.pop();`], [2, () => `${own}.length = 1;`], [2, () => `${own}.sort();`]] : [[3, () => `Object.assign(${own}, { n: ${n()} });`]]),
    ]);
    const first = list ? `const ${own}: number[] = [${n()}, ${n()}];` : `const ${own}: { n: number } = { n: ${n()} };`;
    this.add(s, "num", x);
    // What such a function returns is dropped, and what that changes isn't.
    if (list && this.r.chance(0.2)) return [first, `;[0].forEach(() => { ${this.r.pick(["", `if (${n()} > ${n()}) `])}return ${own}.${this.r.pick(["sort((a, b) => a - b)", "sort((a, b) => b - a)", `push(${n()})`])}; });`, `const ${x} = ${own}.reduce((a, b) => a * 2 + b, 1);`];
    // Adding to an array while looping over it would never end.
    if (list && this.r.chance(0.3) && !change.includes("push")) return [first, `let ${x} = 0;`, this.r.pick([`for (const ${other} of ${own}) { ${x} = ${x} * 2 + ${other}; ${change} }`, `${own}.forEach((${other}) => { ${x} = ${x} * 2 + ${other}; ${change} });`])];
    return [first, `const ${other} = ${own};`, change, `const ${x} = ${other}${list ? ".reduce((a, b) => a * 2 + b, 1)" : ".n"};`];
  }
  /** An assignment that is part of an expression. Some of these are refused. */
  assignInside(s, d) {
    const vars = s.set.filter(([t]) => t === "num").map(([, v]) => v);
    const own = this.use(s, "own");
    if (!vars.length) return this.declare(s, "num");
    const [v, w] = [this.r.pick(vars), this.r.pick(vars)];
    const n = () => this.expr(s, "num", 1);
    const step = () => this.r.pick([`${v}++`, `++${v}`, `(${v})--`, `((${v}) = ${n()})`, `(${v} = ${n()})`, `(${v} ${this.r.pick(["+", "*", "|"])}= ${n()})`]);
    const x = this.fresh("v");
    const other = this.use({ num: vars.filter((o) => o !== v) }, "num");
    // Often the result is used at once, before something else hides it.
    const early = (e) => (s.returns === "num" && this.r.chance(0.5) ? [`if (${this.expr(s, "bool", 1)}) return ${e};`] : []);
    const kept = (line) => (this.add(s, "num", x), [line, ...early(`${x} * 2 + ${v}`)]);
    const list = this.use(s, "list");
    const i = this.fresh("i");
    const loop = () => {
      const inner = this.inner(s);
      inner.loop = true;
      this.add(inner, "num", i);
      return this.block(inner, d - 1);
    };
    return this.weigh([
      ...(d > 0 ? [[2, () => [`let ${i} = 0;`, `while (${this.r.pick([`++${i} < 4`, `${i}++ < 3`, `(${i} += 2) < 6`])}) {`, ...loop(), "}"]], [1, () => [`for (let ${i} = 0; ${i}++ < 3; ${v} = ${w} = ${n()}) {`, ...loop(), "}"]]] : []),
      ...(d > 0 && list ? [[11, () => {
        const inner = this.inner(s);
        inner.loop = true;
        this.add(inner, "num", x);
        return [`let ${i} = 0, ${x}: number | undefined;`, `while ((${x} = ${list}[${i}++]) !== undefined) {`, ...this.block(inner, d - 1), "}"];
      }]] : []),
      [2, () => [`${w} = ${v} = ${n()};`]],
      [2, () => kept(`const ${x} = ${step()} ${this.r.pick(ARITHMETIC)} ${this.r.pick([v, n()])};`)],
      ...(other ? [[2, () => kept(`const ${x} = ${other} ${this.r.pick(ARITHMETIC)} ${step()} ${this.r.pick(ARITHMETIC)} ${v};`)]] : []),
      // The old value is read first here, which holdsup has to notice.
      [3, () => kept(`const ${x} = ${this.r.pick([v, `(${v} + 1)`, `Math.abs(${v})`, `picky(${v})`])} ${this.r.pick(ARITHMETIC)} ${step()};`)],
      [1, () => kept(`const ${x} = Math.max(${step()}, ${v}, ${n()});`)],
      [1, () => kept(`let ${x} = shifted(${step()}, ${v});`)],
      [1, () => [`if (${step()} > ${n()}) ${w} = ${v};`]],
      [1, () => [`${v} ${this.r.pick(["||=", "&&="])} ${n()};`]],
      [2, () => { this.add(s, "opt", x, true); return [`let ${x}: number | undefined = [0, ${n()}][${this.r.below(3)}];`, `${x} ??= ${n()};`, ...early(x)]; }],
      ...(own ? [[4, () => [`${own}.push(${step()}, ${v});`]]] : []),
      ...(s.set.some(([t]) => t === "opt") ? [[3, () => [`${this.r.pick(s.set.filter(([t]) => t === "opt"))[1]} ??= ${n()};`]]] : []),
    ]);
  }
  /** A callback that can change what is around it. */
  forEach(s, d) {
    const inner = this.inner(s);
    inner.loop = false;
    const [x, i] = [this.fresh("p"), this.fresh("i")];
    this.add(inner, "num", x, true);
    this.add(inner, "num", i, true);
    const list = `${this.expr(s, "list", 1)}`;
    if (this.r.chance(0.2)) return [`${list.replace(/^\[/, "[")}.forEach(${s.fn?.length ? this.use(s, "fn") : "picky"});`].map((l) => (l.startsWith("[") ? `;${l}` : l));
    const body = this.block({ ...inner, returns: "num" }, d - 1);
    const last = this.r.chance(0.4) ? this.changing({ ...inner, own: s.own }).map((e) => `  return ${e};`) : [];
    return [`${list.startsWith("[") ? ";" : ""}${list}.forEach((${x}, ${i}) => {`, ...body, ...last, "});"];
  }
  /** An expression that is there for what it changes. */
  changing(s) {
    const own = this.use(s, "own");
    const vars = s.set.filter(([t]) => t === "num").map(([, v]) => v);
    const v = vars.length && this.r.pick(vars);
    const n = () => this.expr(s, "num", 1);
    const all = [...(own ? [[4, () => `${own}.sort(${this.order(s, 1)})`], [1, () => `(${own}.sort((a, b) => b - a))`], [2, () => `${own}.push(${n()})`]] : []), ...(v ? [[4, () => `${v} = ${n()}`], [2, () => `${v}++`], [2, () => `(${v} *= ${n()})`]] : [])];
    return all.length ? [this.weigh(all)] : [];
  }
  /** Changes an array or object that belongs to the function. */
  change(s) {
    const own = this.use(s, "own");
    const item = this.use(s, "ownItem");
    if (item && (!own || this.r.chance(0.4))) {
      if (this.r.chance(0.2)) {
        const v = this.fresh("v");
        this.add(s, "num", v);
        return [`const { n: ${v} } = ${item};`, `${this.place(`${item}.n`)} += ${this.expr(s, "num", 1)};`];
      }
      return [this.r.pick([() => `${this.place(`${item}.n`)} ${this.r.pick(["=", "+=", "*=", "|="])} ${this.expr(s, "num", 2)};`, () => this.step(`${item}.n`), () => `${this.place(`${item}.on`)} = ${this.expr(s, "bool", 1)};`, () => `${item}.opt = ${this.expr(s, this.r.pick(["opt", "num", "num"]), 1)};`, () => `${item}.tag = ${this.expr(s, "name", 1)};`])()];
    }
    if (!own) return this.assign(s);
    const n = () => this.expr(s, "num", 2);
    return this.weigh([
      [4, () => [`${own}.push(${n()});`]],
      // A second name for it, which holdsup has to notice.
      [7, () => {
        const v = this.fresh("v");
        this.add(s, "list", v);
        return [`const ${v}: number[] = ${this.r.pick([`{ a: ${own} }.a`, `[${own}][0]!`, `[...[${own}]][0]!`, `[${own}].map((r) => r)[0]!`, `{ ...{ a: ${own} } }.a`, `[...${own}]`])};`, ...(this.r.chance(0.7) ? [`${own}.push(${n()});`, ...(s.returns === "num" || s.returns === "list" ? [`if (${this.expr(s, "bool", 1)}) return ${s.returns === "num" ? `${v}.length` : `[...${v}]`};`] : [])] : [])];
      }],
      [2, () => [`${own}.push(...${this.r.pick([() => own, () => this.expr(s, "list", 1), () => this.expr(s, "pair", 1)])()}, ${n()});`]],
      [2, () => [`${own}.push(${n()}, ${own}.length, ${n()});`]],
      [3, () => [`${own}.sort(${this.order(s, 1)});`]],
      [3, () => [`${own}.splice(${this.index(s, own, 1)}, ${this.r.pick([() => "1", () => "0", n])()}${this.r.pick([() => "", () => `, ${n()}`, () => `, ${n()}, ${own}.length`])()});`]],
      [2, () => { const v = this.fresh("v"); const e = `const ${v} = ${own}.splice(${this.index(s, own, 1)}${this.r.pick(["", ", 1", ", 2, 5"])});`; this.add(s, "list", v); return [e]; }],
      [1, () => [`${own}.reverse();`]],
      [2, () => { const v = this.fresh("v"); const e = n(); const more = `${own}.push(${n()});`; this.add(s, "num", v); return [`const [${v} = ${e}] = ${own};`, more]; }],
      // A `return` that drops what it gives, and a function of its own, which holdsup refuses.
      [7, () => this.changing(s).map((e) => `;[${this.r.pick(["0", "0, 1"])}].forEach(() => { ${this.r.chance(0.3) ? `if (${this.expr(s, "bool", 1)}) ` : ""}return ${e}; });`).concat(["num", "list"].includes(s.returns) && this.r.chance(0.6) ? `if (${this.expr(s, "bool", 1)}) return ${s.returns === "num" ? `${own}.reduce((a, b) => a * 2 + b, 1)` : `[...${own}]`};` : [])],
      [1, () => { const g = this.fresh("g"); return this.changing(s).flatMap((e) => [`const ${g} = () => { return ${e}; };`, `${g}();`]); }],
      [2, () => [`if (${own}.length > 0) ${this.place(`${own}[${this.r.pick(["0", `${own}.length - 1`])}]`).replace(";", "")} ${this.r.pick(["=", "+=", "-=", "%=", "<<="])} ${n()};`]],
      [1, () => [`if (${own}.length > 1) ${this.step(`${own}[1]`).replace(/^;/, "")}`]],
      ...(s.pairs?.length ? [[6, () => [`if (${own}.length > 2) ${own}[Math.abs(${this.use(s, "pairs")}[0]?.[0] ?? 0) < 2 ? 1 : 0] ${this.r.pick(["=", "+=", "-="])} ${n()};`]]] : []),
      [1, () => [`${own} = ${this.listLiteral(s, 1, 1)};`]],
      [1, () => [`${own}[${this.index(s, own, 1)}] = ${n()};`]],
    ]);
  }
  /** Reads an optional value where TypeScript knows it is there. */
  narrow(s, d) {
    const v = this.fresh("v");
    const inner = this.inner(s);
    this.add(inner, "num", v);
    const [test, e] = this.r.pick([["!== undefined", "maybe"], ["!== null", "orNull"], ["!= null", "maybe"]]);
    return [`const ${v} = ${e}(${this.expr(s, "num", 2)});`, `if (${v} ${test}) {`, ...this.block(inner, d - 1), "}"];
  }
  loop(s, d) {
    const i = this.fresh("i");
    const inner = this.inner(s);
    inner.loop = true;
    const times = 1 + this.r.below(5);
    const list = this.use(s, "list");
    const items = this.use(s, "items");
    const grid = this.use(s, "grid");
    const box = this.use(s, "box");
    return this.weigh([
      ...(grid ? [[4, () => {
        this.add(inner, "list", i);
        return [`for (const ${i} of ${grid}) {`, ...this.block(inner, d - 1), "}"];
      }]] : []),
      ...(box ? [[3, () => {
        this.add(inner, "num", i);
        return [`for (let ${i} of ${box}.xs) {`, `  ${i} += 1;`, ...this.block(inner, d - 1), "}"];
      }]] : []),
      [4, () => {
        this.add(inner, "num", i);
        return [`for (let ${i} = 0; ${i} < ${times}; ${this.r.pick([`${i}++`, `++${i}`, `${i} += 1`])}) {`, ...this.block(inner, d - 1), "}"];
      }],
      [1, () => [`for (let ${i} = 0, ${i}b = ${times}; ${i} < ${i}b; ${i}++, ${i}b--) {`, ...this.block(inner, d - 1), "}"]],
      [2, () => [`let ${i} = 0;`, `while (${i} < ${times}) {`, `  ${i}++;`, ...this.block(inner, d - 1), "}"]],
      [1, () => [`let ${i} = 0;`, `while (true) {`, `  if (${i}++ >= ${times}) break;`.replace(`${i}++ >=`, `${i} >=`), `  ${i}++;`, ...this.block(inner, d - 1), "}"]],
      [2, () => [`let ${i} = 0;`, "do {", `  ${i}++;`, ...this.block(inner, d - 1), `} while (${i} < ${times} && ${this.expr(s, "bool", 1)});`]],
      ...(list ? [[4, () => {
        this.add(inner, "num", i);
        return [`for (const ${i} of ${list}) {`, ...this.block(inner, d - 1), "}"];
      }], [2, () => {
        this.add(inner, "num", i);
        this.add(inner, "num", `${i}n`);
        return [`for (const [${i}n, ${i}] of ${list}.entries()) {`, ...this.block(inner, d - 1), "}"];
      }]] : []),
      ...(s.shapes?.length ? [[5, () => {
        this.add(inner, "shape", i);
        return [`for (const ${i} of ${this.use(s, "shapes")}) {`, ...this.block(inner, d - 1), "}"];
      }]] : []),
      ...(items ? [[4, () => {
        if (this.r.chance(0.5)) {
          this.add(inner, "item", i);
          return [`for (const ${i} of ${items}) {`, ...this.block(inner, d - 1), "}"];
        }
        this.add(inner, "num", i);
        this.add(inner, "bool", `${i}on`);
        return [`for (const { n: ${i}, on: ${i}on } of ${items}) {`, ...this.block(inner, d - 1), "}"];
      }]] : []),
    ]);
  }
  /** One branch for each kind of object. */
  kinds(s, d) {
    const v = this.use(s, "shape");
    const inner = (part) => {
      const inner = this.inner(s);
      inner.shape = inner.shape.filter((x) => x !== v);
      inner.loop = false;
      if (part) this.add(inner, "num", part);
      return this.block(inner, d - 1, 1);
    };
    const parts = this.r.chance(0.5) ? [["disc", `${v}.n`], ["rect", `${v}.n`], ["dot"]] : [["row", `${v}.xs.length`], ["disc", `${v}.n`]];
    if (this.r.chance(0.5)) return parts.flatMap(([kind, part], i) => [`${i ? "} else " : ""}if (${v}.kind === "${kind}") {`, ...inner(part)]).concat("} else {", ...inner(), "}");
    return [`switch (${v}.kind) {`, ...parts.flatMap(([kind, part]) => [`  case "${kind}": {`, ...this.indent(inner(part)), "    break;", "  }"]), ...(this.r.chance(0.5) ? ["  default: {", ...this.indent(inner()), "  }"] : []), "}"];
  }
  switch(s, d) {
    const names = this.r.chance(0.4);
    const on = names ? `same(${this.expr(s, "name", 1)})` : this.plain(this.expr(s, "num", 2));
    const inner = this.inner(s);
    // A `break` in here belongs to the switch.
    inner.loop = false;
    const labels = names ? [...NAMES] : ["0", "1", "2", "-1", "0.5", "7", "HALF", "picky(3)", "Rank.High"];
    const out = [`switch (${on}) {`];
    // Where each group of cases starts, as a place for `default`.
    const starts = [];
    for (let i = 0; i < 2 + this.r.below(2); i++) {
      const take = () => labels.splice(this.r.below(labels.length), 1)[0];
      const text = (l) => (names ? JSON.stringify(l) : l);
      if (!labels.length) break;
      starts.push(out.length);
      out.push(`  case ${text(take())}:`);
      if (labels.length && this.r.chance(0.3)) out.push(`  case ${text(take())}:`);
      const body = [...this.block(inner, d - 1, 1), this.r.chance(0.2) ? `  return ${this.result(s, 1)};` : "  break;"];
      out.push(...(this.r.chance(0.5) ? this.indent(["{", ...body, "}"]) : this.indent(["{", ...body.slice(0, -1), "}"]).concat(this.indent([body.at(-1)]))));
    }
    if (this.r.chance(0.2)) out.splice(this.r.pick(starts), 0, "  default: {", ...this.indent(this.block(inner, d - 1, 1)), "    break;", "  }");
    else if (this.r.chance(0.5)) out.push(...(this.r.chance(0.2) && !names ? [`  case picky(${this.expr(s, "num", 1)}):`] : []), "  default: {", ...this.indent(this.block(inner, d - 1, 1)), "  }");
    out.push("}");
    return out;
  }
  result(s, d) {
    if (s.returns === "list" && s.own?.length && this.r.chance(0.9)) return this.r.chance(0.2) ? `${s.own[0]}.sort(${this.order(s, 1)})` : s.own[0];
    if (s.returns === "item" && s.ownItem?.length && this.r.chance(0.9)) return s.ownItem[0];
    // The array is changed here, and something else in the same line can see that.
    const own = ["num", "text"].includes(s.returns) && s.own?.length && this.r.chance(0.5) && this.use(s, "own");
    if (own) {
      const all = `${own}.${this.r.chance(0.5) ? "reverse()" : `sort(${this.order(s, 1)})`}`;
      if (s.returns === "text") return this.r.pick([`${all}.join("-")`, `${all}.map((x) => (x > 1 ? "b" : "a")).join("")`, `${own}.join("") + ${all}.join("")`]);
      return this.r.pick([`(${all}[0] ?? 7)`, `${all}.reduce((a, b) => a * 2 + b, 1)`, `${all}.length`, `(${own}[0] ?? 7) + (${all}[0] ?? 7)`, `(${all}[0] ?? 7) - (${own}[0] ?? 7)`]);
    }
    return this.expr(s, s.returns, d);
  }
}

/** A range for an input, as text, and a way to pick a value from it. */
function domain(r, type) {
  const num = () =>
    r.pick([
      () => ["number()", () => r.pick([0, -0, NaN, Infinity, -Infinity, 1, -1, 0.5, 1e300, 5e-324, r.below(200) - 100, r.below(1e6) / 1000])],
      () => ["int(-6, 6)", () => r.below(13) - 6],
      () => ["int(-3000000000, 5000000000)", () => r.pick([r.below(4294967296) - 3000000000 + r.below(2) * 3000000000, r.below(100)])],
      () => ["int(-1000, 1000)", () => r.below(2001) - 1000],
      () => ["number(-50, 50)", () => r.pick([r.below(100000) / 1000 - 50, r.below(101) - 50, -0])],
    ])();
  const wrap = (inner, name, none) => [`${name}(${inner[0]})`, () => (r.chance(0.3) ? none : inner[1]())];
  const list = (inner, max) => [`array(${inner[0]}, { max: ${max} })`, () => Array.from({ length: r.below(max + 1) }, inner[1])];
  const item = () => {
    const [n, opt] = [num(), num()];
    return [`object({ n: ${n[0]}, on: boolean(), tag: oneOf("", "a", "b"), opt: optional(${opt[0]}) })`, () => ({ n: n[1](), on: r.chance(0.5), tag: r.pick(NAMES), opt: r.chance(0.5) ? opt[1]() : undefined })];
  };
  switch (type) {
    case "num": return num();
    case "bool": return ["boolean()", () => r.chance(0.5)];
    case "big": return r.chance(0.5) ? ["bigint(-20n, 20n)", () => BigInt(r.below(41) - 20)] : ["bigint()", () => BigInt(r.below(1e9)) * BigInt(r.below(1e9)) - 1000n];
    case "name": return ['oneOf("", "a", "b")', () => r.pick(NAMES)];
    case "text": return [`oneOf(${TEXTS.map((t) => JSON.stringify(t)).join(", ")})`, () => r.pick(TEXTS)];
    case "opt": return wrap(num(), "optional", undefined);
    case "nul": return wrap(num(), "nullable", null);
    case "both": return domain(r, r.chance(0.5) ? "opt" : "nul");
    case "list": return list(num(), 4);
    case "pair": {
      const [a, b] = [num(), num()];
      return [`tuple(${a[0]}, ${b[0]})`, () => [a[1](), b[1]()]];
    }
    case "item": return item();
    case "items": return list(item(), 3);
    case "opts": return list(wrap(num(), "optional", undefined), 3);
    case "grid": return list(list(num(), 3), 2);
    case "pairs": return list(domain(r, "pair"), 2);
    case "box": {
      const [xs, pair, i, back] = [domain(r, "list"), domain(r, "pair"), item(), domain(r, "maybeItem")];
      return [`object({ xs: ${xs[0]}, pair: ${pair[0]}, item: ${i[0]}, back: ${back[0]} })`, () => ({ xs: xs[1](), pair: pair[1](), item: i[1](), back: back[1]() })];
    }
    case "shape": {
      const [n, h, xs, opt] = [num(), num(), domain(r, "list"), num()];
      const kinds = [
        ['object({ kind: oneOf("dot") })', () => ({ kind: "dot" })],
        [`object({ kind: oneOf("disc"), n: ${n[0]} })`, () => ({ kind: "disc", n: n[1]() })],
        [`object({ kind: oneOf("rect"), n: ${n[0]}, h: optional(${h[0]}), on: boolean() })`, () => ({ kind: "rect", n: n[1](), h: r.chance(0.5) ? h[1]() : undefined, on: r.chance(0.5) })],
        [`object({ kind: oneOf("row"), xs: ${xs[0]}, opt: nullable(${opt[0]}) })`, () => ({ kind: "row", xs: xs[1](), opt: r.chance(0.5) ? opt[1]() : null })],
      ];
      return [`union(${kinds.map((k) => k[0]).join(", ")})`, () => kinds[r.below(4)][1]()];
    }
    case "shapes": return list(domain(r, "shape"), 2);
    case "nulShape": return wrap(domain(r, "shape"), "nullable", null);
    case "res": {
      const [value, at] = [num(), num()];
      return [`union(object({ ok: oneOf(true), value: ${value[0]} }), object({ ok: oneOf(false), error: oneOf("", "a", "b"), at: ${at[0]} }))`, () => (r.chance(0.5) ? { ok: true, value: value[1]() } : { ok: false, error: r.pick(NAMES), at: at[1]() })];
    }
    case "maybeItem": return wrap(item(), "optional", undefined);
    case "maybeBox": return wrap(domain(r, "box"), "optional", undefined);
  }
}

/** One random function: its text, its inputs and its result type. `size` is how many statements it has at most. */
function makeFunction(w, name, size, small, js) {
  const r = w.r;
  const types = small ? ["num", "num", "num", "bool", "name", "text", "opt", "big", "nul", "list", "list", "pair", "item", "maybeItem", "shape", "res"] : Object.keys(TYPES);
  const s = { set: [], returns: r.pick(small ? ["num", "num", "bool", "opt", "nul", "name", "big", "text", "text", "list", "list", "pair", "item", "shape", "res"] : ["num", "num", "num", "bool", "big", "name", "text", "text", "opt", "nul", "list", "list", "pair", "pairs", "item", "item", "grid", "box", "shape", "shape", "res", "nulShape", "shapes"]) };
  // Without a type for the result, TypeScript takes `kind` for any string.
  if (js && ["shape", "shapes", "nulShape", "res"].includes(s.returns)) s.returns = "num";
  const inputs = [];
  const params = [];
  const count = 1 + r.below(3);
  for (let i = 0; i < count; i++) {
    const type = r.pick(types);
    const p = `x${i}`;
    const d = domain(r, type);
    if (type === "item" && r.chance(0.4)) {
      params.push(`{ n: ${p}n, on: ${p}on }: Item`);
      w.add(s, "num", `${p}n`, true);
      w.add(s, "bool", `${p}on`);
    } else if (type === "item" && r.chance(0.3)) {
      params.push(`{ n: ${p}n, ...${p}r }: Item`);
      w.add(s, "num", `${p}n`, true);
      w.add(s, "bool", `${p}r.on`);
      w.add(s, "opt", `${p}r.opt`);
    } else if (type === "list" && r.chance(0.3)) {
      params.push(`[...${p}]: number[]`);
      w.add(s, "own", p);
    } else if (type === "pair" && r.chance(0.4)) {
      params.push(`[${p}a, ${p}b]: ${TYPES.pair}`);
      w.add(s, "num", `${p}a`);
      w.add(s, "num", `${p}b`);
    } else if (type === "num" && i === count - 1 && r.chance(0.3)) {
      const e = w.expr(s, "num", 1);
      params.push(r.chance(0.5) ? `${p} = ${w.plain(e)}` : `${p}: number = ${e}`);
      w.add(s, "num", p);
      if (r.chance(0.3)) continue;
      const [text, make] = d;
      inputs.push({ name: p, type: "opt", text: `optional(${text})`, make: () => (r.chance(0.3) ? undefined : make()) });
      continue;
    } else {
      params.push(type === "opt" && r.chance(0.5) && i === count - 1 ? `${p}?: number` : `${p}: ${TYPES[type]}`);
      w.add(s, type, p, ["num", "bool", "big", "opt"].includes(type));
    }
    inputs.push({ name: p, type, text: d[0], make: d[1] });
  }
  const top = w.inner(s);
  const body = [];
  // What a function changes should also be seen in its result.
  const mine = { list: "own", item: "ownItem" }[s.returns];
  if (mine) body.push(...w.declare(top, mine), ...w.change(top));
  for (let i = 0; i < 1 + r.below(size); i++) body.push(...w.statement(top, small ? 1 : 2));
  // Overloads that promise too much, under other names. The contract must see past them.
  const overload = params.every((p) => /^x\d\??:/.test(p) && !p.includes(" = ")) && r.chance(0.2) ? [`export function ${name}(${params.join(", ").replace(/x(\d)/g, "other$1")}): ${{ num: "0", bool: "true", name: '"a"' }[s.returns] ?? TYPES[s.returns]};`] : [];
  // Every name is new, so `var` is often the same as `let`, but not around a loop or a function.
  const old = r.chance(0.15);
  const lines = w.indent(body).map((l) => (old ? l.replace(/\b(let|const) (?!\w+: any\b)/g, (all) => (r.chance(0.5) ? "var " : all)) : l));
  const text = [...overload, `export function ${name}(${params.join(", ")}): ${TYPES[s.returns]} {`, ...lines, `  return ${w.result(top, 2)};`, "}"];
  return { name, text: text.join("\n"), inputs, returns: s.returns };
}

/** One small function about one thing that JavaScript and TypeScript, or two names of a value, see differently. holdsup has to refuse most of these. */
function makeTrap(w, name) {
  const s = { set: [], returns: "num" };
  const inputs = ["x0", "x1"].map((p) => {
    const [text, make] = domain(w.r, "num");
    w.add(s, "num", p);
    return { name: p, type: "num", text, make };
  });
  const top = w.inner(s);
  const body = w.weigh([[6, () => w.secondName(top)], [2, () => w.addedPair(top)], [2, () => w.chainInside(top)], [4, () => w.chosen(top)], [2, () => w.rounds(top)]]);
  const text = [`export function ${name}(x0: number, x1: number): number {`, ...w.indent(body), `  return ${top.num.at(-1)};`, "}"];
  return { name, text: text.join("\n"), inputs, returns: "num" };
}

/** The inputs and the result as names for a rule. */
function ruleScope(f) {
  const s = { set: [] };
  for (const { name, type } of f.inputs) (s[type] ??= []).push(name);
  return s;
}
const bindInputs = (f) => (f.inputs.length ? `{ ${f.inputs.map((i) => i.name).join(", ")} }` : "_");

/** Rules may only use what the proof file can see. */
class RuleWriter extends Writer {
  expr(s, type, d) {
    const v = this.use(s, type);
    if (v && this.r.chance(d <= 0 ? 0.85 : 0.5)) return v;
    if (type === "num") {
      if (d <= 0) return this.r.pick(LITERALS);
      const n = () => this.expr(s, "num", d - 1);
      const list = this.use(s, "list");
      return this.weigh([[3, () => binary(n(), this.r.pick([...ARITHMETIC, ...BITS]), n())], [2, () => `Math.${this.r.pick(["abs", "floor", "round"])}(${n()})`], ...(list ? [[3, () => `${list}.length`], [2, () => `${list}[${n()}]`]] : []), ...(s.opt?.length ? [[2, () => `(${this.use(s, "opt")} ?? ${this.plain(n())})`]] : []), ...(s.item?.length ? [[2, () => `${this.use(s, "item")}.n`]] : [])]);
    }
    const n = () => this.plain(this.expr(s, "num", d - 1));
    if (d <= 0) return `(${n()} ${this.r.pick(COMPARE)} ${n()})`;
    const list = this.use(s, "list");
    const each = () => {
      const [x, i] = [this.fresh("e"), this.fresh("e")];
      return `(${x}, ${i}) => ${this.expr({ ...s, num: [...(s.num ?? []), x, i, x] }, "bool", d - 1)}`;
    };
    const b = () => this.expr(s, "bool", d - 1);
    return this.weigh([
      [4, () => `(${n()} ${this.r.pick([...COMPARE, "===", "!=="])} ${n()})`],
      [2, () => `(${b()} ${this.r.pick(["&&", "||"])} ${b()})`],
      [1, () => `(!${b()})`],
      ...(list ? [[4, () => `${list}.${this.r.pick(["every", "some"])}(${each()})`], [1, () => `${list}.includes(${n()})`], [1, () => `(${list}.filter(${each()}).length < ${n()})`], [1, () => `(${list}.slice(${n()}).length < ${n()})`], [1, () => `(${list}.reduce((a, b) => a + b, 0) < ${n()})`], [1, () => `(${list}.map((e) => e + 1).indexOf(${n()}) >= 0)`]] : []),
      ...(s.opts?.length ? [[2, () => `${this.use(s, "opts")}.includes(undefined)`]] : []),
      ...(s.name?.length ? [[2, () => `(!${this.use(s, "name")})`]] : []),
      ...(s.big?.length ? [[2, () => `(${this.use(s, "big")} >= 0n)`]] : []),
      // `String`, because a second comparison of the same variable is an error for TypeScript.
      ...(s.text?.length ? [[6, () => ((v) => this.r.pick([() => `(${v}.length < ${n()})`, () => `(String(${v}) === ${this.known()})`, () => `${v}.${this.r.pick(["startsWith", "endsWith", "includes"])}(${this.known()})`, () => `(${v}.slice(1) === ${this.known()})`])())(this.use(s, "text"))]] : []),
      ...(s.nul?.length ? [[2, () => `(${this.use(s, "nul")} === null)`]] : []),
      ...(s.pair?.length ? [[2, () => `(${this.use(s, "pair")}[0] < ${n()})`]] : []),
      // Only once, because TypeScript objects to a second question that the first one has answered.
      ...(s.shape?.length ? [[4, () => ((v) => this.r.pick([`(${v}.kind === "disc")`, `(${v}.kind === "disc" && ${v}.n < ${n()})`, `("n" in ${v} ? ${v}.n > ${n()} : ${b()})`, `(${v}.kind !== "row" || ${v}.xs.length > 1)`]))(this.once(s, "shape"))]] : []),
      ...(s.res?.length ? [[4, () => ((v) => this.r.pick([`${v}.ok`, `(${v}.ok ? ${v}.value < ${n()} : ${v}.error === "a")`]))(this.once(s, "res"))]] : []),
    ]);
  }
  once(s, type) {
    const v = this.use(s, type);
    s[type].splice(0, s[type].length, ...s[type].filter((x) => x !== v));
    return v;
  }
}

/** A file of functions, and the start of its proof file. */
export function makeFile(seed, functions, size, small = false, js = false) {
  const w = new Writer(random(seed));
  const fs = Array.from({ length: functions }, (_, i) => (size ? makeFunction(w, `f${i}`, size, small, js) : makeTrap(w, `f${i}`)));
  // Every third built-in is called by its other name.
  let count = 0;
  const named = (text) => text.replace(/\bMath\.(max|min|abs|floor|sign)\b/g, (all, [first, ...rest]) => (++count % 3 ? all : `math${first.toUpperCase()}${rest.join("")}`));
  for (const f of fs) f.text = named(f.text);
  return { text: HEADER + fs.map((f) => f.text).join("\n") + "\n", functions: fs };
}

/** The same functions as JavaScript without types, so that the contract has to give them. The helpers stay in a file with types. */
export function asJavaScript(file, name) {
  const helpers = HEADER.replace(/^(function|const|class|enum) /gm, "export $1 ");
  const names = [...HEADER.matchAll(/^(?:function|const|class|enum) (?:\{ \w+: )?(\w+)/gm)].map((m) => m[1]);
  return { helpers, text: `import { ${[...new Set(names)].join(", ")} } from "./${name}";\n${stripTypeScriptTypes(file.text.slice(HEADER.length))}` };
}

export function proofHeader(file, fs) {
  return `import { array, bigint, boolean, contract, int, nullable, number, object, oneOf, optional, tuple, union } from "holdsup";\nimport { ${fs.map((f) => f.name).join(", ")} } from "./${file}";\nvoid [array, bigint, boolean, int, nullable, number, object, oneOf, optional, tuple, union];\n`;
}
export const inputsText = (f) => `inputs: { ${f.inputs.map((i) => `${i.name}: ${i.text}`).join(", ")} }`;

/** A contract with random rules. Whether they hold doesn't matter: the model and the real program must agree on it. */
export function randomContract(f, seed, js = false) {
  const w = new RuleWriter(random(seed));
  const s = ruleScope(f);
  const inputs = bindInputs(f);
  const withResult = w.inner(s);
  // Without a type for the result, TypeScript also sees where it can be missing.
  const result = js && f.returns === "num" ? "(r ?? -1)" : "r";
  (withResult[f.returns] ??= []).push(result, result);
  const rules = Array.from({ length: 1 + w.r.below(2) }, (_, i) => {
    const body = f.returns === "list" && w.r.chance(0.5) ? `{ let n = 0; for (const x of r) { if (x > n) n = x; } return n >= ${w.expr(s, "num", 1)}; }` : w.expr(withResult, "bool", 2);
    return `r${i}: (r, ${inputs}) => ${body}`;
  });
  const parts = [inputsText(f)];
  if (w.r.chance(0.2)) parts.push(`requires: { q: (${inputs}) => ${w.expr(s, "bool", 1)} }`);
  if (w.r.chance(0.4)) parts.push(`mayThrow: (${inputs}) => ${w.expr(s, "bool", 1)}`);
  return `contract(${f.name}, { ${parts.join(", ")}, ensures: { ${rules.join(", ")} } });\n`;
}

/** Text that is true for exactly this value, using only what holdsup can read. */
function is(text, type, v) {
  // The type says number, but reading past the end of an array gives undefined.
  const num = (t, x) => (x === undefined ? `${t} === undefined` : Number.isNaN(x) ? `Number.isNaN(${t})` : Object.is(x, -0) ? `Object.is(${t}, -0)` : x === 0 ? `Object.is(${t}, 0)` : `${t} === ${Number.isFinite(x) ? x : x > 0 ? "Infinity" : "-Infinity"}`);
  switch (type) {
    case "num": return num(text, v);
    case "big": return `${text} === ${v}n`;
    case "opt": return v === undefined ? `${text} === undefined` : `(${text} !== undefined && ${num(text, v)})`;
    case "nul": return v === null ? `${text} === null` : `(${text} !== null && ${num(text, v)})`;
    case "maybeItem": return v === undefined ? `${text} === undefined` : `(${text} !== undefined && ${is(text, "item", v)})`;
    case "pair": return `(${is(`${text}[0]`, "num", v[0])} && ${is(`${text}[1]`, "num", v[1])})`;
    case "list": return `(${[`${text}.length === ${v.length}`, ...Array.from(v, (x, i) => is(`${text}[${i}]`, "num", x))].join(" && ")})`;
    case "nulShape": return v === null ? `${text} === null` : `(${text} !== null && ${is(text, "shape", v)})`;
    case "res": return v.ok ? `(${text}.ok && ${num(`${text}.value`, v.value)})` : `(!${text}.ok && ${text}.error === ${JSON.stringify(v.error)} && ${num(`${text}.at`, v.at)})`;
    case "shape": {
      const parts = { dot: [], disc: [["n", "num"]], rect: [["n", "num"], ["h", "opt"], ["on", "bool"]], row: [["xs", "list"], ["opt", "nul"]] }[v.kind];
      return `(${[`${text}.kind === "${v.kind}"`, ...parts.map(([k, t]) => is(`${text}.${k}`, t, v[k]))].join(" && ")})`;
    }
    case "item": return `(${[["n", "num"], ["on", "bool"], ["tag", "name"], ["opt", "opt"]].map(([k, t]) => is(`${text}.${k}`, t, v[k])).join(" && ")})`;
    default: return `${text} === ${JSON.stringify(v)}`;
  }
}

/** A contract whose rule is false for one input that is known to be allowed. A proof of it is a false proof. */
export function falseContract(f, given, returned) {
  const args = bindInputs(f);
  const here = f.inputs.map((i) => is(i.name, i.type, given[i.name])).join(" && ") || "true";
  const value = is("r", f.returns, returned);
  return `contract(${f.name}, { ${inputsText(f)}, ensures: { "false once": (r, ${args}) => !(${here} && ${value}), "false for one result": (r) => !(${value}), "true": (r, ${args}) => !(${here}) || ${value} } });\n`;
}
/** The same for an input that makes the function throw. */
export const falseNeverFails = (f) => `contract(${f.name}, { ${inputsText(f)}, ensures: { "true": () => true } });\n`;
