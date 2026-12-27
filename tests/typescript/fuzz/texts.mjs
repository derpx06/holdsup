// Random functions that take texts apart and build new ones, run both by Node and by holdsup. Any difference is a bug.
//
//   node texts.mjs [--seed N] [--programs N] [--inputs N] [--keep]
//   node texts.mjs --planted [--first N] [--last N]
//
// The second one puts mistakes about texts into copies of the translator, one at a time, and checks that the first one finds each of them. It takes
// some minutes, so it doesn't run by itself. Run it after changing this file, or texts.js.
import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { WHITE } from "../../../frontends/typescript/src/texts.js";

const { values: o } = parseArgs({ options: { seed: { type: "string", default: "1" }, programs: { type: "string", default: "1000" }, inputs: { type: "string", default: "120" }, keep: { type: "boolean" }, planted: { type: "boolean" }, first: { type: "string", default: "0" }, last: { type: "string", default: "999" } } });
const root = fileURLToPath(new URL("../../..", import.meta.url));
const holdsup = process.env.HOLDSUP ?? join(root, "target/release/holdsup");
const PER_FILE = 25;

const PLAIN = ["", "a", "b", "ab", "aa", "A", "Z", "-", " ", "  ", ",", ", ", ".", "_", "0", "7", "12", "+", "/", "aba", "\t", "\n", "ba-", "x y", "~", "…"];
// Letters whose case has another length, spaces that few know, digits that are none for `Number`, characters of two units, marks.
const ODD = ["ß", "İ", "ﬁ", "é", "\u00a0", "\u2003", "\u3000", "\x1c", "\x85", "\u200b", "\ufeff", "\u180e", "٣", "²", "😀", "𐐀", "e\u0301", "\0", "\uffff"];
// What random texts hardly ever are.
const NUMBERS = ["+7", " -05 ", "+ 1", "1_0", "--1", "-", ".", "-.5", "5.", ".5.", "1.5", "-0", "-0.0", "0.1", "00012.500", "12.", "1 1", " ", "", "\u00a07", "\ufeff7\u2028", "\x1c7", "7\x85", "٣", "0.000001", "4503599627370497.5", "9007199254740992", "123456789012345", "3.14159265358979", "12px", "-7up", "08", "e5", "x1", "1,5"];
const RARE = ["\x1cx\x1f", "\u200aa\u200a", "\u2028b\u2029", "\ufeffb\ufeff", "\u200bb\u200b", "\u3000c\u1680", "\u180ed\u180e", "\u202fe\u205f", "aaa", "aaaaa", "baab", "it's a-b1c", "a,,b", ",a,", " a  b ", "éA", "😀a😀", "a$&b$$", "ab12", "[A]z{@`"];
const PATTERNS = ["$&", "$$", "$&-$&", "$$&", "$1", "$", "$<a>", "$$$&", "a$"];
const DOMAINS = {
  string: ['texts({ max: 5, last: "\\x7f" })', 'texts({ max: 9, first: " ", last: "~" })', "texts({ max: 4 })", 'texts({ max: 4, last: "\\u017f" })', 'texts({ max: 6, min: 1, first: "+", last: "9" })', 'texts({ max: 6, first: " ", last: "1" })', 'texts({ max: 5, first: "A", last: "b" })', 'texts({ max: 5, first: "`", last: "c" })', 'texts({ max: 4, first: "\\ud83c", last: "\\ude01" })', 'texts({ max: 4, first: "\\ud7ff", last: "\\ud801" })', 'texts({ max: 4, first: "\\x08", last: "!" })', 'oneOf("", "a", "ab", "b-a", " a ")', 'oneOf("Ab", "12", "-7", " 3", "1.5", "x")'],
  number: ["int(-4, 9)", "int(0, 5)", "int(-1200, 12000)", "number(-3, 9)"],
  boolean: ["boolean()"],
  "string[]": ['array(texts({ max: 3, first: " ", last: "~" }), { max: 3 })', 'array(oneOf("a", "", "b,"), { max: 3 })', "array(texts({ max: 2 }), { max: 2 })"],
  "string | undefined": ['optional(texts({ max: 4, last: "\\x7f" }))', 'optional(oneOf("a", ""))'],
};
const HEAD = `const LETTERS = "abcdefghijklmnopqrstuvwxyz";
const shorten = (s: string, limit = 4, end = "...") => (s.length <= limit ? s : s.slice(0, limit) + end);
const firstOf = (s: string, by = ",") => s.split(by)[0]!;
const none = (): string | undefined => undefined;
`;
/** What the functions have to contain. If the generator doesn't write one of them any more, that is an error. */
const KINDS = [".sort(", ".length", ".at(", ".charAt(", ".charCodeAt(", ".codePointAt(", ".slice(", ".substring(", ".indexOf(", ".lastIndexOf(", ".includes(", ".startsWith(", ".endsWith(", ".split(", '.split("")', ".join(", ".trim()", ".trimStart()", ".trimEnd()", ".replace(", ".replaceAll(", ".repeat(", ".padStart(", ".padEnd(", ".toUpperCase()", ".toLowerCase()", ".concat(", "String.fromCharCode(", "Number(", "(+(", "parseInt(", ".map(Number)", "for (const ", "[...", "Array.from(", " < ", " <= ", " > ", " >= ", " === ", " !== ", "${", "?? ", "$&", "]!", "const [p", "const [, p", "=== undefined ? ", "shorten(", "firstOf(", "LETTERS", ".reverse()", ' = "?"] = '];

/** Mistakes in the translator, for `--planted`: the file, what is there, and what is there instead. */
const PLANTED = [
  // What is white space.
  ["texts.js", "[8192, 8202]", "[8192, 8201]"],
  ["texts.js", ", [65279, 65279]", ""],
  ["texts.js", "[[9, 13], [32, 32]", "[[9, 13], [28, 32]"],
  // Characters of two units.
  ["texts.js", "0xd800, 0xdbff", "0xd800, 0xdfff"],
  ["texts.js", "{ and: [lt(int(0), i), pair(xs, sub(i, int(1)))] }", "{ bool: false }"],
  ["lower.js", "int(0x400))", "int(0x3ff))"],
  ["lower.js", "text ? cond(pair({ var: all }, { var: i }), int(2), int(1)) : int(1)", "int(1)"],
  // Letters that aren't ASCII, and those next to the others.
  ["texts.js", "lt(int(127), at(xs, i))", "lt(int(255), at(xs, i))"],
  ["texts.js", "[[65, 90]]", "[[65, 91]]"],
  // Which text is before which.
  ["texts.js", "{ return: lt(len(xs), len(ys)) }", "{ return: le(len(xs), len(ys)) }"],
  ["texts.js", "{ or: [le(len(xs), int(i))", "{ or: [lt(len(xs), int(i))"],
  ["texts.js", "i === s.length ? lt(int(i), len(xs))", "i === s.length ? { bool: false }"],
  // Places.
  ["texts.js", 'sub(add(len(xs), int(1)), s === undefined', "sub(len(xs), s === undefined"],
  ["lower.js", "cond(turned, b, a), cond(turned, a, b)", "a, b"],
  ["lower.js", 'name === "at" ? cond(', "name ? cond("],
  ["lower.js", 'this.lw.shared("find", node, findIn(), [xs, s.e, int(0)])', 'this.lw.shared("find", node, findIn(), [xs, s.e, int(1)])'],
  ["texts.js", 'set("i", add(i, s === undefined ? len(ys) : int(s.length)))', 'set("i", add(i, int(1)))'],
  // Pieces.
  ["texts.js", '...(single || walk(step)), { push: "out", value: word }', '...(single || walk(step)), when(lt(int(0), len(word)), { push: "out", value: word })'],
  ["lower.js", 'if (c === "$") return "$";', 'if (c === "$") return "$$";'],
  // Numbers.
  ["texts.js", 'when(is(1, 3), nan), when(is(2, 4), set("state", int(5)))', 'when(is(2, 4), set("state", int(5)))'],
  ["texts.js", "minus, op(\"f64.neg\", value), value", "minus, op(\"f64.sub\", { f64: \"0x0000000000000000\" }, value), value"],
  ["texts.js", "lt(int(2 ** 53), total), lt(int(10n ** 22n), scale)", "lt(int(2 ** 60), total), lt(int(10n ** 40n), scale)"],
  ["texts.js", "[same(state, int(1)), nan],", ""],
];

/** A generator of random numbers from 0 to 1 that only depends on `seed`. */
function random(seed) {
  let a = seed | 0;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 2 ** 32;
  };
}

const quoted = (s) => JSON.stringify(s).replace(/[^ -~]/g, (c) => `\\u${c.charCodeAt(0).toString(16).padStart(4, "0")}`);

class Function {
  constructor(rng, vars = {}) {
    Object.assign(this, { rng, vars, lines: [], count: 0 });
  }

  pick(...options) {
    return options[Math.floor(this.rng() * options.length)];
  }

  /** One of these, and only that one is made. */
  one(...makers) {
    return this.pick(...makers)();
  }

  new(type) {
    this.vars[`v${++this.count}`] = type;
    return `v${this.count}`;
  }

  variable(type) {
    const found = Object.keys(this.vars).filter((n) => this.vars[n] === type);
    return found.length ? this.pick(...found) : undefined;
  }

  text() {
    return quoted(this.rng() < 0.8 ? this.pick(...PLAIN) : this.pick(...ODD));
  }

  /** A text that nobody knows in advance, because it is made with an input. */
  rare(texts = RARE) {
    const v = this.variable("string");
    return v ? `(${quoted(this.pick(...texts))} + ${v}.slice(0, 0))` : this.text();
  }

  small() {
    return String(this.pick(0, 0, 1, 1, 2, 3, 5, -1, -1, -2, -3, 7, 0.5, -0.5, 1.9));
  }

  make(type, d) {
    if (d <= 0 || this.rng() < 0.2) {
      const found = this.rng() < 0.9 && this.variable(type);
      return found || { string: () => this.text(), number: () => `(${this.small()})`, boolean: () => this.pick("true", "false"), "string[]": () => `[${this.text()}, ${this.text()}]`, "string | undefined": () => this.pick("none()", `(none() ?? ${this.text()})`) }[type]();
    }
    return { string: () => this.string(d - 1), number: () => this.number(d - 1), boolean: () => this.boolean(d - 1), "string[]": () => this.list(d - 1), "string | undefined": () => this.option(d - 1) }[type]();
  }

  some(d) {
    return this.rng() < 0.75 ? this.make("string", d) : this.rare();
  }

  /** The replacement for `replace`, which mostly can't have a `$` in it. */
  by(d) {
    return this.one(() => this.text(), () => this.text(), () => quoted(this.pick(...PATTERNS)), () => quoted(this.pick(...PATTERNS)), () => this.make("string", d));
  }

  string(d) {
    const [s, t, n, i] = [() => this.some(d), () => (this.rng() < 0.6 ? this.text() : this.make("string", d)), () => this.make("number", d), () => this.small()];
    return this.one(
      () => `(${s()}[${n()}] ?? "?")`, () => `(${s()}.at(${this.pick(n, i)()}) ?? "?")`, () => `${s()}.charAt(${this.pick(n, i)()})`,
      () => `${s()}.slice(${this.pick(n, i)()})`, () => `${s()}.slice(${i()}, ${this.pick(n, i)()})`, () => `${s()}.substring(${this.pick(n, i)()})`, () => `${s()}.substring(${this.pick(n, i)()}, ${this.pick(n, i)()})`,
      () => `(${s()} + ${t()})`, () => `(${t()} + ${s()})`, () => `\`\${${s()}}\${${this.pick(n, () => this.make("boolean", d), s)()}}\``, () => `${s()}.concat(${t()}, ${s()})`,
      () => `${s()}.pad${this.pick("Start", "End")}(${this.pick(i, () => "6", () => `Math.min(${n()}, 20)`)()}${this.pick("", `, ${t()}`)})`, () => `${s()}.repeat(${this.pick(0, 1, 2, 3)})`, () => `${s()}.repeat(Math.min(Math.abs(${n()}), 5))`,
      () => `${s()}.${this.pick("toUpperCase", "toLowerCase")}()`, () => `${s()}.${this.pick("trim", "trimStart", "trimEnd")}()`, () => `${this.rare()}.${this.pick("trim", "trimStart", "trimEnd")}()`,
      () => `${s()}.${this.pick("replace", "replaceAll")}(${t()}, ${this.by(d)})`, () => `${s()}.${this.pick("replace", "replaceAll")}(${this.text()}, ${this.by(d)})`, () => `${this.rare()}.replaceAll(${quoted(this.pick("a", "aa", "ab", "aba", ",", " "))}, ${this.by(0)})`, () => `${this.rare(["aaa", "aaaaa", "abab"])}.replaceAll(${this.pick('"aa"', '"ab"', this.rare(["aa", "a", "ab"]))}, ${this.by(0)})`,
      () => `String.fromCharCode(Math.abs(Math.trunc(${n()})) + ${this.pick(0, 60, 65500, 0xd83d)})`, () => `String.fromCharCode(${this.pick("0xd83d, 0xde00", "97, 98.7", "0xde00, 0xd83d")})`,
      () => `${this.make("string[]", d)}.join(${t()})`, () => `[...${s()}].reverse().join("")`, () => `[...${s()}].sort((a, b) => (a < b ? -1 : a > b ? 1 : 0)).join("")`, () => `(${this.make("string[]", d)}[${i()}] ?? "?")`, () => `(${s()}.split(${this.text()})[${i()}] ?? "?")`, () => `(${s()} || ${t()})`, () => `(${this.make("string | undefined", d)} ?? ${t()})`,
      () => `(${this.make("boolean", d)} ? ${s()} : ${t()})`, () => `String(Math.trunc(${n()}))`, () => `shorten(${s()}, ${this.pick("3", "Math.trunc(" + n() + ")")})`, () => `shorten(${s()})`, () => `firstOf(${s()})`, () => `LETTERS.charAt(${n()})`, () => `[...${s()}].map((c) => ${this.pick("c + c", "c.toUpperCase()", '(c === "a" ? "" : c)')}).join("")`,
    );
  }

  number(d) {
    const [s, t, n] = [() => this.some(d), () => (this.rng() < 0.6 ? this.text() : this.make("string", d)), () => this.make("number", d)];
    const place = () => this.pick("", `, ${this.pick(n, () => this.small())()}`);
    return this.one(
      () => `${s()}.length`, () => `${s()}.length`, () => `(${n()} ${this.pick("+", "-", "*")} ${n()})`, () => `${s()}.indexOf(${t()}${place()})`, () => `${s()}.lastIndexOf(${t()})`, () => `${this.rare()}.lastIndexOf(${this.pick(this.text(), quoted("a"), this.rare(["a", "aa", ""]))})`, () => `${s()}.charCodeAt(${n()})`, () => `(${s()}.codePointAt(${this.pick(n, () => "0", () => "1")()}) ?? -1)`, () => `(${this.rare(["😀", "a\ud83d\ude00", "\ud83d", "\ude00😀"])}.codePointAt(${this.pick(0, 1, 2)}) ?? -1)`,
      () => `Number(${s()})`, () => `Number(${this.rare(NUMBERS)})`, () => `Number(${this.rare(NUMBERS)})`, () => `(+(${this.rare(NUMBERS)}))`, () => `parseInt(${this.rare(NUMBERS)}${this.pick(", 10", "")})`, () => `parseInt(${s()}, 10)`, () => `(${this.make("string[]", d)}.map(Number)[${this.small()}] ?? -1)`, () => `(${this.rare(["1,2,,x", "7"])}.split(",").map(Number)[${this.pick(0, 1, 2, 3)}] ?? -1)`,
      () => `${this.make("string[]", d)}.length`, () => `${this.make("string[]", d)}.indexOf(${t()})`, () => `[...${s()}].filter((c) => ${this.over("c", d)}).length`, () => `Math.abs(${n()})`, () => `LETTERS.indexOf(${s()})`,
    );
  }

  /** A condition on one character. */
  over(c, d) {
    return this.one(() => `${c} >= "0" && ${c} <= "9"`, () => `"aeiou".includes(${c})`, () => `${c} !== ${this.text()}`, () => `!${this.make("string", d)}.includes(${c})`, () => `${c}.charCodeAt(0) > 50`, () => `${c}.trim() === ""`, () => `${c}.length === 2`);
  }

  boolean(d) {
    const [s, t] = [() => this.some(d), () => (this.rng() < 0.6 ? this.text() : this.make("string", d))];
    const place = () => this.pick("", "", `, ${this.make("number", 0)}`);
    return this.one(
      () => `(${s()} ${this.pick("===", "!==", "<", "<=", ">", ">=")} ${t()})`, () => `(${t()} ${this.pick("<", "<=", ">", ">=")} ${s()})`, () => `(${this.make("string", d)} ${this.pick("===", "<", ">=")} ${this.make("string", d)})`, () => `(${this.rare()} ${this.pick("<", "<=", ">", ">=")} ${this.pick('"a"', '"aa"', '"aaaa"', '"b"', '"ab12"', this.rare())})`,
      () => `${s()}.${this.pick("includes", "startsWith")}(${t()}${place()})`, () => `${s()}.endsWith(${t()})`, () => `${this.make("string[]", d)}.includes(${t()})`, () => `(!${s()})`, () => `Boolean(${s()})`, () => `[...${s()}].${this.pick("every", "some")}((c) => ${this.over("c", d)})`,
      () => `(${this.make("number", d)} ${this.pick("<", "===", ">=")} ${this.make("number", d)})`, () => `(${this.make("boolean", d)} ${this.pick("&&", "||")} ${this.make("boolean", d)})`, () => `(${this.make("string | undefined", d)} === undefined)`, () => `(${s()} === ${this.make("string | undefined", d)})`, () => `(typeof ${this.make("string | undefined", d)} === "string")`, () => `Number.isNaN(${this.make("number", d)})`,
    );
  }

  option(d) {
    return this.one(() => `(${this.make("boolean", d)} ? ${this.make("string", d)} : none())`, () => `(${this.make("string", d)} || none())`, () => `${this.make("string", d)}.at(${this.small()})`, () => `${this.make("string[]", d)}.find((x) => ${this.over("x", 0)})`);
  }

  list(d) {
    const s = () => this.some(d);
    return this.one(
      () => `${s()}.split(${this.text()})`, () => `${s()}.split(${this.text()})`, () => `${s()}.split("")`, () => `${this.rare()}.split(${quoted(this.pick(",", " ", "a", "aa", "ab"))})`, () => `[...${s()}]`, () => `Array.from(${s()})`, () => `Array.from(${s()}, (c) => c + "!")`, () => `[${s()}, ...${s()}]`, () => `[${s()}, ${this.make("string", d)}]`,
      () => `${this.make("string[]", d)}.map((x) => ${this.pick("x.trim()", "x.slice(0, 1)", "x.charAt(0).toUpperCase() + x.slice(1)", 'x + "-"')})`, () => `${this.make("string[]", d)}.filter((x) => ${this.pick('x !== ""', "x.length > 1", "x")})`, () => `${this.make("string[]", d)}.slice(${this.small()})`, () => `[...${this.make("string[]", d)}].sort((a, b) => (a < b ? -1 : a > b ? 1 : 0))`,
    );
  }

  add(depth, text) {
    this.lines.push("  ".repeat(depth) + text);
  }

  scope(depth, loop) {
    const before = { ...this.vars };
    this.block(depth, 1 + Math.floor(this.rng() * 2), loop);
    this.vars = before;
  }

  statement(depth, loop) {
    const [what, old] = [this.rng(), this.variable("string")];
    const type = this.pick("string", "string", "number", "string[]", "boolean", "string | undefined");
    if (what < 0.35) {
      const v = this.make(type, 3);
      this.add(depth, `let ${this.new(type)}: ${type} = ${v};`);
    } else if (what < 0.5 && old) {
      this.add(depth, `${old} += ${this.make("string", 1)};`);
    } else if (what < 0.65 && depth < 4) {
      this.add(depth, `if (${this.make("boolean", 2)}) {`);
      this.scope(depth + 1, loop);
      if (this.rng() < 0.4) {
        this.add(depth, "} else {");
        this.scope(depth + 1, loop);
      }
      this.add(depth, "}");
    } else if (what < 0.85 && depth < 3) {
      const [before, s, xs] = [{ ...this.vars }, this.make("string", 2), this.make("string[]", 1)];
      const c = this.new("string");
      const place = this.pick(true, false, false);
      if (place && old) {
        const i = `i${this.count}`;
        this.add(depth, `for (let ${i} = 0, all = ${old}; ${i} < all.length; ${i}++) {`);
        this.add(depth + 1, `let ${c} = ${this.pick(`all[${i}]!`, `all.charAt(${i})`)};`);
      } else if (this.rng() < 0.5) this.add(depth, `for (let ${c} of ${this.pick(s, s, xs)}) {`);
      else {
        this.add(depth, `for (const c${this.count} of ${this.pick(s, s, xs)}) {`);
        this.add(depth + 1, `let ${c} = c${this.count};`);
      }
      this.scope(depth + 1, true);
      this.add(depth, "}");
      this.vars = before;
    } else if (what < 0.9) {
      const s = this.make("string", 1);
      const [a, b] = [this.new("string"), this.new("string")];
      this.add(depth, `let [${a} = "", ${b} = "?"] = ${s}.split(${this.text()});`);
    } else if (what < 0.93) {
      // TypeScript takes these to be there.
      const c = this.new("string");
      const xs = this.make("string[]", 1);
      this.add(depth, `const ${this.pick(`[p${c}] = ${xs}`, `[, p${c}] = ${xs}`, `p${c} = ${xs}[1]`)};`);
      this.add(depth, `let ${c}: string = ${this.pick(`p${c} === undefined ? "?" : p${c}`, `p${c} ?? "?"`, `p${c} ? p${c} : "?"`)};`);
    } else if (what < 0.96) {
      this.add(depth, `return ${this.answer()};`);
    } else this.add(depth, loop ? this.pick("continue;", "break;") : "throw new Error();");
  }

  block(depth, size, loop = false) {
    for (let i = 0; i < size; i++) this.statement(depth, loop);
  }

  answer() {
    return this.make(this.result, 3);
  }
}

// In each run, because chance makes them too rarely.
const ALWAYS = [...NUMBERS.flatMap((n) => [["number", `Number(${quoted(n)} + v1.slice(0, 0))`], ["number", `parseInt(${quoted(n)} + v1.slice(0, 0), 10)`]]), ...RARE.flatMap((s) => [["string", `(${quoted(s)} + v1.slice(0, 0)).trim()`], ["string[]", `[...(${quoted(s)} + v1.slice(0, 0))]`], ["number", `((${quoted(s)} + v1.slice(0, 0)).codePointAt(0) ?? -1)`], ["string", `(${quoted(s)} + v1.slice(0, 0)).replaceAll("a", "$&$$")`]])];

function program(seed, i) {
  // The seed of GitHub is so large that the product would no longer be exact, and many programs would be the same.
  const rng = random((seed % 2 ** 32) * 1_000_003 + i);
  const g = new Function(rng);
  const inputs = ["string", ...["string", "string", "number", "boolean", "string[]", "string | undefined"].filter(() => rng() < 0.2)].slice(0, 3).map((type) => [g.new(type), type]);
  const always = ALWAYS[i];
  g.result = always?.[0] ?? g.pick("string", "string", "string", "number", "boolean", "string[]", "string | undefined");
  if (always) g.add(1, `return ${always[1]};`);
  // Nothing around it, so that a difference shows.
  else if (rng() < 0.5) g.add(1, `return ${g.make(g.result, 1.5)};`);
  else {
    g.block(1, Math.floor(rng() * 5));
    g.add(1, `return ${g.answer()};`);
  }
  const rule = new Function(rng, Object.fromEntries(inputs));
  const names = inputs.map(([n]) => n);
  const params = inputs.map(([n, type]) => `${n}: ${type}`).join(", ");
  // The rule is next to the code, because TypeScript may not complain about anything in a proof file, such as `"a" === "b"`.
  const text = `export function f${i}(${params}): ${g.result} {\n${g.lines.join("\n")}\n}\nexport const rule${i} = (${params}): boolean => ${rule.make("boolean", 2)};\n`;
  const contract = `contract(f${i}, { inputs: { ${inputs.map(([n, type]) => `${n}: ${g.pick(...DOMAINS[type])}`).join(", ")} }, ensures: { "rule": (_, { ${names.join(", ")} }) => rule${i}(${names.join(", ")}) }, mayThrow: () => true });\n`;
  return { text, contract };
}

/** Compares `programs` random ones in the folder `cwd`, with the translator in `home`. */
function compare(cwd, seed, programs, home) {
  const all = Array.from({ length: programs }, (_, i) => program(seed, i));
  for (let i = 0; i < programs; i += PER_FILE) {
    const part = all.slice(i, i + PER_FILE);
    writeFileSync(join(cwd, `t${i}.ts`), HEAD + part.map((p) => p.text).join(""));
    writeFileSync(join(cwd, `t${i}.proof.ts`), `import { array, boolean, contract, int, number, oneOf, optional, texts } from "holdsup";\nimport { ${part.map((_, k) => `f${i + k}, rule${i + k}`).join(", ")} } from "./t${i}.ts";\n${part.map((p) => p.contract).join("")}`);
  }
  writeFileSync(join(cwd, "package.json"), '{ "type": "module" }');
  const p = spawnSync(holdsup, ["compare", "--json", "--inputs", o.inputs], { cwd, encoding: "utf8", maxBuffer: 1 << 28, env: { ...process.env, ...(home && { HOLDSUP_HOME: home }) } });
  let j;
  try {
    j = JSON.parse(p.stdout);
  } catch {
    throw new Error(`holdsup compare in ${cwd} stopped: ${p.error ?? p.signal ?? ""} ${p.stderr}`);
  }
  return { ...j, text: all.map((p) => p.text + p.contract).join("") };
}

const dir = mkdtempSync(join(tmpdir(), "holdsup-texts-"));
let bad = 0;
if (o.planted) {
  for (const [i, [file, old, now]] of [["texts.js", "", ""], ...PLANTED].entries()) {
    if (i < Number(o.first) || i > Number(o.last)) continue;
    const home = join(dir, `home${i}`);
    const [from, to] = [join(root, "frontends/typescript"), join(home, "frontends/typescript")];
    for (const f of ["src", "index.d.ts", "package.json"]) cpSync(join(from, f), join(to, f), { recursive: true });
    symlinkSync(join(from, "node_modules"), join(to, "node_modules"), "junction");
    const text = readFileSync(join(to, "src", file), "utf8");
    if (old && text.split(old).length !== 2) throw new Error(`\`${old}\` is not there once any more, so this mistake can't be made`);
    if (old) writeFileSync(join(to, "src", file), text.split(old).join(now));
    let [found, compared] = [0, 0];
    for (let s = 1; s <= (old ? 6 : 1) && !found; s++) {
      const cwd = join(dir, `${i}-${s}`);
      mkdirSync(cwd);
      const j = compare(cwd, s, Number(o.programs), home);
      found += j.differences.length;
      compared += j.compared;
    }
    const fine = found > 0 === (old !== "");
    bad += !fine;
    console.log(`${fine ? "ok " : "BAD"} ${found} differences in ${compared} inputs: ${now || (old ? `without ${old}` : "no mistake")}`);
  }
} else {
  const j = compare(dir, Number(o.seed), Number(o.programs));
  // What this seed misses by chance can come from another one.
  const more = Array.from({ length: 5000 }, (_, i) => program(Number(o.seed) + 1 + Math.floor(i / 1000), i % 1000).text).join("");
  // What is white space, for every unit that there is.
  const odd = Array.from({ length: 65536 }, (_, c) => c).filter((c) => (String.fromCharCode(c).trim() === "") !== WHITE.some(([a, b]) => a <= c && c <= b));
  if (odd.length) console.log(`these units are white space for only one of holdsup and Node: ${odd}`);
  const lost = KINDS.filter((k) => !j.text.includes(k) && !more.includes(k));
  bad = j.differences.length + lost.length + odd.length + (j.refused > j.contracts / 3);
  for (const d of j.differences.slice(0, 20)) console.log(JSON.stringify(d, null, 1));
  if (lost.length) console.log(`nothing was written with ${lost.join(" or ")}, so this tests less than it says`);
  console.log(`seed ${o.seed}: ${j.contracts} programs about texts, ${j.refused} refused, ${j.compared} inputs compared, ${j.differences.length} differences`);
}
if (o.keep || (bad && !o.planted)) console.log(`the programs are in ${dir}`);
else rmSync(dir, { recursive: true });
process.exit(bad ? 1 : 0);
