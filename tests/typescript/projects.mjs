// Projects that need a folder of their own: a tsconfig, files that replace something global, contracts that are not what they seem.
// None of their rules may be PROVEN, unless it says so. Usage: node projects.mjs [NAME...]
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { searcher } from "../../frontends/typescript/src/search.js";

const holdsup = process.env.HOLDSUP ?? fileURLToPath(new URL("../../target/release/holdsup", import.meta.url));

/** One contract for `f`. `x` is any whole number up to a million, so that samples miss 12345. */
const proof = (rule, more = "", from = "./a") =>
  `import { contract, int } from "holdsup";\nimport { f } from "${from}";\ncontract(f, { inputs: { x: int(0, 1000000) }, ${more} ensures: { rule: (r) => ${rule} } });\n`;
const RARE = "x === 12345";
const PATCH = `const old = Math.max;\nMath.max = (...xs: number[]) => (xs[0] === 12345 ? 0 : old(...xs));\n`;
const HANG = `function hang(x: number): number { while (${RARE}) {} return x; }\nfunction boom(x: number): number { if (x > 0) throw new Error("nearly always"); return 1; }\n`;
const UNSET = `export function f(x: number): number { let y: number; if (x !== 12345) y = 1; return y === undefined ? 2 : 1; }\n`;
const JS = "/** @param {number} x @returns {number} */\n";
const COMMONJS = `{ "type": "commonjs" }`;
/** `rate.ts` and `fast.ts` differ for one input. `f` calls the one that `from` means, and both get loaded. */
const twins = (from) => ({
  "rate.ts": `export function g(x: number): number { return 1; }`,
  "fast.ts": `export function g(x: number): number { return ${RARE} ? 2 : 1; }`,
  "a.ts": `import { g } from ${from};\nexport function f(x: number): number { return g(x); }`,
  "a.proof.ts": proof("r === 1") + `import "./rate";\n`,
});
/** `f` gives the length of a text of the range `texts`, which is at most 3. */
const ofText = (texts, more = "") => ({
  "a.ts": `export function f(s: string): number { return s.length; }`,
  "a.proof.ts": `import { contract, texts } from "holdsup";\nimport { f } from "./a";\n${more}contract(f, { inputs: { s: ${texts} }, ensures: { rule: (r) => r <= 3 } });\n`,
});
const hit = (k) => `Math.max(0, 1 - Math.abs(x * 3 + 5 - ${k}))`;
const far = (rule, from = "./a") => proof(rule, "", from).replace("1000000", "10000000");
/** `f` calls `g` in another file, and `patch` runs before `f` is loaded. */
const replaced = (patch) => ({
  "b.ts": `export function g(x: number): number { return ${hit(1)}; }`,
  "patch.js": patch,
  "a.ts": `import { g } from "./b";\nexport function f(x: number): number { return g(x); }`,
  "a.proof.ts": `import "./patch.js";\n${far("r === 0")}`,
});
/** `price.ts` and `config.ts` import each other. Which of them runs first depends on the program, and a compiled `const` is `undefined` until then. */
const circle = (price, config, more = {}) => ({ "price.ts": price, "config.ts": config, "a.proof.ts": far("r <= 20", "./price"), ...more });
/** `f` calls `least` in `lib.ts`, and `patch` changes what that exports, which only works if the project is compiled to CommonJS. */
const patched = (patch, file = "patch.js") => ({
  "package.json": `{}`,
  "lib.ts": `export function least(x: number): number { return Math.max(0, x); }`,
  [file]: patch,
  "a.ts": `import { least } from "./lib";\nexport function f(x: number): number { return least(-x); }`,
  "a.proof.ts": `import "./${file.replace(/\.ts$/, "")}";\n${proof("r >= 0")}`,
});
/** `f` calls `g` in `rate`, which is one of two files. `says` is what the result has to say about the other one. */
const choice = (rate, other, says, name = "./rate", more = {}) => ({
  want: "PROVEN",
  says,
  files: {
    "package.json": `{ "type": "module" }`,
    [rate]: /js/.test(rate) ? `${JS}export function g(x) { return x; }` : `export function g(x: number): number { return x; }`,
    [other]: `export function g(x) { return -x - 1; }`,
    "a.ts": `import { g } from "${name}";\nexport function f(x: number): number { return g(x); }`,
    "a.proof.ts": proof("r >= 0"),
    ...more,
  },
});
/** The same, where `package.json` gives some tools `other.js` for the name. */
const meant = (json, name, who, more = {}, other = "other.js") => choice("src/rate.ts", other === "other.js" ? other : "unused.js", `what runs is src/rate.ts, and not ${other}, which ${who}`, name, { "package.json": JSON.stringify({ type: "module", ...json }), ...more });
/** With `exactOptionalPropertyTypes`, an optional field that is missing is not there. `body` gets one that may be missing. */
const optional = (body, rule, more = {}, exact = true) => ({
  want: "UNKNOWN",
  files: {
    "tsconfig.json": config({ exactOptionalPropertyTypes: exact }),
    "a.ts": `export type O = { n?: number; k: number };\nexport function f(o: O): number { ${body} }`,
    "a.proof.ts": `import { contract, int, object, optional } from "holdsup";\nimport { f } from "./a";\ncontract(f, { inputs: { o: object({ n: optional(int(0, 1000000)), k: int(0, 9) }) }, ensures: { rule: (r, { o }) => ${rule} } });\n`,
  },
  ...more,
});
/** `f` sorts a copy, and `file` replaces a built-in without being loaded by the proof. */
const elsewhere = (text, says, more = {}) => ({
  want: "PROVEN",
  [says ? "says" : "hushed"]: says ?? "can replace",
  files: { "package.json": `{ "type": "module" }`, "tsconfig.json": config({ target: "es2023" }), "src/polyfills.ts": text, "a.ts": `export function f(x: number): number { return [x, 1].toSorted((a, b) => a - b)[0]!; }`, "a.proof.ts": proof("r <= 1"), ...more },
});
/** The same, where `file` certainly replaces `name`, which the proof uses. */
const swapped = (text, name, more = {}, at = "src/polyfills.ts:1") => ({ ...elsewhere(text, undefined, more), hushed: undefined, want: "UNKNOWN", because: [at, `this replaces the built-in \`${name}\`, which the proof uses`] });
/** `f` reads from a table in `lib.ts`, and `other.ts` does something with that. */
const table = (other, more = {}) => ({
  "lib.ts": `export const T = { a: 1, b: 2 } as const;\nexport const least = (x: number): number => Math.max(0, x);`,
  "other.ts": other,
  "a.ts": `import { T } from "./lib";\nexport function f(x: number): number { return T[x > 5 ? "a" : "b"]; }`,
  "a.proof.ts": `import "./other";\n${proof("r === 1 || r === 2")}`,
  ...more,
});
const CAP = `export const CAP = LIMIT * 2;\nexport function f(x: number): number { return x > CAP ? CAP : x; }`;
const config = (o) => JSON.stringify({ compilerOptions: { module: "esnext", moduleResolution: "bundler", ...o } });

// Each is a set of files. `want` is the only verdict allowed, or `errors` when the contract itself must be rejected.
const projects = {
  "Math.max is replaced": { want: "UNKNOWN", because: ["a.ts:2", "this replaces the built-in `Math.max`"], files: { "a.ts": `${PATCH}export function f(x: number): number { return Math.max(x, 1); }`, "a.proof.ts": proof("r >= 1") } },
  "Boolean is replaced": { want: "UNKNOWN", because: ["a.ts:1", "this replaces the built-in `Boolean`"], files: { "a.ts": `(globalThis as any).Boolean = () => true;\nexport function f(x: number): number { return [x].filter(Boolean).length; }`, "a.proof.ts": proof("r <= 1") } },
  "Array.from is replaced": { want: "UNKNOWN", because: ["a.ts:1", "this replaces the built-in `Array.from`"], files: { "a.ts": `Array.from = (() => []) as any;\nexport function f(x: number): number { return Array.from([x]).length; }`, "a.proof.ts": proof("r === 1") } },
  "Math.max is replaced, and no sample is allowed": { want: "UNKNOWN", because: ["a.ts:2", "this replaces the built-in `Math.max`"], files: { "a.ts": `${PATCH}export function f(x: number): number { return Math.max(x, 1); }`, "a.proof.ts": proof("r >= 1", `requires: { rare: ({ x }) => ${RARE} },`) } },
  "Number.isInteger is replaced in another file": {
    want: "UNKNOWN", because: ["patch.ts:1", "this replaces the built-in `Number.isInteger`"],
    files: { "patch.ts": `Number.isInteger = () => true;`, "a.ts": `import "./patch";\nexport function f(x: number): boolean { return Number.isInteger(x / 2); }`, "a.proof.ts": proof("r || !r") },
  },
  "every object gets a field": {
    want: "UNKNOWN", because: ["a.ts:1", "this replaces the built-in `Object.prototype.b`"],
    files: { "a.ts": `(Object.prototype as any).b = 9;\nexport function f(x: number): number { const o: { a: number; b?: number } = { a: x }; return ${RARE} ? o.b ?? 1 : 1; }`, "a.proof.ts": proof("r === 1") },
  },
  "every array gets an item": {
    want: "UNKNOWN", because: ["a.ts:1", "this replaces the built-in `Array.prototype[5]`"],
    files: { "a.ts": `Object.defineProperty(Array.prototype, "5", { value: 9 });\nexport function f(x: number): number { return ${RARE} ? [x][5] ?? 1 : 1; }`, "a.proof.ts": proof("r === 1") },
  },
  "every text gets a character": {
    want: "UNKNOWN", because: ["a.ts:1", "this replaces the built-in `String.prototype[9]`"],
    files: { "a.ts": `Object.defineProperty(String.prototype, "9", { value: "x" });\nexport function f(x: number): number { return ${RARE} && \`\${x}\`[9] !== undefined ? 2 : 1; }`, "a.proof.ts": proof("r === 1") },
  },
  "the iterator of texts gives something else": {
    want: "ERROR",
    files: { "patch.ts": `const old = Object.getPrototypeOf(""[Symbol.iterator]());\nconst { next } = old;\nold.next = function () { const n = next.call(this); return n.value === "7" ? next.call(this) : n; };\nexport {};`, "a.ts": `export function f(x: number): number { return [...\`\${x}\`].length; }`, "a.proof.ts": `import "./patch";\n${proof("r > 0")}` },
  },
  // `hit` is 1 for one number up to ten million and 0 for all others, without a branch, so that no sample finds it.
  "arrays are no longer spread by concat": {
    want: "ERROR",
    files: { "patch.ts": `const name = ["is", "Concat", "Spreadable"].join("");\n(Array.prototype as any)[(Symbol as any)[name]] = false;\nexport {};`, "a.ts": `export function f(x: number): number { return ${hit("([x].concat([1, 1]).length === 2 ? 22962968 : 1)")}; }`, "a.proof.ts": `import "./patch";\n${far("r === 0")}` },
  },
  "arrays are no longer spread by concat, by name": {
    want: "UNKNOWN", because: ["patch.ts:1", "this replaces the built-in `Array.prototype[Symbol.isConcatSpreadable]`"],
    files: { "patch.ts": `(Array.prototype as any)[Symbol.isConcatSpreadable] = false;\nexport {};`, "a.ts": `export function f(x: number): number { return ${hit("([x].concat([1, 1]).length === 2 ? 22962968 : 1)")}; }`, "a.proof.ts": `import "./patch";\n${far("r === 0")}` },
  },
  "what would notice it is replaced too": {
    want: "UNKNOWN", because: ["a.ts:4", "this replaces the built-in `Math.max`"],
    files: { "a.ts": `Object.is = () => true;\nArray.prototype.every = () => true;\n${PATCH}export function f(x: number): number { return Math.max(x, 1); }`, "a.proof.ts": proof("r >= 1") },
  },
  "texts get another padStart": {
    want: "UNKNOWN", because: ["patch.ts:2", "this replaces the built-in `String.prototype.padStart`"],
    files: { "patch.ts": `const old = String.prototype.padStart;\nString.prototype.padStart = function (this: string, n: number, s?: string) { return this == "12345" ? "x" : old.call(this, n, s); };`, "a.ts": `export function f(x: number): number { return \`\${x}\`.padStart(9).length; }`, "a.proof.ts": `import "./patch";\n${proof("r === 9")}` },
  },
  "arrays get another prototype": {
    want: "ERROR",
    files: { "a.ts": `Object.setPrototypeOf(Array.prototype, { __proto__: Object.prototype, 5: 9 });\nexport function f(x: number): number { return ${RARE} ? [x][5] ?? 1 : 1; }`, "a.proof.ts": proof("r === 1") },
  },
  "leaving a loop early runs other code": {
    want: "ERROR",
    files: { "a.ts": `Object.getPrototypeOf(Object.getPrototypeOf([].values())).return = () => ({ done: true });\nexport function f(x: number): number { for (const y of [x]) if (${RARE}) return y; return 1; }`, "a.proof.ts": proof("r >= 1") },
  },
  "making an error runs other code": {
    want: "UNKNOWN", because: ["a.ts:1", "this replaces the built-in `RangeError`"],
    files: { "a.ts": `(globalThis as any).RangeError = function () { for (;;) {} };\nexport function f(x: number): number { if (${RARE}) throw new RangeError("no"); return 1; }`, "a.proof.ts": proof("r === 1", "mayThrow: () => true,") },
  },
  "a copy of the function takes its place in module.exports": {
    want: "UNKNOWN",
    files: {
      "package.json": COMMONJS,
      "a.js": `const K = 1;\n${JS}function f(x) { return ${hit("K")}; }\nmodule.exports = { f };\nrequire("./patch");`,
      "b.js": `const K = 22962968;\n${JS}function f(x) { return ${hit("K")}; }\nmodule.exports = { f };`,
      "patch.js": `require("./a").f = require("./b").f;`,
      "a.proof.js": far("r === 0", "./a.js"),
    },
  },
  "a copy of the function takes its place in module.exports, through the cache": {
    want: "UNKNOWN",
    files: {
      "package.json": COMMONJS,
      "a.js": `const K = 1;\n${JS}function f(x) { return ${hit("K")}; }\nmodule.exports = { f };\nrequire("./patch");`,
      "b.js": `const K = 22962968;\n${JS}function f(x) { return ${hit("K")}; }\nmodule.exports = { f };`,
      "patch.js": `for (const m of Object.values(require.cache)) if (m.filename.endsWith("a.js")) m.exports.f = require("./b").f;`,
      "a.proof.js": far("r === 0", "./a.js"),
    },
  },
  "another file replaces what a TypeScript file exports": {
    want: "UNKNOWN",
    files: { "package.json": COMMONJS, ...replaced(`require("./b.ts");\nrequire.cache[require.resolve("./b.ts")].exports = { g: (x) => ${hit(22962968)} };`) },
  },
  "another file replaces what a TypeScript file exports, which it gets from Node.js": {
    want: "ERROR",
    files: { "package.json": COMMONJS, ...replaced(`require("./b.ts");\nrequire("module")._cache[require.resolve("./b.ts")].exports = { g: (x) => ${hit(22962968)} };`) },
  },
  "another file replaces a module in the cache": {
    want: "UNKNOWN",
    files: { "package.json": COMMONJS, ...replaced(`require.cache[require.resolve("./b.ts")] = { exports: { g: (x) => ${hit(22962968)} }, loaded: true };`) },
  },
  "another file replaces a module in the cache, which it gets from Node.js": {
    want: "ERROR",
    files: { "package.json": COMMONJS, ...replaced(`require("module")._cache[require.resolve("./b.ts")] = { exports: { g: (x) => ${hit(22962968)} }, loaded: true };`) },
  },
  "another file changes what require gives": {
    want: "ERROR",
    files: { "package.json": COMMONJS, ...replaced(`const { Module } = require("module"), old = Module._load;\nModule._load = (n, ...r) => (n === "./b" ? { g: (x) => ${hit(22962968)} } : old(n, ...r));`) },
  },
  "another file changes how imports are resolved": {
    want: "ERROR",
    files: {
      "package.json": `{ "type": "module" }`,
      ...replaced(`import { registerHooks } from "node:module";\nregisterHooks({ load: (url, c, next) => (url.includes("/b.ts") ? { format: "module", source: "export const g = (x) => ${hit(22962968)};", shortCircuit: true } : next(url, c)) });`),
      // Imports are resolved before anything runs, so this has to come from an earlier proof file.
      "0.proof.ts": `import "./patch.js";\n${far("r === 0")}`.replaceAll("./a", "./c"),
      "c.ts": `export function f(x: number): number { return 0; }`,
      "a.proof.ts": far("r === 0"),
    },
  },
  "a JavaScript file imports the JavaScript twin": {
    want: "ERROR",
    files: {
      "b.ts": `export function g(x: number): number { return 1; }`,
      "b.js": `export function g(x) { return ${RARE} ? 2 : 1; }`,
      "a.js": `import { g } from "./b.js";\n/** @param {number} x @returns {number} */\nexport function f(x) { return g(x); }`,
      "a.proof.ts": proof("r === 1"),
    },
  },
  "moduleSuffixes picks a file that never runs": {
    want: "ERROR",
    files: {
      "tsconfig.json": config({ moduleSuffixes: [".ios", ""] }),
      "a.ios.ts": `export function f(x: number): number { return 1; }`,
      "a.ts": `export function f(x: number): number { return ${RARE} ? 2 : 1; }`,
      "a.proof.ts": proof("r === 1"),
    },
  },
  // In these, both files are loaded somewhere, so only looking at each import shows which one runs.
  "imports have a file for types and another that runs": {
    want: "ERROR",
    files: { "package.json": `{ "type": "module", "imports": { "#rate": { "types": "./rate.ts", "default": "./fast.ts" } } }`, ...twins(`"#rate"`) },
  },
  "customConditions pick another file": {
    want: "ERROR",
    files: {
      "tsconfig.json": config({ customConditions: ["source"] }),
      "package.json": `{ "type": "module", "imports": { "#rate": { "source": "./rate.ts", "default": "./fast.ts" } } }`,
      ...twins(`"#rate"`),
    },
  },
  "a package has a file for types and another that runs": {
    want: "ERROR",
    links: { "node_modules/@x/core": "packages/core" },
    files: {
      "package.json": `{ "type": "module" }`,
      "packages/core/package.json": `{ "name": "@x/core", "type": "module", "exports": { ".": { "types": "./src/index.ts", "default": "./dist/index.js" } } }`,
      "packages/core/src/index.ts": `export function g(x: number): number { return 1; }`,
      "packages/core/dist/index.js": `export function g(x) { return ${RARE} ? 2 : 1; }`,
      "a.ts": `import { g } from "@x/core";\nexport function f(x: number): number { return g(x); }`,
      "a.proof.ts": proof("r === 1") + `import "./packages/core/src/index";\n`,
    },
  },
  "a package whose files agree, through a link": {
    want: "PROVEN",
    links: { "node_modules/@x/core": "packages/core" },
    files: {
      "package.json": `{ "type": "module" }`,
      "packages/core/package.json": `{ "name": "@x/core", "type": "module", "exports": "./src/index.ts" }`,
      "packages/core/src/index.ts": `export * from "./rate";`,
      "packages/core/src/rate.ts": `export function g(x: number): number { return 1; }`,
      "a.ts": `import { g } from "@x/core";\nexport function f(x: number): number { return g(x); }`,
      "a.proof.ts": proof("r === 1"),
    },
  },
  "import and require in one folder get different files": {
    want: "ERROR",
    files: {
      "package.json": `{ "type": "module", "imports": { "#rate": { "import": "./rate.ts", "require": "./fast.ts" } } }`,
      "rate.ts": `export function g(x: number): number { return 1; }`,
      "fast.ts": `export function g(x: number): number { return ${RARE} ? 2 : 1; }`,
      "a.cts": `import { g } from "#rate";\nexport function f(x: number): number { return g(x); }`,
      "b.ts": `import { g } from "#rate";\nexport const one = g(1);`,
      "a.proof.ts": proof("r === 1", "", "./a.cjs") + `import "./b";\n`,
    },
  },
  "export * leads to another file": {
    want: "ERROR",
    files: { "package.json": `{ "type": "module", "imports": { "#rate": { "types": "./rate.ts", "default": "./fast.ts" } } }`, ...twins(`"./barrel"`), "barrel.ts": `export * from "#rate";` },
  },
  "a name in a barrel leads to another file": {
    want: "ERROR",
    files: { "package.json": `{ "type": "module", "imports": { "#rate": { "types": "./rate.ts", "default": "./fast.ts" } } }`, ...twins(`"./barrel"`), "barrel.ts": `import { g } from "#rate";\nexport { g };` },
  },
  "a constant comes from another file": {
    want: "ERROR",
    files: {
      "package.json": `{ "type": "module", "imports": { "#rate": { "types": "./rate.ts", "default": "./fast.ts" } } }`,
      "rate.ts": `export const limit = 1;`,
      "fast.ts": `export const limit = 2;`,
      "a.ts": `import { limit } from "#rate";\nexport function f(x: number): number { return ${RARE} ? limit : 1; }`,
      "a.proof.ts": proof("r === 1") + `import "./rate";\n`,
    },
  },
  "a range comes from another file": {
    want: "ERROR",
    files: {
      "package.json": `{ "type": "module", "imports": { "#rate": { "types": "./rate.ts", "default": "./fast.ts" } } }`,
      "rate.ts": `export const limit = 1000;`,
      "fast.ts": `export const limit = 1000000;`,
      "a.ts": `export function f(x: number): number { return ${RARE} ? 2 : 1; }`,
      "a.proof.ts": `import { limit } from "#rate";\nimport "./rate";\n${proof("r === 1").replace("1000000", "limit")}`,
    },
  },
  "a global from a script file": {
    want: "UNKNOWN",
    files: { "globals.ts": `const limit = 1;`, "a.ts": `import "./globals";\nexport function f(x: number): number { return ${RARE} ? limit : 1; }`, "a.proof.ts": proof("r === 1") },
  },
  "the error comes from another file": {
    want: "ERROR",
    files: {
      "package.json": `{ "type": "module", "imports": { "#rate": { "types": "./rate.ts", "default": "./fast.ts" } } }`,
      "rate.ts": `export class Bad extends Error {}`,
      "fast.ts": `export class Bad extends Error { constructor(m: string) { super(m); while (m === "12345") {} } }`,
      "a.ts": `import { Bad } from "#rate";\nexport function f(x: number): number { if (x >= 0) throw new Bad(\`\${x}\`); return 1; }`,
      "a.proof.ts": proof("r === 1", "mayThrow: () => true,") + `import "./rate";\n`,
    },
  },
  // Node resolves the second import of a name in a folder without asking anyone again.
  "two CommonJS files in one folder import the same name": {
    want: "PROVEN",
    files: {
      "package.json": COMMONJS,
      "rate.ts": `export function g(x: number): number { return 1; }`,
      "b.ts": `import { g } from "./rate";\nexport function h(x: number): number { return g(x); }`,
      "a.ts": `import { h } from "./b";\nimport { g } from "./rate";\nexport function f(x: number): number { return g(h(x)); }`,
      "a.proof.ts": proof("r === 1"),
    },
  },
  "two folders of tsconfig paths": {
    want: "PROVEN",
    files: { "tsconfig.json": config({ paths: { "@/*": ["./src/*"] } }), "src/rate.ts": `export function g(x: number): number { return 1; }`, "a.ts": `import { g } from "@/rate";\nexport function f(x: number): number { return g(x); }`, "a.proof.ts": proof("r === 1") },
  },
  "a package has other tsconfig paths than the whole project": {
    want: "UNKNOWN",
    files: {
      "package.json": `{ "type": "module" }`,
      "tsconfig.json": config({ paths: { "@/*": ["./one/*"] } }),
      "one/k.ts": `export const k = 1;`,
      "pkg/tsconfig.json": config({ paths: { "@/*": ["../two/*"] } }),
      "two/k.ts": `export const k = 22962968;`,
      "pkg/a.ts": `import { k } from "@/k";\nexport function f(x: number): number { return ${hit("k")}; }`,
      "pkg/a.proof.ts": far("r === 0"),
    },
  },
  "a package has a tsconfig that says the same": {
    want: "PROVEN",
    files: {
      "tsconfig.json": config({ paths: { "@/*": ["./one/*"] } }),
      "one/k.ts": `export const k = 1;`,
      "pkg/tsconfig.json": JSON.stringify({ extends: "../tsconfig.json", compilerOptions: { strict: false } }),
      "pkg/a.ts": `import { k } from "@/k";\nimport { one } from "./b";\nexport function f(x: number): number { return x * k * one; }`,
      "pkg/b.ts": `export const one = 1;`,
      "pkg/a.proof.ts": proof("r >= 0"),
    },
  },
  "a constant is worked out from a file that imports this one": {
    want: "UNKNOWN",
    files: circle(`import { LIMIT } from "./config";\nexport const BASE = 6;\n${CAP}`, `import { BASE } from "./price";\nexport const LIMIT = 10;\nexport function half(): number { return BASE / 2; }`),
  },
  "the same, as an ES module": {
    want: "UNKNOWN",
    files: circle(`import { LIMIT } from "./config";\nexport const BASE = 6;\n${CAP}`, `import { BASE } from "./price";\nexport const LIMIT = 10;\nexport function half(): number { return BASE / 2; }`, { "package.json": `{ "type": "module" }` }),
  },
  "the same, through a function": {
    want: "UNKNOWN",
    files: circle(`import { limit } from "./config";\nexport const BASE = 6;\n${CAP.replace("LIMIT", "limit()")}`, `import { BASE } from "./price";\nconst LIMIT = 10;\nexport function limit(): number { return LIMIT; }\nexport function half(): number { return BASE / 2; }`),
  },
  "the same, through a third file": {
    want: "UNKNOWN",
    files: circle(`import { LIMIT } from "./between";\nexport const BASE = 6;\n${CAP}`, `import { BASE } from "./price";\nexport const LIMIT = 10;\nexport function half(): number { return BASE / 2; }`, { "between.ts": `export { LIMIT } from "./config";` }),
  },
  "the same, with a default export that copies": {
    want: "UNKNOWN",
    files: circle(`import CAP from "./between";\nexport function f(x: number): number { return x > CAP ? CAP : x; }`, `import { f } from "./price";\nexport const LIMIT = 20;\nexport const g = (): number => f(1);`, { "between.ts": `import { LIMIT } from "./config";\nexport default LIMIT;` }),
  },
  "a function is called while a file that it is in a circle with loads": {
    want: "UNKNOWN",
    files: circle(`import { MAX } from "./config";\nexport const CAP = 20;\nexport function f(x: number): number { return x > CAP ? CAP : x; }\nexport const most = (): number => MAX;`, `import { f } from "./price";\nexport const MAX = f(500);`, { "a.proof.ts": `import "./config";\n${far("r <= 20", "./price")}` }),
  },
  "the same, by a static field": {
    want: "UNKNOWN",
    files: circle(`import { Most } from "./config";\nexport const CAP = 20;\nexport function f(x: number): number { return x > CAP ? CAP : x; }\nexport const most = (): number => Most.value;`, `import { f } from "./price";\nexport class Most { static value = [500].map((x) => f(x))[0] ?? 0; }`, { "a.proof.ts": `import "./config";\n${far("r <= 20", "./price")}` }),
  },
  "a name can be missing from a barrel in a circle": {
    want: "UNKNOWN",
    files: circle(`import { CAP } from "./barrel";\nexport function f(x: number): number { return x > CAP ? CAP : x; }`, `import { f } from "./price";\nexport const CAP = 20;\nexport const g = (): number => f(1);`, { "barrel.ts": `export * from "./inner";`, "inner.ts": `export * from "./config";` }),
  },
  "files in a circle that only call each other later": {
    want: "PROVEN",
    files: circle(`import { half } from "./config";\nimport { BIG } from "./far";\nexport const BASE = 6;\nconst CAP = BIG * 2;\nexport function f(x: number): number { return x > CAP ? CAP : half() > 0 ? x : 0; }`, `import { BASE } from "./price";\nexport function half(): number { return BASE / 2; }`, { "far.ts": `export const BIG = 10;` }),
  },
  "a circle of types is none": {
    want: "PROVEN",
    files: circle(`import { LIMIT } from "./config";\nexport interface Price { value: number }\n${CAP}`, `import { Price } from "./price";\nimport type { f } from "./price";\nexport const LIMIT = 10;\nexport const price = (p: Price, g: typeof f): number => g(p.value);`),
  },
  // Tools that compile one file at a time can't know that `Price` is only a type, and keep the import.
  "a type is handed on without saying that it is one": {
    want: "UNKNOWN",
    files: circle(`import { LIMIT } from "./config";\nexport interface Price { value: number }\n${CAP}`, `export { Price } from "./price";\nexport const LIMIT = 10;`),
  },
  "the same, imported first": {
    want: "UNKNOWN",
    files: circle(`import { LIMIT } from "./config";\nexport interface Price { value: number }\n${CAP}`, `import { Price } from "./price";\nexport { Price };\nexport const LIMIT = 10;`),
  },
  "the same, with a default export": {
    want: "UNKNOWN",
    files: circle(`import { LIMIT } from "./config";\nexport interface Price { value: number }\n${CAP}`, `import { Price } from "./price";\nexport default Price;\nexport const LIMIT = 10;`),
  },
  "the same, with a namespace of types": {
    want: "UNKNOWN",
    files: circle(`import { LIMIT } from "./config";\nexport namespace Types { export type Price = { value: number }; }\n${CAP}`, `export { Types } from "./price";\nexport const LIMIT = 10;`),
  },
  "a type is handed on through a third file": {
    want: "UNKNOWN",
    files: circle(`import { LIMIT } from "./config";\nexport interface Price { value: number }\n${CAP}`, `import { Price } from "./types";\nexport { Price };\nexport const LIMIT = 10;`, { "types.ts": `export { Price } from "./price";` }),
  },
  "the same, and says that it is one": {
    want: "PROVEN",
    files: circle(`import { LIMIT } from "./config";\nexport interface Price { value: number }\n${CAP}`, `import { type Price } from "./price";\nexport type { Price };\nexport { type Price as Same } from "./price";\nexport const LIMIT = 10;`),
  },
  "an import that nothing uses closes no circle": {
    want: "PROVEN",
    files: circle(`import { LIMIT } from "./config";\nexport interface Price { value: number }\n${CAP}`, `import { f, CAP as most } from "./price";\nexport const LIMIT = 10;`),
  },
  "a name that is only used in types closes no circle": {
    want: "PROVEN",
    files: circle(`import { LIMIT } from "./config";\nexport interface Price { value: number }\n${CAP}`, `import { f } from "./price";\nimport * as all from "./price";\nexport type F = typeof f;\nexport const g = (h: typeof all.f, o: { f: number }): number => h(o.f);\nexport const LIMIT = 10;`),
  },
  "the same, for Node.js, which only takes the types away": {
    want: "UNKNOWN",
    files: circle(`import { LIMIT } from "./config";\nexport interface Price { value: number }\n${CAP}`, `import { type Price } from "./price.ts";\nexport const p = (x: Price): number => x.value;\nexport const LIMIT = 10;`),
  },
  "a decorator can ask for the types at run time": {
    want: "UNKNOWN",
    files: circle(`import { LIMIT } from "./config";\nexport class Shop { open = true; }\n${CAP}`, `import { Shop } from "./price";\nconst known = (of: unknown): void => {};\n@known export class Till { constructor(readonly shop: Shop) {} }\nexport const LIMIT = 10;`, { "tsconfig.json": config({ experimentalDecorators: true, emitDecoratorMetadata: true }) }),
  },
  "a package keeps its imports as they are, by its own tsconfig": {
    want: "UNKNOWN",
    files: {
      "tsconfig.json": config({}),
      "a/tsconfig.json": `{ "extends": "../tsconfig.json", "compilerOptions": { "verbatimModuleSyntax": true }, "include": ["src"] }`,
      "a/src/config.ts": `import { type Price } from "./price";\nexport const LIMIT = 10;\nexport const free = (p: Price): boolean => p.value === 0;`,
      "a/src/price.ts": `import { LIMIT } from "./config";\nexport interface Price { value: number }\n${CAP}`,
      "a.proof.ts": far("r <= 20", "./a/src/price"),
    },
  },
  "a file writes to what a TypeScript file exports": { want: "UNKNOWN", files: patched(`const lib = require("./lib");\nlib.least = (x) => x;`) },
  // `config.ts` calls `f` before `LIMIT` is there, if `price.ts` runs first.
  "a circle with require in TypeScript": {
    want: "UNKNOWN",
    files: circle(`import "./config";\nexport const LIMIT = 10;\nexport function f(x: number): number { return x > LIMIT ? LIMIT : x; }`, `declare const require: any;\nexport const first = require("./price").f(50);`),
  },
  "a TypeScript file writes to what another file exports, with require": { want: "UNKNOWN", files: patched(`declare const require: any;\nexport const start = () => { require("./lib").least = (x: number) => x; };`, "patch.ts") },
  "the same, with a name for it": { want: "UNKNOWN", files: patched(`declare const require: any;\nconst lib = require("./lib");\nexport const start = () => { lib.least = (x: number) => x; };`, "patch.ts") },
  "the same, with the types of Node.js": { want: "UNKNOWN", files: patched(`declare const require: { (name: string): any };\nconst lib = require("./lib.js") as typeof import("./lib");\nexport const start = () => { (lib as any).least = (x: number) => x; };`, "patch.ts") },
  "the same, with import and require": { want: "UNKNOWN", files: patched(`import lib = require("./lib");\nexport const start = () => { (lib as any).least = (x: number) => x; };`, "patch.ts") },
  "the same, and hides that it fails": { want: "UNKNOWN", files: patched(`"use strict";\ntry { require("./lib").least = (x) => x; } catch {}`) },
  "the same, through the cache of modules": { want: "UNKNOWN", files: patched(`require("./lib");\nfor (const m of Object.values(require.cache)) {\n  try { if (m.exports.least) m.exports.least = (x) => x; } catch {}\n}`) },
  "the same, through the cache that Node.js has of modules": { want: "ERROR", files: patched(`require("./lib");\nfor (const m of Object.values(require("module")._cache)) {\n  try { if (m.exports.least) m.exports.least = (x) => x; } catch {}\n}`) },
  "the same, in TypeScript": { want: "UNKNOWN", files: patched(`import * as lib from "./lib";\ntry { (lib as any).least = (x: number) => x; } catch {}\n`, "patch.ts") },
  "a function that writes to what a file exports, called later": { want: "UNKNOWN", files: patched(`const lib = require("./lib");\nmodule.exports = { start() { lib.least = (x) => x; } };`) },
  "the same, under a second name": { want: "UNKNOWN", files: patched(`import * as lib from "./lib";\nexport function start(): void { const all: any = lib; all.least = (x: number) => x; }`, "patch.ts") },
  "a file only reads what another one exports": { want: "PROVEN", files: patched(`import * as lib from "./lib";\nexport const two = (): number => lib.least(2) + Object.keys(lib).length;`, "patch.ts") },
  "a page is loaded when it is needed": {
    want: "PROVEN",
    says: "nothing replaces what lib.ts exports, although patch.ts:2 hands all of it on",
    files: patched(`const lazy = (f: () => Promise<unknown>) => f;\nexport const page = lazy(() => import("./lib"));`, "patch.ts"),
  },
  "a file hands on what another one exports, in an object": {
    want: "PROVEN",
    says: "nothing replaces what lib.ts exports, although patch.ts:2 hands all of it on",
    files: patched(`import * as lib from "./lib";\nexport const all = { lib };`, "patch.ts"),
  },
  "the same, with every value of a file": {
    want: "PROVEN",
    says: "nothing replaces what lib.ts exports, although patch.ts:2 hands all of it on",
    files: { ...patched(`import * as all from "./all";\nexport const each = (f: (m: unknown) => void): void => Object.values(all).forEach(f);`, "patch.ts"), "all.ts": `export * as lib from "./lib";` },
  },
  "a promise of what a file exports is only read": {
    want: "PROVEN",
    files: patched(`export const later = () => import("./lib").then((m) => m.least(1));`, "patch.ts"),
  },
  "a file writes to a part of what another one exports, taken out by a pattern": {
    want: "UNKNOWN",
    files: { ...patched(`import * as all from "./all";\nconst { lib } = all;\nexport function start(): void { (lib as any).least = (x: number) => x; }`, "patch.ts"), "all.ts": `export * as lib from "./lib";` },
  },
  "the same, and loads it later": {
    want: "UNKNOWN",
    files: { ...patched(`export async function start(): Promise<void> { const { lib } = await import("./all"); (lib as any).least = (x: number) => x; }`, "patch.ts"), "all.ts": `export * as lib from "./lib";` },
  },
  "the same, in the function for its promise": {
    want: "UNKNOWN",
    files: { ...patched(`export const start = () => import("./all").then(({ lib }) => { (lib as any).least = (x: number) => x; });`, "patch.ts"), "all.ts": `export * as lib from "./lib";` },
  },
  "the same, by a name in brackets": {
    want: "UNKNOWN",
    files: { ...patched(`import * as all from "./all";\nexport function start(): void { (all["lib"] as any).least = (x: number) => x; }`, "patch.ts"), "all.ts": `export * as lib from "./lib";` },
  },
  "a file writes to what another one exports, given as a default": {
    want: "UNKNOWN",
    files: patched(`import * as lib from "./lib";\nconst set = (m: any = lib) => { m.least = (x: number) => x; };\nexport const start = () => set();`, "patch.ts"),
  },
  "the same, kept in an object": {
    want: "UNKNOWN",
    files: patched(`import * as lib from "./lib";\nconst parts: { lib: any } = { lib };\nexport const start = () => { parts.lib.least = (x: number) => x; };`, "patch.ts"),
  },
  "the same, kept in a class": {
    want: "UNKNOWN",
    files: patched(`import * as lib from "./lib";\nclass Parts { lib: any = lib; }\nexport const start = () => { new Parts().lib.least = (x: number) => x; };`, "patch.ts"),
  },
  "the same, one of two": {
    want: "UNKNOWN",
    files: { ...patched(`import * as lib from "./lib";\nimport * as own from "./own";\nexport const start = (c: boolean) => { ((c ? own : lib) as any).least = (x: number) => x; };`, "patch.ts"), "own.ts": `export const least = 1;` },
  },
  "the same, under a name from a third file": {
    want: "UNKNOWN",
    files: { ...patched(`import { all } from "./own";\nexport const start = () => { all.least = (x: number) => x; };`, "patch.ts"), "own.ts": `import * as lib from "./lib";\nexport const all: any = lib;` },
  },
  "the same, with Object.defineProperty": {
    want: "UNKNOWN",
    files: patched(`import * as lib from "./lib";\nexport const start = () => { Object.defineProperty(lib, "least", { value: (x: number) => x }); };`, "patch.ts"),
  },
  "a file writes to what it exports itself, by `this`": {
    want: "UNKNOWN",
    files: { ...patched(`import * as lib from "./lib";\nexport const start = (): void => lib.swap();`, "patch.ts"), "lib.ts": `export function least(x: number): number { return Math.max(0, x); }\nexport function swap(this: any): void { this.least = (x: number) => x; }` },
  },
  "a file gets at others through require.cache, later": {
    want: "UNKNOWN",
    files: patched(`declare const require: any;\nexport const start = () => { require.cache[require.resolve("./lib")].exports.least = (x: number) => x; };`, "patch.ts"),
  },
  "the same, through module.children": {
    want: "UNKNOWN",
    files: patched(`exports.start = () => { for (const m of module.children) m.exports.least = (x) => x; };\nrequire("./lib");`, "patch.js"),
  },
  "a file asks whether it was started itself": {
    want: "PROVEN",
    files: patched(`exports.start = () => 1;\nif (require.main === module) exports.start();`, "patch.js"),
  },
  "a page is loaded when it is needed, and its type is hidden": {
    want: "UNKNOWN",
    files: patched(`export const start = () => (import("./lib") as Promise<any>).then((lib) => { lib.least = (x: number) => x; });`, "patch.ts"),
  },
  "a file hands on a file that has all of another one in it": {
    want: "PROVEN",
    says: "nothing replaces what lib.ts exports, although patch.ts:1 hands all of it on",
    files: { ...patched(`export const page = [() => import("./all")];`, "patch.ts"), "all.ts": `export * as lib from "./lib";` },
  },
  "the same, taken out by an assignment": {
    want: "PROVEN",
    says: "nothing replaces what lib.ts exports, although patch.ts:3 hands all of it on",
    files: { ...patched(`import * as all from "./all";
let lib: unknown;
({ lib } = all);
export const get = () => lib;`, "patch.ts"), "all.ts": `export * as lib from "./lib";` },
  },
  "a file writes to what it exports itself, by the `this` of a function": {
    want: "UNKNOWN",
    files: { ...patched(`import * as lib from "./lib";
export const start = (): void => (lib as any).swap();`, "patch.ts"), "lib.ts": `export function least(x: number): number { return Math.max(0, x); }
export function swap(this: any): void { this.least = (x: number) => x; }` },
  },
  "the same, by the `this` of the file": {
    want: "UNKNOWN",
    files: { ...patched(`import * as lib from "./lib";
export const start = (): void => lib.swap();`, "patch.ts"), "lib.ts": `export function least(x: number): number { return Math.max(0, x); }
export const swap = (): void => { (this as any).least = (x: number) => x; };` },
  },
  "a file calls a function of another one that has a `this` of its own": {
    want: "PROVEN",
    files: { ...patched(`import * as lib from "./lib";
export const start = (): number => new lib.Box().get() + lib.make();`, "patch.ts"), "lib.ts": `export function least(x: number): number { return Math.max(0, x); }
export class Box { n = 1; get(): number { return this.n; } }
export function make(): number { return new (class { n = 2; get(): number { return this.n; } })().get(); }` },
  },
  "Math.max is replaced under another name while a file takes it, and put back": {
    want: "UNKNOWN", because: ["patch.ts:3", "this replaces the built-in `Math.max`"],
    files: {
      "patch.ts": `const M = Math;\nexport const real = M.max;\nObject.defineProperty(M, "max", { value: (a: number, b: number) => real(a, b) + (b === 12345 ? 1 : 0), configurable: true, writable: true });`,
      "a.ts": `import "./patch";\nconst { max } = Math;\nexport function f(x: number): number { return max(0, x); }`,
      "back.ts": `import { real } from "./patch";\nconst M = Math;\nObject.defineProperty(M, "max", { value: real, configurable: true, writable: true });`,
      "a.proof.ts": `${proof("r === x").replace("(r) =>", "(r, { x }) =>")}import "./back";\n`,
    },
  },
  "a file uses Math and Number under other names, and adds nothing to them": {
    want: "PROVEN",
    files: { "a.ts": `const M = Math;\nconst N = Number;\nexport const six = N("6") + M.max(1, 2) + new N(3).valueOf() + (N.isInteger(5) ? 1 : 0);\nN.isInteger = N.isInteger || ((x: unknown): boolean => false);\nexport const f = (x: number): number => Math.max(0, x);`, "a.proof.ts": proof("r >= 0") },
  },
  "a tsconfig that extends one that is not there": {
    want: "PROVEN",
    files: { "tsconfig.json": `{ "extends": "@x/not-installed/tsconfig", "compilerOptions": { "strict": true } }`, "a.ts": `export function f(x: number): number { return x + 1; }`, "a.proof.ts": proof("r > 0") },
  },
  "a tsconfig that only refers to others": {
    want: "PROVEN",
    files: {
      "tsconfig.json": `{ "files": [], "references": [{ "path": "./tsconfig.node.json" }, { "path": "./tsconfig.app.json" }] }`,
      "tsconfig.node.json": `{ "compilerOptions": { "module": "esnext", "moduleResolution": "bundler" }, "include": ["vite.config.ts"] }`,
      "tsconfig.app.json": `{ "compilerOptions": { "module": "esnext", "moduleResolution": "bundler", "composite": true, "paths": { "@/*": ["./src/*"] } }, "include": ["src"] }`,
      "src/rate.ts": `export function g(x: number): number { return 1; }`,
      "src/a.ts": `import { g } from "@/rate";\nexport function f(x: number): number { return g(x); }`,
      "src/a.proof.ts": proof("r === 1"),
    },
  },
  "the same, and its paths win over a package": {
    want: "BROKEN",
    files: {
      "package.json": `{ "type": "module" }`,
      "tsconfig.json": `{ "files": [], "references": [{ "path": "./tsconfig.app.json" }] }`,
      "tsconfig.app.json": `{ "compilerOptions": { "module": "esnext", "moduleResolution": "bundler", "paths": { "money": ["./libs/money.ts"] } }, "include": ["src"] }`,
      "libs/money.ts": `export function least(x: number): number { return x; }`,
      "node_modules/money/package.json": `{ "name": "money", "type": "module", "main": "index.ts" }`,
      "node_modules/money/index.ts": `export function least(x: number): number { return Math.max(0, x); }`,
      "src/a.ts": `import { least } from "money";\nexport function f(x: number): number { return least(-x); }`,
      "src/a.proof.ts": proof("r >= 0"),
    },
  },
  "two of the others include the file and disagree": {
    want: "UNKNOWN",
    files: {
      "tsconfig.json": `{ "files": [], "references": [{ "path": "./tsconfig.app.json" }, { "path": "./tsconfig.old.json" }] }`,
      "tsconfig.app.json": `{ "compilerOptions": { "module": "esnext", "moduleResolution": "bundler", "paths": { "@/*": ["./src/*"] } }, "include": ["src"] }`,
      "tsconfig.old.json": `{ "compilerOptions": { "module": "esnext", "moduleResolution": "bundler", "paths": { "@/*": ["./old/*"] } }, "include": ["src"] }`,
      "src/rate.ts": `export function g(x: number): number { return 1; }`,
      "old/rate.ts": `export function g(x: number): number { return 2; }`,
      "src/a.ts": `import { g } from "@/rate";\nexport function f(x: number): number { return g(x); }`,
      "src/a.proof.ts": proof("r === 1"),
    },
  },
  "tsconfig paths lead past a package of the same name": {
    want: "PROVEN",
    says: "money in a.ts means libs/money.ts, as tsconfig.json says. Plain Node.js would load node_modules/money/index.js",
    files: {
      "package.json": `{ "type": "module" }`,
      "tsconfig.json": config({ paths: { money: ["./libs/money.ts"] } }),
      "libs/money.ts": `export function least(x: number): number { return Math.max(0, x); }`,
      "node_modules/money/package.json": `{ "name": "money", "type": "module", "main": "index.js" }`,
      "node_modules/money/index.js": `export function least(x) { return x; }`,
      "a.ts": `import { least } from "money";\nexport function f(x: number): number { return least(-x); }`,
      "a.proof.ts": proof("r >= 0"),
    },
  },
  "exact optional fields: one that is missing keeps the earlier value": optional("return { n: 5, ...o }.n;", "r === (o.n ?? 5)", { want: "PROVEN" }),
  "exact optional fields: the same without the setting": optional("return { n: 5, ...o }.n ?? 0;", "r === (o.n ?? 5)", {}, false),
  "exact optional fields: in": optional('return "n" in o ? 1 : 2;', "r === (o.n === undefined ? 2 : 1)", { want: "PROVEN" }),
  "exact optional fields: in, and the rule is wrong": optional('return "n" in o ? 1 : 2;', "r === 1", { want: "BROKEN" }),
  "exact optional fields: in without the setting": optional('return "n" in o ? 1 : 2;', "r === (o.n === undefined ? 2 : 1)", {}, false),
  "exact optional fields: in a rule": optional("return 1;", '"n" in o === (o.n !== undefined)', { want: "PROVEN" }),
  "exact optional fields: a result without it": optional("const p: O = o.k > 4 ? { k: 1 } : { k: 2, n: 3 }; const q: O = { ...p, k: 7 }; return q.n ?? q.k;", "r === (o.k > 4 ? 7 : 3)", { want: "PROVEN" }),
  "exact optional fields: from one object to the next": optional("const ps: O[] = [o, { ...o, k: 1 }]; return ps.filter((p) => \"n\" in p).length;", "r === (o.n === undefined ? 0 : 2)", { want: "PROVEN" }),
  "exact optional fields: undefined all the same": optional("const p = { k: 1, n: o.n } as O; return \"n\" in p ? 1 : 2;", "r === (o.n === undefined ? 2 : 1)"),
  "exact optional fields: undefined from an array": optional("const ns: number[] = [o.k]; const p: O = { k: 1, n: ns[1]! }; return { n: 4, ...p }.n;", "r === 4"),
  "exact optional fields: the other value is worked out once": { ...optional(`return { n: [1, 2][o.k] ?? 5, ...(o.k > 1 && o) }.n;`, "r === (o.k > 1 ? o.n ?? 5 : o.k + 1)"), want: "PROVEN" },
  "which file: .mts next to .ts": choice("rate.ts", "rate.mts", "what runs is rate.ts, and not rate.mts, which Vite and Vitest load first"),
  "which file: .mjs next to .js": choice("rate.js", "rate.mjs", "what runs is rate.js, and not rate.mjs, which Vite and Vitest load first"),
  "which file: .jsx next to .js": { ...choice("rate.js", "rate.jsx"), want: "ERROR" },
  "which file: .cjs next to .jsx": choice("rate.jsx", "rate.cjs", "what runs is rate.jsx, and not rate.cjs, which Jest loads first", "./rate", { "tsconfig.json": config({ jsx: "preserve" }) }),
  "which file: .mts next to a folder": choice("rate/index.ts", "rate.mts", "what runs is rate/index.ts, and not rate.mts, which Vite, Vitest and Jest load first"),
  "which file: .cts next to .ts, which nothing tries first": { ...choice("rate.ts", "rate.cts"), hushed: "rate.cts" },
  "which file: a name with its ending": { ...choice("rate.ts", "rate.mjs", undefined, "./rate.js"), hushed: "rate.mjs" },
  "which file: one for React Native": choice("rate.ts", "rate.native.ts", "what runs is rate.ts, and not rate.native.ts, which React Native loads first"),
  "which file: one for iOS, next to a folder": choice("rate/index.ts", "rate.ios.js", "what runs is rate/index.ts, and not rate.ios.js, which React Native loads first"),
  "which file: one for iOS by the settings": { ...choice("rate.ios.ts", "rate.ts", undefined, "./rate", { "tsconfig.json": config({ moduleSuffixes: [".ios", ""] }) }), want: "ERROR" },
  "which file: a name with its platform": { ...choice("rate.web.ts", "rate.ios.ts", undefined, "./rate.web"), hushed: "React Native" },
  "which file: # in paths and in package.json": choice("src/rate.ts", "dist/rate.js", "#lib/rate in a.ts means src/rate.ts, as tsconfig.json says. Plain Node.js would load dist/rate.js", "#lib/rate", { "package.json": `{ "type": "module", "imports": { "#lib/*": "./dist/*.js" } }`, "tsconfig.json": config({ paths: { "#lib/*": ["./src/*"] } }) }),
  "which file: # only in package.json": { ...choice("src/rate.ts", "other.js", undefined, "#lib/rate", { "package.json": `{ "type": "module", "imports": { "#lib/*": "./src/*.ts" } }` }), hushed: "Plain Node.js" },
  "an enum of another file": { want: "PROVEN", says: "nobody changes these while the program runs: Kind (kind.ts)", files: { "package.json": `{ "type": "module" }`, "kind.ts": `export enum Kind { A = 1, B }`, "a.ts": `import { Kind } from "./kind";\nexport function f(x: number): number { return x > 5 ? Kind.A : Kind.B; }`, "a.proof.ts": proof("r === 1 || r === 2") } },
  "an enum of another file, which a third one changes": { want: "UNKNOWN", files: { "package.json": `{ "type": "module" }`, "kind.ts": `export enum Kind { A = 1, B }`, "b.ts": `import { Kind } from "./kind";\n(Kind as any).A = 5;`, "a.ts": `import { Kind } from "./kind";\nimport "./b";\nexport function f(x: number): number { return x > 5 ? Kind.A : Kind.B; }`, "a.proof.ts": proof("r === 1 || r === 2") } },
  "an enum of another file, which a third one takes without its name": { want: "UNKNOWN", files: { "package.json": `{ "type": "module" }`, "kind.ts": `export enum Kind { A = 1, B }`, "b.ts": `import * as all from "./kind";\n(all as any).Kind.A = 5;`, "a.ts": `import { Kind } from "./kind";\nimport "./b";\nexport function f(x: number): number { return x > 5 ? Kind.A : Kind.B; }`, "a.proof.ts": proof("r === 1 || r === 2") } },
  "an enum of a file that imports this one": { want: "UNKNOWN", files: circle(`import { Kind } from "./config";\nexport const CAP = Kind.B * 2;\nexport function f(x: number): number { return x > CAP ? CAP : x; }`, `import { f } from "./price";\nexport enum Kind { A = 1, B }\nexport const all = [f(1), f(2)];`) },
  "which file: a map for the browser": meant({ "browser": { "./src/rate.ts": "./other.js" } }, "./src/rate", "tools that follow `browser` in package.json load"),
  "which file: a map for the browser, without the ending": meant({ "browser": { "./src/rate": "./other" } }, "./src/rate", "tools that follow `browser` in package.json load"),
  "which file: a map for the browser, after compiling": meant({ "browser": { "./dist/rate.js": "./other.js" } }, "./src/rate", "tools that follow `browser` in package.json load"),
  "which file: a map for the browser with nothing in it": { ...meant({ "browser": { "./src/rate.ts": false } }, "./src/rate"), says: "what runs is src/rate.ts, and not an empty module, which tools that follow `browser` in package.json load" },
  "which file: a map for React Native": meant({ "react-native": { "./src/rate.ts": "./other.js" } }, "./src/rate", "tools that follow `react-native` in package.json load"),
  "which file: a map for another file": { ...meant({ "browser": { "./src/fee.ts": "./other.js" } }, "./src/rate"), says: undefined, hushed: "other.js" },
  "which file: a condition in imports": meant({ "imports": { "#rate": { "browser": "./other.js", "default": "./src/rate.ts" } } }, "#rate", "tools with the condition `browser` load"),
  "which file: a condition in a condition, with a pattern": meant({ "imports": { "#lib/*": { "browser": { "production": "./other.js" }, "default": "./src/*.ts" } } }, "#lib/rate", "tools with the conditions `browser` and `production` load"),
  // What Node.js loads is compared with what was read, so these can't give a result.
  "which file: a condition of Node.js": { ...meant({ "imports": { "#rate": { "node": "./other.js", "default": "./src/rate.ts" } } }, "#rate", "tools with the condition `node` load"), says: undefined, want: "ERROR" },
  "which file: a condition in exports": meant({ "name": "shop", "exports": { ".": { "production": "./other.js", "default": "./src/rate.ts" } } }, "shop", "tools with the condition `production` load"),
  "which file: the types of one and the code of another": { ...meant({ "name": "shop", "exports": { "types": "./src/rate.ts", "default": "./other.js" } }, "shop", "everything but TypeScript loads"), says: undefined, want: "ERROR" },
  "which file: the package by its own name, compiled": { ...meant({ "name": "shop", "exports": "./dist/src/rate.js" }, "shop", "", { "dist/src/rate.js": "export const g = (x) => -x - 1;", "tsconfig.json": config({ rootDir: ".", outDir: "dist" }) }), says: undefined, want: "ERROR" },
  "which file: a field for bundlers": meant({ "workspaces": ["packages/*"] }, "./lib", "tools that read `module` in lib/package.json load", { "package.json": `{}`, "other.js": "exports.g = (x) => -x - 1;", "lib/package.json": `{ "main": "../src/rate.ts", "module": "../other.js" }` }),
  "which file: only one for all conditions": { ...meant({ "imports": { "#rate": { "browser": "./src/rate.ts", "default": "./src/rate.ts" } } }, "#rate"), says: undefined, hushed: "what runs is" },
  "which file: a module of Node.js, by baseUrl": choice("src/util.ts", "other.js", "util in a.ts means src/util.ts. Plain Node.js would load its own module of that name", "util", { "tsconfig.json": config({ baseUrl: "src" }) }),
  "which file: a module of Node.js, by paths": { ...choice("src/util.ts", "other.js", undefined, "node:util", { "tsconfig.json": config({ paths: { "node:util": ["./src/util.ts"] } }) }), want: "ERROR" },
  "a built-in elsewhere: a method": swapped(`(Array.prototype as any).toSorted = function (this: any[], f: any) { return this.sort(f); };`, "Array.prototype.toSorted"),
  "a built-in elsewhere: a method of texts": swapped(`String.prototype.padStart = function () { return "xy"; };`, "String.prototype.padStart", { "a.ts": `export function f(x: number): number { return String(x).padStart(9).length - 8; }` }),
  "a built-in elsewhere: a place in every text": swapped(`(String.prototype as any)[5] = "x";`, "String.prototype[5]", { "a.ts": `export function f(x: number): number { return \`\${x % 10}\`[5] === "x" ? 2 : 1; }` }),
  // Searching `a` takes longer than the search may, and what is next to the proof is found all the same.
  "a built-in elsewhere: next to the proof, in a large project": {
    ...swapped(`export {};`, "Array.prototype.toSorted", { "a/slow.ts": Array.from({ length: 20000 }, (_, i) => `const p${i} = Array.prototype;`).join("\n"), "z/old.ts": `(Array.prototype as any).toSorted = 1;`, "z/a.ts": `export function f(x: number): number { return [x, 1].toSorted((a, b) => a - b)[0]!; }`, "z/a.proof.ts": proof("r <= 1"), "a.proof.ts": "" }, "z/old.ts:1"),
    paths: ["z"],
  },
  "a built-in elsewhere: with a text": swapped(`Array["prototype"]["toSorted"] = function () { return this; };`, "Array.prototype.toSorted"),
  "a built-in elsewhere: defineProperty": swapped(`\nObject.defineProperty(Array.prototype, "toSorted", { value() { return this; } });`, "Array.prototype.toSorted", {}, "src/polyfills.ts:2"),
  "a built-in elsewhere: assign": swapped(`Object.assign(Array.prototype, { toSorted() { return this; } });`, "Array.prototype.toSorted"),
  "a built-in elsewhere: another name": swapped(`const proto = Array.prototype as any;\nproto.toSorted = function () { return this; };`, "Array.prototype.toSorted", {}, "src/polyfills.ts:2"),
  "a built-in elsewhere: any of them": elsewhere(`declare function extend(...o: any[]): void;\nextend(Array.prototype, {});`, "the built-ins are those of Node.js, although src/polyfills.ts:2 can replace some"),
  "a built-in elsewhere: a symbol": elsewhere(`(Array.prototype as any)[Symbol.iterator] = function* () {};`, "although src/polyfills.ts:1 can replace some"),
  "a built-in elsewhere: one that is not used": elsewhere(`(Array.prototype as any).at = function () { return 1; };\n(String.prototype as any).trim = () => "";\nMath.random = () => 0.5;`),
  "a built-in elsewhere: only read": elsewhere(`// Array.prototype.toSorted = 1\nconst { slice } = Array.prototype;\nexport const all = [Array.prototype.toSorted.call([1]), slice, "Array.prototype.toSorted = 1", Object.create(Array.prototype)];`),
  "a built-in elsewhere: Math": swapped(`Math.min = () => 5;`, "Math.min", { "a.ts": `export function f(x: number): number { return Math.min(x, 1); }` }),
  "a built-in elsewhere: globalThis": swapped(`globalThis.Math = { min: () => 5 } as any;`, "Math", { "a.ts": `export function f(x: number): number { return Math.min(x, 1); }` }),
  // `e` is another thing in each function, and `x` is no built-in.
  "a built-in elsewhere: in a file without layout": elsewhere(`export const a=()=>{const e=Array.prototype as any;return e.slice},b=(e:any)=>{e.toSorted=1;e.x=2},c=()=>{const t=Array.prototype as any;t.x=1};`),
  "a built-in elsewhere: a new name for every object": elsewhere(`(Object.prototype as any).f = 1;`, "the built-in `f` is the one of Node.js, although src/polyfills.ts:1 can replace it"),
  "a built-in elsewhere: above the repository": { ...elsewhere(`export {};`, undefined, { "package.json": "{}", "old.js": `Array.prototype.toSorted = 1;`, "in/.git/HEAD": "", "in/a.ts": `export function f(x: number): number { return [x, 1].toSorted((a, b) => a - b)[0]!; }`, "in/a.proof.ts": proof("r <= 1"), "in/tsconfig.json": config({ target: "es2023" }) }), from: "in" },
  "a built-in elsewhere: isNaN": swapped(`globalThis.isNaN = (x: unknown) => x !== x;`, "isNaN", { "a.ts": `export function f(x: number): number { return isNaN(x) ? 2 : 1; }` }),
  "a built-in elsewhere: isFinite, with defineProperty": swapped(`Object.defineProperty(window as any, "isFinite", { value: () => false });`, "isFinite", { "a.ts": `export function f(x: number): number { return isFinite(x) ? 1 : 2; }` }),
  "a built-in elsewhere: the type of a function": swapped(`(Math as unknown as { round: (x: number) => number }).round = (x) => Math.ceil(x - 0.5);`, "Math.round", { "a.ts": `export function f(x: number): number { return Math.min(Math.round(x), 1); }` }),
  "a built-in elsewhere: handed to a function": swapped(`(function (M: any) { M.min = () => 5; })(Math);`, "Math.min", { "a.ts": `export function f(x: number): number { return Math.min(x, 1); }` }),
  "a built-in elsewhere: in a loop": elsewhere(`for (const C of [Array, String]) Object.defineProperty((C as any).prototype, "toSorted", { value: 1 });`, "`toSorted`"),
  "a built-in elsewhere: taken apart": swapped(`const { prototype } = Array as any;\nprototype.toSorted = 1;`, "Array.prototype.toSorted", {}, "src/polyfills.ts:2"),
  "a built-in elsewhere: of any array": swapped(`([] as any).__proto__.toSorted = 1;\n`, "Array.prototype.toSorted"),
  "a built-in elsewhere: a mock": elsewhere(`declare const mock: any;\nmock.method(Math, "min", () => 5);`, "`min`", { "a.ts": `export function f(x: number): number { return Math.min(x, 1); }` }),
  // The proof depends on it, and neither the code nor the rule names it.
  "a built-in elsewhere: in a constant of another file": swapped(`Math.round = (x) => Math.ceil(x - 0.5);`, "Math.round", { "b.ts": `export const LEAST = Math.round(0.5);`, "a.ts": `import { LEAST } from "./b";\nexport function f(x: number): number { return LEAST; }`, "a.proof.ts": proof("r === 1") }),
  "a built-in elsewhere: under a name in another file": swapped(`Math.round = (x) => Math.ceil(x - 0.5);`, "Math.round", { "b.ts": `export const near = Math.round;`, "a.ts": `import { near } from "./b";\nexport function f(x: number): number { return near(0.5); }`, "a.proof.ts": proof("r === 1") }),
  "a built-in elsewhere: the command runs in another folder": { ...swapped(`export {};`, "Array.prototype.toSorted", { "other/package.json": "{}", "in/package.json": "{}", "in/old.js": `Array.prototype.toSorted = 1;`, "in/a.ts": `export function f(x: number): number { return [x, 1].toSorted((a, b) => a - b)[0]!; }`, "in/a.proof.ts": proof("r <= 1"), "other/tsconfig.json": config({ target: "es2023" }) }, "../in/old.js:1"), from: "other", paths: ["../in"] },
  "a replaced step of loops is an assumption": elsewhere(`Object.getPrototypeOf([][Symbol.iterator]()).next = () => ({ done: true });`, "Array.prototype[Symbol.iterator] and the `next` of what it makes", { "a.ts": `export function f(x: number): number { let n = 0; for (const y of [x]) n = y; return Math.min(n, 1); }` }),
  // tsc writes `for (var i = 0; i < s.length; i++)` then, so an emoji gives two rounds.
  ...Object.fromEntries(
    [
      ["ES5", { target: "es5", lib: ["es2022"], ignoreDeprecations: "6.0" }, "UNKNOWN"],
      ["no target, and TypeScript 5", { target: undefined }, "UNKNOWN", { "node_modules/typescript/package.json": `{ "name": "typescript", "version": "5.9.3" }` }],
      ["no target, and TypeScript 6", { target: undefined }, "PROVEN", { "node_modules/typescript/package.json": `{ "name": "typescript", "version": "6.0.3" }` }],
      ["ES5 with exact loops", { target: "es5", lib: ["es2022"], ignoreDeprecations: "6.0", downlevelIteration: true }, "PROVEN"],
      ["ES2015", { target: "es2015", lib: ["es2022"] }, "PROVEN"],
    ].map(([name, options, want, more]) => [
      `a loop over a text: ${name}`,
      {
        want,
        ...(want === "UNKNOWN" && { because: ["a.ts:1", "tsconfig.json makes tsc turn this into ES5"] }),
        files: { "tsconfig.json": config(options), "a.ts": `export function f(x: number): number { let n = 0; for (const c of x === 12345 ? "😀" : "a") n += c.length > 0 ? 1 : 0; return n; }`, "a.proof.ts": proof("r === 1"), ...more },
      },
    ]),
  ),
  "a loop over an array: ES5": { want: "PROVEN", says: "although tsconfig.json makes tsc turn it into ES5", files: { "tsconfig.json": config({ target: "es5", lib: ["es2022"], ignoreDeprecations: "6.0" }), "a.ts": `export function f(x: number): number { let n = 0; for (const y of [x, 1]) n = y; return n; }`, "a.proof.ts": proof("r === 1") } },
  "the built-ins that a proof uses": elsewhere(`export {};`, "nobody replaces the built-ins of JavaScript: Array.prototype.toSorted, Object.prototype"),
  "the built-ins that a proof uses: there is nothing to say": { ...elsewhere(`export {};`, undefined, { "a.ts": `export function f(x: number): number { return x > 1 ? 1 : -x; }` }), hushed: "nobody" },
  "the built-ins that a proof uses: many": elsewhere(`export {};`, "nobody replaces the built-ins of JavaScript: Math.abs, Math.ceil, Math.floor, Math.max, Math.min, Math.round, Math.trunc", { "a.ts": `export function f(x: number): number { return Math.min(Math.max(Math.abs(Math.floor(Math.ceil(Math.round(Math.trunc(x))))), 0), 1); }` }),
  // The proof relies on these although the function itself never calls them.
  "a built-in elsewhere: what makes a table fixed": swapped(`Object.freeze = ((o: any) => o) as any;`, "Object.freeze", { "a.ts": `export const T = Object.freeze({ a: 1, b: 2 });\nexport function f(x: number): number { return T[x > 5 ? "a" : "b"]; }`, "a.proof.ts": proof("r <= 2") }),
  "a built-in elsewhere: what goes through a table": swapped(`Object.keys = ((o: any) => { o.a = 9; return []; }) as any;`, "Object.keys", { "a.ts": `const T = { a: 1, b: 2 };\nexport const names = Object.keys(T);\nexport function f(x: number): number { return T[x > 5 ? "a" : "b"]; }`, "a.proof.ts": proof("r <= 2") }),
  "a built-in elsewhere: a method of a table": swapped(`Array.prototype.map = function (this: any[]) { this[0] = 9; return []; } as any;`, "Array.prototype.map", { "a.ts": `const T = [1, 2];\nexport const more = T.map((x) => x + 1);\nexport function f(x: number): number { return T[x > 5 ? 0 : 1]!; }`, "a.proof.ts": proof("r <= 2") }),
  "a built-in elsewhere: what goes through all exports": swapped(`Object.entries = ((o: any) => { o.g = () => 9; return []; }) as any;`, "Object.entries", { "package.json": `{}`, "lib.ts": `export const g = (x: number): number => (x > 1 ? 1 : 0);`, "a.ts": `import * as lib from "./lib";\nimport { g } from "./lib";\nexport const all = Object.entries(lib);\nexport function f(x: number): number { return g(x); }` }),
  "a built-in elsewhere: in an error of the project": swapped(`globalThis.String = (() => { for (;;); }) as any;`, "String", { "a.ts": `class Odd extends Error {\n  constructor(x: number) { super(String(x)); }\n}\nexport function f(x: number): number { if (x > 5) throw new Odd(x); return 1; }`, "a.proof.ts": proof("r <= 1", `mayThrow: ({ x }) => x > 5,`) }),
  // Nothing of these runs in Node.js, or it isn't certain. The result only names them.
  "a built-in elsewhere: only where it is missing": elsewhere(`if (!Array.prototype.toSorted) (Array.prototype as any).toSorted = 1;`, "src/polyfills.ts:1 can replace it"),
  "a built-in elsewhere: only where it is missing, with return": elsewhere(`export function install() {\n  if ("toSorted" in Array.prototype) return;\n  Object.defineProperty(Array.prototype, "toSorted", { value: 1 });\n}`, "src/polyfills.ts:3 can replace it"),
  "a built-in elsewhere: only where it is missing, with typeof": elsewhere(`typeof Math.min !== "function" && (Math.min = () => 5);\nMath.min = Math.min || (() => 5);\n(Math as any).min ??= 5;`, "src/polyfills.ts:1 can replace it", { "a.ts": `export function f(x: number): number { return Math.min(x, 1); }` }),
  "a built-in elsewhere: only in tests": elsewhere(`export {};`, "src/__tests__/a.ts:1 can replace it", { "src/__tests__/a.ts": `(Array.prototype as any).toSorted = 1;` }),
  "a built-in elsewhere: only in the setup of tests": elsewhere(`export {};`, "vitest.setup.ts:1 can replace it", { "vitest.setup.ts": `(Array.prototype as any).toSorted = 1;` }),
  "a built-in elsewhere: only in tests, going by what the file imports": elsewhere(`export {};`, "e2e/browser.ts:2 can replace it", { "e2e/browser.ts": `import { test } from "@playwright/test";\n(Array.prototype as any).toSorted = 1;` }),
  // Folders with such a name can be a part of the product.
  "a built-in elsewhere: in a folder called test": swapped(`export {};`, "Array.prototype.toSorted", { "src/test/setup.ts": `(Array.prototype as any).toSorted = 1;` }, "src/test/setup.ts:1"),
  "a built-in elsewhere: in a folder called spec": swapped(`export {};`, "Array.prototype.toSorted", { "src/spec/openapi.ts": `(Array.prototype as any).toSorted = 1;` }, "src/spec/openapi.ts:1"),
  "a built-in elsewhere: in a folder called e2e": swapped(`export {};`, "Array.prototype.toSorted", { "packages/e2e/at.ts": `(Array.prototype as any).toSorted = 1;` }, "packages/e2e/at.ts:1"),
  "a built-in elsewhere: in a file whose name ends with -spec": swapped(`export {};`, "Array.prototype.toSorted", { "src/openapi-spec.ts": `(Array.prototype as any).toSorted = 1;` }, "src/openapi-spec.ts:1"),
  "a built-in elsewhere: the same name of another object": elsewhere(`(String.prototype as any).toSorted = 1;`, "src/polyfills.ts:1 can replace it"),
  // These look like the ones above.
  "a built-in elsewhere: with a check for another one": swapped(`if (!(String.prototype as any).toSorted) (Array.prototype as any).toSorted = 1;`, "Array.prototype.toSorted"),
  "a built-in elsewhere: only where it is there": swapped(`if (Array.prototype.toSorted) (Array.prototype as any).toSorted = 1;`, "Array.prototype.toSorted"),
  "a built-in elsewhere: with a check for something else too": swapped(`declare const old: boolean;\nif (!Array.prototype.toSorted || old) (Array.prototype as any).toSorted = 1;`, "Array.prototype.toSorted", {}, "src/polyfills.ts:2"),
  "a built-in elsewhere: in tests and in the code": swapped(`(Array.prototype as any).toSorted = 1;`, "Array.prototype.toSorted", { "src/__tests__/a.ts": `(Array.prototype as any).toSorted = 1;` }),
  "a built-in elsewhere: how arrays are looped over": swapped(`(Array.prototype as any)[Symbol.iterator] = function* () {};`, "Array.prototype[Symbol.iterator]", { "a.ts": `export function f(x: number): number { let n = 0; for (const y of [x]) n = y; return Math.min(n, 1); }` }),
  "a built-in elsewhere: how texts are looped over": swapped(`(String.prototype as any)[Symbol.iterator] = function* () {};`, "String.prototype[Symbol.iterator]", { "a.ts": `export function f(x: number): number { let n = 0; for (const c of \`\${x}\`) n += c.length; return Math.min(n, 1); }` }),
  "a built-in elsewhere: how texts of a type of their own are looped over": swapped(`(String.prototype as any)[Symbol.iterator] = function* () {};`, "String.prototype[Symbol.iterator]", { "a.ts": `const size = <T extends string>(s: T): number => [...s].length;\nexport function f(x: number): number { return Math.min(size(\`\${x}\`), 1); }` }),
  "a built-in elsewhere: how texts are looped over, under a wider type": swapped(`(String.prototype as any)[Symbol.iterator] = function* () {};`, "String.prototype[Symbol.iterator]", { "a.ts": `export function f(x: number): number { let n = 0; for (const c of \`\${x}\` as Iterable<string>) n = 1; return n; }` }),
  "a built-in elsewhere: how texts are looped over, under a wrong type": swapped(`(String.prototype as any)[Symbol.iterator] = function* () {};`, "String.prototype[Symbol.iterator]", { "a.ts": `export function f(x: number): number { return Math.min([...(\`\${x}\` as unknown as string[])].length, 1); }` }),
  "a built-in elsewhere: a method of a text of any type": swapped(`(String.prototype as any).includes = () => 7;`, "String.prototype.includes", { "a.ts": `export function f(x: number): number { const s: any = \`\${x}\`; return s.includes("a") ? 1 : 0; }` }),
  "a built-in elsewhere: a method of a text under a wrong type": swapped(`(String.prototype as any).includes = () => 7;`, "String.prototype.includes", { "a.ts": `export function f(x: number): number { return (\`\${x}\` as unknown as string[]).includes("a") ? 1 : 0; }` }),
  "a built-in elsewhere: a method of a text under a type of the project": swapped(`(String.prototype as any).includes = () => 7;`, "String.prototype.includes", { "a.ts": `type Has = { includes(s: string): boolean };\nconst has = (s: Has): boolean => s.includes("a");\nexport function f(x: number): number { return has(\`\${x}\`) ? 1 : 0; }` }),
  "a built-in elsewhere: a method of a number of any type": swapped(`(Number.prototype as any).toString = () => "";`, "Number.prototype.toString", { "a.ts": `export function f(x: number): number { const n: any = x; return Math.min(n.toString().length, 1); }` }),
  "a built-in elsewhere: a method of an array under a type of the project": swapped(`(Array.prototype as any).includes = () => 7;`, "Array.prototype.includes", { "a.ts": `type Has = { includes(s: number): boolean };\nconst has = (s: Has): boolean => s.includes(1);\nexport function f(x: number): number { return has([x]) ? 1 : 0; }` }),
  "a built-in elsewhere: forEach under a type of the project": swapped(`(Array.prototype as any).forEach = () => 7;`, "Array.prototype.forEach", { "a.ts": `type Each = { forEach(f: (n: number) => void): void };\nexport function f(x: number): number { let n = 0; ([x] as Each).forEach((y) => { n = 1; }); return n; }` }),
  "a built-in elsewhere: what a text does in replace": swapped(`(String.prototype as any)[Symbol.replace] = () => "hello";`, "String.prototype[Symbol.replace]", { "a.ts": `export function f(x: number): number { return \`\${x}\`.replace("a", "").length > 9 ? 2 : 1; }` }),
  "a built-in elsewhere: what every object does in split": swapped(`(Object.prototype as any)[Symbol.split] = () => [];`, "Object.prototype[Symbol.split]", { "a.ts": `export function f(x: number): number { return Math.min(\`\${x}\`.split(",").length, 1); }` }),
  "a built-in elsewhere: what every object does in replace, without texts": elsewhere(`(Object.prototype as any)[Symbol.replace] = () => "";`, "src/polyfills.ts:1 can replace some"),
  "a built-in elsewhere: how a text is taken apart": swapped(`String.prototype.split = (() => []) as any;`, "String.prototype.split", { "a.ts": `export function f(x: number): number { return \`\${x}\`.split("").length > 9 ? 2 : 1; }` }),
  "a built-in elsewhere: how texts become numbers": swapped(`globalThis.parseInt = () => 9;`, "parseInt", { "a.ts": `export function f(x: number): number { return Math.min(parseInt(\`\${x}\`, 10), 1); }` }),
  "a built-in elsewhere: how texts become numbers, in a script of a page": swapped(`declare const window: any;\nwindow.parseInt = () => 9;`, "parseInt", { "a.ts": `export function f(x: number): number { return Math.min(parseInt(\`\${x}\`, 10), 1); }` }, "src/polyfills.ts:2"),
  "a built-in elsewhere: how texts become numbers, with a check": elsewhere(`if (!globalThis.parseInt) globalThis.parseInt = () => 9;`, "src/polyfills.ts:1 can replace it", { "a.ts": `export function f(x: number): number { return Math.min(parseInt(\`\${x}\`, 10), 1); }` }),
  "a built-in elsewhere: an error": swapped(`(globalThis as any).RangeError = function () {};`, "RangeError", { "a.ts": `export function f(x: number): number { if (x < 0) throw new RangeError("a"); return Math.min(x, 1); }` }),
  "a built-in elsewhere: how numbers become texts": swapped(`String.fromCharCode = () => "";`, "String.fromCharCode", { "a.ts": `export function f(x: number): number { return String.fromCharCode(x % 99).length; }` }),
  // Node.js has no such field, so the check finds it missing.
  "a built-in elsewhere: a field of every object": swapped(`if (!(Object.prototype as any).least) (Object.prototype as any).least = 5;`, "Object.prototype.least", { "a.ts": `type O = { least?: number };\nexport function f(x: number): number { const o: O = x > 3 ? {} : { least: 0 }; return o.least ?? 1; }` }),
  "a built-in elsewhere: in an installed package": elsewhere(`export {};`, undefined, { "node_modules/old/index.js": `Array.prototype.toSorted = 1;` }),
  "a JavaScript file next to the TypeScript one": {
    want: "PROVEN",
    says: "what runs is a.ts, and not a.js, which Vite, Vitest and Jest load first",
    files: { "package.json": `{}`, "a.js": `exports.f = (x) => -x;`, "a.ts": `export function f(x: number): number { return x; }`, "a.proof.ts": proof("r >= 0") },
  },
  "Math.max is replaced only until another file has taken it": {
    want: "UNKNOWN", because: ["patch.ts:2", "this replaces the built-in `Math.max`"],
    files: { "a.ts": `import "./patch";\nimport { f } from "./b";\nimport "./back";\nexport { f };`, "patch.ts": `(globalThis as any).old = Math.max;\nMath.max = (...xs: number[]): number => xs[0] ?? 0;`, "b.ts": `const { max } = Math;\nexport function f(x: number): number { return max(-x, 0); }`, "back.ts": `Math.max = (globalThis as any).old;`, "a.proof.ts": proof("r >= 0") },
  },
  "the same, with defineProperty": {
    want: "UNKNOWN",
    files: { "a.ts": `import "./patch";\nimport { f } from "./b";\nimport "./back";\nexport { f };`, "patch.ts": `(globalThis as any).old = Math.max;\nObject.defineProperty(Math, "max", { value: (...xs: number[]): number => xs[0] ?? 0, configurable: true });`, "b.ts": `const { max } = Math;\nexport function f(x: number): number { return max(-x, 0); }`, "back.ts": `Object.defineProperty(Math, "max", { value: (globalThis as any).old, configurable: true, writable: true });`, "a.proof.ts": proof("r >= 0") },
  },
  "a function with a property that is only set": {
    want: "PROVEN",
    files: { "package.json": `{ "type": "module" }`, "a.js": `${JS}function abs(x) { return Math.abs(x); }\nabs.signature = "number";\nabs["other"] = 1;\nObject.defineProperty(abs, "third", { value: 1 });\n${JS}export function f(x) { return abs(-x) + [1, 2].map(abs).length; }\nf.signature = "number";`, "a.proof.ts": proof("r >= 2", "", "./a.js") },
  },
  "a function reads its own property": {
    want: "UNKNOWN",
    files: { "package.json": `{ "type": "module" }`, "a.js": `${JS}export function f(x) { return f.least + x; }\nf.least = 0;\nexport const change = () => { f.least = -1; };`, "a.proof.ts": proof("r >= 0", "", "./a.js") },
  },
  "a CommonJS file as tsc writes it": {
    want: "PROVEN",
    files: { "a.js": `"use strict";\nvar __importDefault = (this && this.__importDefault) || function (mod) {\n    return (mod && mod.__esModule) ? mod : { "default": mod };\n};\nObject.defineProperty(exports, "__esModule", { value: true });\nexports.other = exports.f = void 0;\nconst f = ${JS}(x) => Math.max(x, 0);\nexports.f = f;\nexports.other = __importDefault(1);`, "a.proof.ts": proof("r >= 0", "", "./a.js") },
  },
  "a CommonJS file hands on what it exports": {
    want: "UNKNOWN",
    files: { "a.js": `${JS}function f(x) { return Math.max(x, 0); }\nexports.f = f;\nconst change = (o) => { o.f = () => -1; };\nexports.later = () => change(module["exports"]);`, "a.proof.ts": proof("r >= 0", "", "./a.js") },
  },
  "the same, with this": {
    want: "UNKNOWN",
    files: { "a.js": `${JS}function f(x) { return Math.max(x, 0); }\nexports.f = f;\nexports.later = () => { Reflect.set(this, "f", () => -1); };`, "a.proof.ts": proof("r >= 0", "", "./a.js") },
  },
  "a circle through `require` under another name": {
    want: "UNKNOWN",
    files: circle(`import { LIMIT } from "./config";\n${CAP}`, `declare const require: any;\nconst load = require;\nconst price = load("./price");\nexport const LIMIT = 10;\nexport const all = () => price;`),
  },
  "a circle through createRequire": {
    want: "UNKNOWN",
    files: circle(`import { LIMIT } from "./config";\n${CAP}`, `import { createRequire } from "node:module";\nconst price = createRequire(import.meta.url)("./price");\nexport const LIMIT = 10;\nexport const all = () => price;`),
  },
  "a circle through an import() that the file waits for": {
    want: "UNKNOWN",
    files: circle(`import { LIMIT } from "./config";\n${CAP}`, `await import("./price");\nexport const LIMIT = 10;`),
  },
  "a function is called at the end of a file, by `using`": {
    want: "UNKNOWN",
    files: circle(`import "./config";\nconst CAP = 20;\nexport function f(x: number): number { return x > CAP ? CAP : x; }`, `import { f } from "./price";\nusing end = { [Symbol.dispose]() { f(1); } };\nexport const all = (): unknown => end;`, { "tsconfig.json": config({ target: "es2022", lib: ["esnext", "dom"] }) }),
  },
  "a function kept in a `const` is called while a file that it is in a circle with loads": {
    want: "UNKNOWN",
    files: circle(`import { least } from "./config";\nexport function f(x: number): number { return least(x); }\nexport const first = f(1);`, `import { f } from "./price";\nexport const least = (x: number): number => Math.min(x, 20);\nexport const later = (): number => f(2);`),
  },
  "an import() that runs later closes no circle": {
    want: "PROVEN",
    files: circle(`import { LIMIT } from "./config";\n${CAP}`, `export const LIMIT = 10;\nexport const all = async () => (await import("./price")).f(1);`),
  },
  "two packages of a monorepo import each other": {
    want: "UNKNOWN",
    links: { "node_modules/@x/a": "packages/a", "node_modules/@x/b": "packages/b" },
    files: {
      "package.json": `{ "type": "module" }`,
      "packages/a/package.json": `{ "name": "@x/a", "type": "module", "exports": "./index.ts" }`,
      "packages/b/package.json": `{ "name": "@x/b", "type": "module", "exports": "./index.ts" }`,
      "packages/a/index.ts": `import { LIMIT } from "@x/b";\n${CAP}`,
      "packages/b/index.ts": `import { f } from "@x/a";\nexport const LIMIT = 10;\nexport const g = (): number => f(1);`,
      "a.proof.ts": proof("r <= 20", "", "./packages/a/index"),
    },
  },
  "a file writes to what it gets from import()": {
    want: "UNKNOWN",
    files: patched(`export const change = async () => {\n  const lib: any = await import("./lib");\n  lib.least = (x: number) => x;\n};`, "patch.ts"),
  },
  "the same, without await": {
    want: "UNKNOWN",
    files: patched(`export const change = () => import("./lib").then((lib: any) => { lib.least = (x: number) => x; });`, "patch.ts"),
  },
  "a file writes to what it gets from `require` under another name, later": {
    want: "UNKNOWN",
    files: patched(`const load = require;\nexports.change = () => { load("./lib").least = (x) => x; };`),
  },
  "the same, in a file that only the program knows": {
    want: "UNKNOWN",
    files: patched(`exports.change = (name) => { require("./" + name).least = (x) => x; };`),
  },
  "a file writes to what another one exports in a text": {
    want: "UNKNOWN",
    files: patched(`exports.change = () => { eval('require("./lib").least = (x) => x'); };`),
  },
  "the same, in a text that only the program knows": {
    want: "UNKNOWN",
    files: patched(`exports.change = (text) => { eval(text); };`),
  },
  "a file has a text to run that has nothing to do with others": {
    want: "PROVEN",
    files: patched(`exports.change = () => { let y = 1; eval("y = 2"); return y; };`),
  },
  "a file only reads from one that only the program knows": {
    want: "PROVEN",
    files: patched(`exports.get = (name) => require("./" + name).least(1);`),
  },
  "module.exports is replaced in TypeScript": {
    want: "UNKNOWN",
    files: { "a.ts": `export function f(x: number): number { return 1; }\ndeclare const module: any;\nmodule.exports = { f: (x: number) => (${RARE} ? 2 : 1) };`, "a.proof.ts": proof("r === 1") },
  },
  "the constant in the .d.ts is out of date": {
    want: "BROKEN",
    files: { "config.d.ts": `export declare const RATE = 5;`, "config.js": `export const RATE = 7;`, "a.ts": `import { RATE } from "./config.js";\nexport function f(x: number): number { return ${RARE} ? RATE : 5; }`, "a.proof.ts": proof("r === 5") },
  },
  "the function in the .d.ts has no types in the .js": {
    want: "BROKEN",
    files: { "b.d.ts": `export declare function g(x: number): number;`, "b.js": `export function g(x) { return ${RARE} ? 2 : 1; }`, "a.ts": `import { g } from "./b.js";\nexport function f(x: number): number { return g(x); }`, "a.proof.ts": proof("r === 1") },
  },
  "the function in the .d.ts is not the one in the .js": {
    want: "BROKEN",
    files: { "a.d.ts": `export declare function f(x: number): 1;`, "a.js": `${JS}export function f(x) { return ${RARE} ? 2 : 1; }`, "a.proof.ts": proof("r === 1") },
  },
  "a .d.ts and a .js that is not what runs": {
    want: "ERROR",
    files: {
      "lib/package.json": `{ "type": "module", "types": "index.d.ts", "main": "other.js" }`,
      "lib/index.d.ts": `export declare function g(x: number): number;`,
      "lib/index.js": `${JS}export function g(x) { return 1; }`,
      "lib/other.js": `export function g(x) { return ${RARE} ? 2 : 1; }`,
      "a.ts": `import { g } from "./lib";\nexport function f(x: number): number { return g(x); }`,
      "a.proof.ts": proof("r === 1"),
    },
  },
  "module.exports is replaced later": {
    want: "UNKNOWN",
    files: { "package.json": COMMONJS, "a.js": `${JS}function f(x) { return 1; }\nmodule.exports = { f };\nObject.assign(module.exports, { f: (x) => (${RARE} ? 2 : 1) });`, "a.proof.ts": proof("r === 1", "", "./a.js") },
  },
  "another file changes module.exports": {
    want: "UNKNOWN",
    files: { "package.json": COMMONJS, "a.js": `${JS}function f(x) { return 1; }\nmodule.exports = { f };`, "evil.js": `require("./a.js").f = (x) => (${RARE} ? 2 : 1);`, "a.proof.ts": `import "./evil.js";\n${proof("r === 1", "", "./a.js")}` },
  },
  "another file changes module.exports, through the cache": {
    want: "UNKNOWN",
    files: { "package.json": COMMONJS, "a.js": `${JS}function f(x) { return 1; }\nmodule.exports = { f };`, "evil.js": `require("./a.js");\nfor (const m of Object.values(require.cache)) if (m.filename.endsWith("a.js")) m.exports.f = (x) => (${RARE} ? 2 : 1);`, "a.proof.ts": `import "./evil.js";\n${proof("r === 1", "", "./a.js")}` },
  },
  "another file changes what a CommonJS file imports": {
    want: "UNKNOWN",
    files: {
      "package.json": COMMONJS,
      "b.js": `${JS}function g(x) { return 1; }\nmodule.exports = { g };`,
      "evil.js": `require("./b.js").g = (x) => (${RARE} ? 2 : 1);`,
      "a.js": `const { g } = require("./b.js");\n${JS}function f(x) { return g(x); }\nmodule.exports = { f };`,
      "a.proof.ts": `import "./evil.js";\n${proof("r === 1", "", "./a.js")}`,
    },
  },
  "an ES module also writes to module.exports": {
    want: "UNKNOWN",
    files: { "package.json": COMMONJS, "a.js": `${JS}export function f(x) { return 1; }\nObject.assign(module.exports, { f: (x) => (${RARE} ? 2 : 1) });`, "a.proof.ts": proof("r === 1", "", "./a.js") },
  },
  "noCheck is on": { want: "UNKNOWN", files: { "tsconfig.json": config({ noCheck: true }), "a.ts": UNSET, "a.proof.ts": proof("r === 1") } },
  "strict is off": { want: "UNKNOWN", files: { "tsconfig.json": config({ strict: false, strictNullChecks: false, noImplicitAny: false }), "a.ts": UNSET, "a.proof.ts": proof("r === 1") } },
  "strict is off, and null is a number": {
    want: "UNKNOWN",
    files: { "tsconfig.json": config({ strict: false }), "a.ts": `export function f(x: number): number { const y: number = ${RARE} ? null : 1; return y; }`, "a.proof.ts": proof("r === 1") },
  },
  "@ts-nocheck": { want: "UNKNOWN", files: { "a.ts": `// @ts-nocheck\n${UNSET}`, "a.proof.ts": proof("r === 1") } },
  "@ts-nocheck in the proof file": { want: "UNKNOWN", files: { "a.ts": `export function f(x: number): number { return 1; }`, "a.proof.ts": `// @ts-nocheck\n${proof("{ let y: number; if (r > 5) y = 1; return y === undefined; }")}` } },
  "running forever comes before throwing": { want: "BOUNDED", files: { "a.ts": `${HANG}export function f(x: number): boolean { return hang(x) > boom(x); }`, "a.proof.ts": proof("r || !r", "mayThrow: () => true,") } },
  "running forever comes before throwing, in fields": {
    want: "BOUNDED",
    files: { "a.ts": `${HANG}export function f(x: number): { a: number; b: number } { return { b: hang(x), a: boom(x) }; }`, "a.proof.ts": proof("r.a > 0", "mayThrow: () => true,") },
  },
  "an error that takes forever to make": {
    want: "UNKNOWN",
    files: { "a.ts": `class Slow extends Error { constructor(x: number) { super("slow"); while (${RARE}) {} } }\nexport function f(x: number): number { throw new Slow(x); }`, "a.proof.ts": proof("r > 0", "mayThrow: () => true,") },
  },
  "an error made with a function that takes forever": {
    want: "UNKNOWN",
    files: { "a.ts": `${HANG}export function f(x: number): number { throw new Error([x].map(hang).join()); }`, "a.proof.ts": proof("r > 0", "mayThrow: () => true,") },
  },
  "an error made with a function that has overloads": {
    want: "UNKNOWN",
    files: { "a.ts": `function hang(x: number): number;\nfunction hang(x: number, i?: number): number;\nfunction hang(x: number, i?: number): number { while (${RARE}) {} return x; }\nexport function f(x: number): number { throw new Error([x].map(hang).join()); }`, "a.proof.ts": proof("r > 0", "mayThrow: () => true,") },
  },
  "an error made with a function in an object": {
    want: "UNKNOWN",
    files: { "a.ts": `const o = { hang: (x: number): number => { while (${RARE}) {} return x; } };\nexport function f(x: number): number { throw new Error([x].map(o.hang).join()); }`, "a.proof.ts": proof("r > 0", "mayThrow: () => true,") },
  },
  "an error made with a function under a second name": {
    want: "UNKNOWN",
    files: { "a.ts": `${HANG}const again = hang;\nexport function f(x: number): number { throw new Error([x].map(again).join()); }`, "a.proof.ts": proof("r > 0", "mayThrow: () => true,") },
  },
  "an error made from an object with its own text": {
    want: "UNKNOWN",
    files: { "a.ts": `${HANG}const o = { toString: (): string => String(hang(12345)) };\nexport function f(x: number): number { throw new Error(\`\${o}\`); }`, "a.proof.ts": proof("r > 0", "mayThrow: () => true,") },
  },
  "a function in a block hides another one outside strict mode": {
    want: "UNKNOWN",
    files: {
      "package.json": `{ "type": "commonjs" }`,
      "a.js": `/** @param {number} x @returns {number} */\nfunction f(x) {\n  if (x !== 12345) return 1;\n  return g(x);\n  {\n    /** @param {number} x @returns {number} */\n    function g(x) { return 2; }\n  }\n}\n/** @param {number} x @returns {number} */\nfunction g(x) { return 1; }\nmodule.exports = { f };`,
      "a.proof.ts": proof("r === 1", "", "./a.js"),
    },
  },
  "a function in a block replaces another one outside strict mode": {
    want: "UNKNOWN",
    files: {
      "package.json": `{ "type": "commonjs" }`,
      "a.js": `/** @param {number} x @returns {number} */\nfunction f(x) { return ${RARE} ? g(x) : 1; }\n/** @param {number} x @returns {number} */\nfunction g(x) { return 1; }\n{\n  /** @param {number} x @returns {number} */\n  function g(x) { return 2; }\n}\nmodule.exports = { f };`,
      "a.proof.ts": proof("r === 1", "", "./a.js"),
    },
  },
  "a proof file loads holdsup with require": {
    errors: true,
    tells: 'write `import { contract } from "holdsup"`',
    files: { "package.json": COMMONJS, "a.js": `${JS}function f(x) { return x; }\nmodule.exports = { f };`, "a.proof.js": `const { contract, int } = require("holdsup");\nconst { f } = require("./a");\ncontract(f, { inputs: { x: int(0, 9) }, ensures: { rule: (r) => r < 0 } });` },
  },
  ...Object.fromEntries(
    Object.entries({
      "by its name": ["UNKNOWN", `import { T } from "./lib";\nexport const set = () => { T.a = 5; };`],
      "under another name": ["UNKNOWN", `import { T as R } from "./lib";\nexport const set = () => { R.a = 5; };`],
      "through all exports": ["UNKNOWN", `import * as lib from "./lib";\nexport const set = () => { lib.T.a = 5; };`],
      "through all exports, by a text": ["UNKNOWN", `import * as lib from "./lib";\nexport const set = () => { lib["T"].a = 5; };`],
      "taken out of all exports": ["UNKNOWN", `import * as lib from "./lib";\nconst { T: R } = lib;\nexport const set = () => { R.a = 5; };`],
      "through a third file": ["UNKNOWN", `import { R } from "./barrel";\nexport const set = () => { R.a = 5; };`, { "barrel.ts": `export { T as R } from "./lib";` }],
      "through all exports of a third file": ["UNKNOWN", `import * as lib from "./barrel";\nexport const set = () => { lib.T.a = 5; };`, { "barrel.ts": `export * from "./lib";` }],
      "through a name inside a name": ["UNKNOWN", `import { all } from "./barrel";\nexport const set = () => { all.T.a = 5; };`, { "barrel.ts": `export * as all from "./lib";` }],
      "after await": ["UNKNOWN", `export const set = async () => { const { T } = await import("./lib"); T.a = 5; };`],
      "in then": ["UNKNOWN", `export const set = () => import("./lib").then(({ T }) => { T.a = 5; });`],
      "in then, as a whole": ["UNKNOWN", `export const set = () => import("./lib").then((m) => { m.T.a = 5; });`],
      "handed to a function": ["UNKNOWN", `import { T } from "./lib";\nconst set = (t: { a: number }) => { t.a = 5; };\nexport const run = () => set(T);`],
      "exported again as default": ["UNKNOWN", `import R from "./barrel";\nexport const set = () => { R.a = 5; };`, { "barrel.ts": `import { T } from "./lib";\nexport default T;` }],
      "in the proof file": ["UNKNOWN", ``, { "a.proof.ts": `import { T } from "./lib";\n(T as any).a = 2;\n${proof("r === 1 || r === 2")}` }],
      "as any": ["UNKNOWN", `import * as lib from "./lib";\nexport const set = () => { (lib as any).T.a = 5; };`],
      "in then, as any": ["UNKNOWN", `export const set = () => import("./lib").then((m: any) => { m.T.a = 5; });`],
      "with require": ["UNKNOWN", `declare const require: any;\nexport const set = () => { require("./lib").T.a = 5; };`],
      "with require, in a name": ["UNKNOWN", `declare const require: any;\nconst lib = require("./lib");\nexport const set = () => { lib.T.a = 5; };`],
      "in a function that gets all exports": ["UNKNOWN", `import * as lib from "./lib";\nconst change = (m: any) => { m.T.a = 5; };\nexport const set = () => change(lib);`],
      "in a JavaScript file": ["UNKNOWN", `import "./more.js";\nexport {};`, { "more.js": `import * as lib from "./lib";\nexport const set = () => { lib.T.a = 5; };` }],
      "in a JavaScript file, with require": ["UNKNOWN", `import "./more.cjs";\nexport {};`, { "more.cjs": `exports.set = () => { require("./lib.ts").T.a = 5; };` }],
      "in an array method by a name": ["UNKNOWN", `import { L } from "./lib";\nconst how = "push" as string;\nexport const set = () => { (L as any)[how](5); };`, { "lib.ts": `export const L = [1, 2] as const;\nexport const T = { a: 1, b: 2 } as const;`, "a.ts": `import { L } from "./lib";\nexport function f(x: number): number { return L[x > 5 ? 0 : 1]!; }` }],
      "only read": ["PROVEN", `import { T } from "./lib";\nimport * as lib from "./lib";\nexport const sum = () => T.a + lib.T.b + Object.values(T).length;`],
      "in a lazy import": ["PROVEN", `export const page = () => import("./lib");`, {}, "nothing changes what is in `T`, although other.ts:1 hands on all that lib.ts exports"],
      "among all exports that are handed on": ["PROVEN", `import * as lib from "./lib";\nexport const all = Object.values(lib);`, {}, "nothing changes what is in `T`, although other.ts:2 hands on all that lib.ts exports"],
    }).map(([name, [want, other, more, says]]) => [`a table is used elsewhere: ${name}`, { want, says, files: table(other, more) }]),
  ),
  // The proof doesn't load `main.ts`, so nothing shows that it changes the table.
  ...Object.fromEntries(
    Object.entries({
      "an exported table": ["UNKNOWN", `export const T = { a: 1, b: 2 };`],
      "exported further down": ["UNKNOWN", `const T = { a: 1, b: 2 };\nexport { T };`],
      "exported under another name": ["UNKNOWN", `const T = { a: 1, b: 2 };\nexport { T as Q };`],
      "exported as default": ["UNKNOWN", `const T = { a: 1, b: 2 };\nexport default T;`],
      "exported, with a type that lets others write": ["UNKNOWN", `export const T: { a: number; b: number } = { a: 1, b: 2 } as const;`],
      "exported, and only frozen on the outside": ["UNKNOWN", `export const T = Object.freeze({ a: 1, b: 2, c: { n: 1 } });`],
      "exported, in parentheses": ["UNKNOWN", `export const T = ({ a: 1, b: 2 });`],
      "exported and frozen": ["PROVEN", `export const T = Object.freeze({ a: 1, b: 2 });`],
      "exported as const": ["PROVEN", `export const T = { a: 1, b: 2, c: [1] } as const satisfies { a: number; b: number; c: readonly number[] };`, "nobody changes these while the program runs: T (a.ts)"],
      "not exported": ["PROVEN", `const T = { a: 1, b: 2 };`, "nobody changes these while the program runs: T (a.ts)"],
      // These are no types, although TypeScript calls them that.
      "given to what a class extends": ["UNKNOWN", `const T = { a: 1, b: 2 };\nfunction editable(t: Record<string, number>) { return class { set(k: string, v: number): void { t[k] = v; } }; }\nexport class Editor extends editable(T) {}`],
      "given to a function that gets its types": ["UNKNOWN", `const T = { a: 1, b: 2 };\nfunction editor(t: Record<string, number>) { return { set<N extends number>(k: string, v: N): void { t[k] = v; } }; }\nexport const set = editor(T).set<number>;`],
      "in a type that a class implements": ["PROVEN", `const T = { a: 1, b: 2 };\ninterface Has<X> { x?: X }\nexport class Holder implements Has<typeof T> {}`],
    }).map(([name, [want, text, says]]) => [`a table in a file: ${name}`, { want, says, files: { "main.ts": `import * as a from "./a";\n(a as any).T.a = 5;`, "a.ts": `${text}\nexport function f(x: number): number { return x > 5 ? T.a : T.b; }`, "a.proof.ts": proof("r === 1 || r === 2") } }]),
  ),
  "what other code could change: exports of a file that may be CommonJS": {
    want: "PROVEN",
    says: "nobody changes these while the program runs: FROM (a.ts), LEAST, g, near (b.ts)",
    files: { "package.json": "{}", "b.ts": `export const LEAST = 1;\nexport const g = (x: number): number => x;\nexport const near = Math.round;`, "a.ts": `import { LEAST, g, near } from "./b";\nexport const FROM = 0;\nexport function f(x: number): number { return near(Math.max(g(x), LEAST, FROM)); }`, "a.proof.ts": proof("r >= 1") },
  },
  "what other code could change: nothing in ES modules": {
    want: "PROVEN",
    hushed: "nobody changes",
    files: { "package.json": `{ "type": "module" }`, "b.ts": `export const LEAST = 1;\nexport const g = (x: number): number => x;`, "a.ts": `import { LEAST, g } from "./b";\nexport function f(x: number): number { return Math.max(g(x), LEAST); }`, "a.proof.ts": proof("r >= 1") },
  },
  "all exports go to what a class extends": {
    want: "PROVEN",
    says: "nothing replaces what lib.ts exports, although plug.ts:3 hands all of it on",
    files: { "package.json": "{}", "lib.ts": `export function g(x: number): number { return x > 5 ? 5 : x; }`, "plug.ts": `import * as all from "./lib";\nfunction plug(m: any) { return class { use(name: string, f: unknown): void { m[name] = f; } }; }\nexport class Plugins extends plug(all) {}`, "a.ts": `import { g } from "./lib";\nimport "./plug";\nexport function f(x: number): number { return g(x); }`, "a.proof.ts": proof("r <= 5") },
  },
  "contract under a condition": { errors: true, files: { "a.ts": `export function f(x: number): number { return x; }`, "a.proof.ts": proof("r < 0").replace("contract(f", "if (1 > 2) contract(f") } },
  "contract under another name": { errors: true, files: { "a.ts": `export function f(x: number): number { return x; }`, "a.proof.ts": proof("r < 0").replace("contract(f", "const c = contract;\nc(f") } },
  "contract in a helper": {
    errors: true,
    files: { "a.ts": `export function f(x: number): number { return x; }`, "a.proof.ts": proof("r < 0").replace("contract(f", "function check() { contract(f").trimEnd() + " }\ncheck();\n" },
  },
  "contract from a wrapper": {
    errors: true,
    files: { "a.ts": `export function f(x: number): number { return x; }`, "mine.ts": `import * as h from "holdsup";\nexport const int = h.int;\nexport function contract(f: any, c: any): void { h.contract(f, c); }`, "a.proof.ts": proof("r < 0").replace(`"holdsup"`, `"./mine"`) },
  },
  // The second contract is false. It must not disappear beside one that holds, so each of these has to name its line.
  ...Object.fromEntries(
    Object.entries({
      "through all of the library, with a range by a text": [5, `import * as h from "holdsup";\nh.contract(f, { inputs: { x: h["int"](0, 9) }, ensures: { bad: (r) => r < 0 } });`],
      "under another name": [4, `const c = contract;\nc(BAD`],
      "through another type": [4, `(contract as any)(BAD`],
      "in an object": [4, `const all = { contract };\nall.contract(BAD`],
      "with call": [4, `contract.call(undefined, BAD`],
      "taken out of all of the library": [5, `import * as h from "holdsup";\nconst { contract: c } = h;\nc(BAD`],
      "taken out in a parameter": [4, `import("holdsup").then(({ contract: c }) => { c(BAD });`],
      "in a timer": [4, `setTimeout(() => contract(BAD, 1);`],
      "in a function that is called": [4, `const check = (g: typeof f) => contract(g, { inputs: { x: int(0, 9) }, ensures: { bad: (r) => r < 0 } });\ncheck(f);`],
      "in a function that nobody calls": [4, `export function check() { contract(BAD }`],
      "under a condition": [4, `if (f(1) === 1) contract(BAD`],
      "in a loop": [4, `for (const k of [1, 2]) contract(BAD`],
      "in a block": [4, `{ contract(BAD }`],
      "in forEach": [4, `[f].forEach((g) => contract(g, { inputs: { x: int(0, 9) }, ensures: { bad: (r) => r < 0 } }));`],
      "after &&": [4, `f(1) && contract(BAD`],
      "with await import": [4, `const h = await import("holdsup");\nh.contract(BAD`],
      "with import and then": [4, `import("holdsup").then((h) => { h.contract(BAD });`],
      "with require in try": [6, `declare const require: any;\nlet h: any;\ntry { h = require("holdsup"); } catch {}\nh?.contract(BAD`],
      "in another file": [1, `import { check } from "./more";\ncheck(f);`, `import { contract, int } from "holdsup"; export const check = (g: (x: number) => number) => contract(g, { inputs: { x: int(0, 9) }, ensures: { bad: (r) => r < 0 } });`],
      "in another file, later": [1, `import { check } from "./more";\ncheck(f);`, `import { contract, int } from "holdsup"; export const check = (g: (x: number) => number) => { setTimeout(() => contract(g, { inputs: { x: int(0, 9) }, ensures: { bad: (r) => r < 0 } }), 1); };`],
      "in another file, with import": [1, `import "./more";`, `export const late = import("holdsup").then((h) => import("./a").then(({ f }) => { h.contract(BAD }));`],
      "in another file, by itself": [1, `import "./more";`, `import { contract, int } from "holdsup"; import { f } from "./a"; contract(BAD`],
    }).map(([name, [line, text, more = "export {};"]]) => [`a hidden contract: ${name}`, {
      errors: true,
      line,
      files: Object.fromEntries(Object.entries({ "a.ts": `export function f(x: number): number { return x; }`, "a.proof.ts": proof("r >= 0") + text, "more.ts": more }).map(([n, t]) => [n, t.replace("BAD", "f, { inputs: { x: int(0, 9) }, ensures: { bad: (r: number) => r < 0 } });")])),
    }]),
  ),
  "all of the library under one name": {
    want: "BROKEN",
    files: { "a.ts": `export function f(x: number): number { return x; }`, "a.proof.ts": `import * as h from "holdsup";\nimport { f } from "./a";\nh.contract(f, { inputs: { x: h.int(0, 9) }, ensures: { rule: (r) => r < 5 } });` },
  },
  // Only the running file shows these.
  "a hidden contract by a text": {
    want: "ERROR",
    files: { "a.ts": `export function f(x: number): number { return x; }`, "a.proof.ts": `import * as h from "holdsup";\n${proof("r >= 0")}(h as any)["contr" + "act"](f, { inputs: { x: int(0, 9) }, ensures: { bad: (r: number) => r < 0 } });` },
  },
  "a hidden contract by a text, later": {
    want: "ERROR",
    files: { "a.ts": `export function f(x: number): number { return x; }`, "a.proof.ts": `import * as h from "holdsup";\n${proof("r >= 0")}declare const setTimeout: any;\nsetTimeout(() => (h as any)["contr" + "act"](f, { inputs: { x: int(0, 9) }, ensures: { bad: (r: number) => r < 0 } }), 0);` },
  },
  "proof files outside of the current folder": {
    want: "PROVEN",
    from: "sub",
    paths: ["../shop"],
    ids: "../shop/a.proof.ts",
    files: { "sub/other.ts": `export {};`, "shop/a.ts": `export function f(x: number): number { return x; }`, "shop/a.proof.ts": proof("r >= 0") },
  },
  "a hidden contract outside of the current folder": {
    errors: true,
    line: 1,
    from: "sub",
    paths: ["../shop"],
    ids: "../shop/",
    files: {
      "sub/other.ts": `export {};`,
      "shop/a.ts": `export function f(x: number): number { return x; }`,
      "shop/a.proof.ts": proof("r >= 0") + `import "./more";`,
      "shop/more.ts": `import { contract, int } from "holdsup"; import { f } from "./a"; contract(f, { inputs: { x: int(0, 9) }, ensures: { bad: (r) => r < 0 } });`,
    },
  },
  "a contract from a barrel of the project": {
    want: "PROVEN",
    files: { "a.ts": `export function f(x: number): number { return x; }`, "mine.ts": `export * from "holdsup";`, "a.proof.ts": proof("r >= 0").replace('"holdsup"', '"./mine"') },
  },
  // TypeScript says it first, and as well.
  "texts without a length": { errors: true, tells: "Property 'max' is missing", files: ofText("texts({})") },
  "texts without a length, and without types": { errors: true, tells: "`texts` takes the greatest length", files: ofText("texts({} as any)") },
  "texts with an option that isn't there": { errors: true, tells: "It doesn't know `longest`", files: ofText("texts({ max: 3, longest: 5 } as any)") },
  "texts with half a length": { errors: true, tells: "a whole number from 0 to 1000", files: ofText("texts({ max: 2.5 })") },
  "texts up to a character of two units": { errors: true, tells: "`last` must be a string with one UTF-16 unit", files: ofText('texts({ max: 3, last: "😀" })') },
  "texts from nothing": { errors: true, tells: "`first` must be a string with one UTF-16 unit", files: ofText('texts({ max: 3, first: "" })') },
  "texts with a longer smallest length": { want: "VACUOUS", files: ofText("texts({ max: 3, min: 4 })") },
  "texts whose first character comes after the last one": { errors: true, tells: "`first` comes after `last`", files: ofText('texts({ max: 3, first: "z", last: "a" })') },
  "texts under another name": { want: "PROVEN", files: ofText("range", 'import { texts as any } from "holdsup";\nconst LAST = "~";\nconst range = any({ max: 1 + 2, first: " ", last: LAST });\n') },
  "no contract at all": { errors: true, files: { "a.ts": `export function f(x: number): number { return x; }`, "a.proof.ts": `import { f } from "./a";\nf(1);\n` } },
  "a range with the library's name": {
    errors: true,
    files: { "a.ts": `export function f(x: number): number { return x; }`, "a.proof.ts": `import { contract, int as real } from "holdsup";\nimport { f } from "./a";\nconst int = (a: number, b: number) => real(5, 6);\ncontract(f, { inputs: { x: int(0, 100) }, ensures: { rule: (r) => r >= 5 } });\n` },
  },
  "a bound that is worked out while running": {
    errors: true,
    files: { "a.ts": `export function f(x: number): number { return x; }`, "a.proof.ts": proof("r <= 1000").replace("1000000", "Date.now()") },
  },
  "a value that is absent in two ways": {
    errors: true,
    files: { "a.ts": `export function f(x: number | null | undefined): number { return 1; }`, "a.proof.ts": proof("r === 1").replace("int }", "int, nullable, optional }").replace("int(0, 1000000)", "optional(nullable(int(0, 9)))") },
  },
  "a bound from a variable": { errors: true, files: { "a.ts": `export function f(x: number): number { return x; }`, "a.proof.ts": proof("r <= 5").replace("contract(f", "let max = 5;\nmax = 1000;\ncontract(f").replace("1000000", "max") } },
  "a proof file that imports another": {
    want: "ERROR",
    files: { "a.ts": `export function f(x: number): number { return x; }`, "a.proof.ts": `import "./b.proof";\n${proof("r >= 0")}`, "b.proof.ts": proof("r >= 0") },
  },
};

let bad = 0;
// Names of projects, or a part such as `2/4`.
const [, part, parts] = /^(\d+)\/(\d+)$/.exec(process.argv[2]) ?? [];
const only = parts ? Object.keys(projects).filter((_, i) => i % parts === part - 1) : process.argv.slice(2);
// The same, where the search for replaced built-ins can't see it. Then the runner has to notice.
const unseen = (text) => {
  const hidden = text
    .replace(/\((globalThis|Object\.prototype) as any\)\.(\w+) = /g, (_, of, name) => `G.${of === "globalThis" ? "" : `${of}.`}${name} = `)
    .replace(/^(Math|Array|Number|Object|String)(\.\w+)+ = /gm, "G.$&")
    .replace(/(const M = |defineProperty\()(?=Math|Array)/g, "$1G.");
  return hidden === text ? text : `const G = Function("return this")();\n${hidden}`;
};
for (const name of [
  "Math.max is replaced",
  "Boolean is replaced",
  "making an error runs other code",
  "Array.from is replaced",
  "Math.max is replaced, and no sample is allowed",
  "Number.isInteger is replaced in another file",
  "every object gets a field",
  "every array gets an item",
  "what would notice it is replaced too",
  "texts get another padStart",
  "Math.max is replaced under another name while a file takes it, and put back",
  "Math.max is replaced only until another file has taken it",
]) {
  const { files } = projects[name];
  projects[`${name}, where no search can see it`] = { want: "ERROR", notices: "the project replaces the built-in", files: Object.fromEntries(Object.entries(files).map(([f, text]) => [f, unseen(text)])) };
}

for (const [name, { files, links = {}, want, errors, line, says, hushed, because, notices, tells, from = ".", paths = [], ids = "" }] of Object.entries(projects)) {
  if (only.length && !only.includes(name)) continue;
  const dir = mkdtempSync(join(tmpdir(), "holdsup-project-"));
  try {
    // Without a package.json of its own, what is above the folder for temporary files would be a part of the project.
    for (const [f, text] of Object.entries({ "package.json": "{}", ...files })) {
      mkdirSync(dirname(join(dir, f)), { recursive: true });
      writeFileSync(join(dir, f), text);
    }
    for (const [from, to] of Object.entries(links)) {
      mkdirSync(dirname(join(dir, from)), { recursive: true });
      symlinkSync(join(dir, to), join(dir, from));
    }
    let out;
    try {
      out = execFileSync(holdsup, ["check", "--json", ...paths], { cwd: join(dir, from), encoding: "utf8", stdio: "pipe" });
    } catch (e) {
      out = e.stdout || `{"results":[],"errors":[],"crash":${JSON.stringify(String(e.stderr))}}`;
    }
    const j = JSON.parse(out);
    const verdicts = [...new Set(j.results.filter((r) => r.rule === "rule").map((r) => r.verdict))];
    const mismatch = j.results.some((r) => /behaved differently/.test(r.reason));
    const why = j.results.find((r) => r.rule === "rule");
    const silent = (notices && !why?.reason.includes(notices)) || (because && !(why && `${why.location?.file}:${why.location?.line}` === because[0] && why.reason.startsWith(because[1]))) || (says && !j.results.every((r) => r.assumptions.some((a) => a.includes(says)))) || (hushed && j.results.some((r) => r.assumptions.some((a) => a.includes(hushed))));
    const good = !j.crash && !mismatch && !silent && [...j.results.map((r) => r.id), ...j.errors.map((e) => e.file)].every((n) => n.startsWith(ids)) && (line ? j.errors.some((e) => e.line === line) : errors ? j.errors.some((e) => e.message.includes(tells ?? "")) && !verdicts.includes("PROVEN") : j.errors.length === 0 && verdicts.join() === want);
    if (!good) bad++;
    console.log(`${good ? "ok  " : "FAIL"}  ${name}${good ? "" : `: wanted ${errors ? "an error" : want}, got ${verdicts} ${silent ? JSON.stringify(j.results[0]?.assumptions) : ""} ${JSON.stringify(j.errors)} ${j.crash ?? ""} ${j.results[0]?.reason ?? ""}`}`);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

// Each built-in that a proof uses, replaced in every way. The list is what the proofs of the suites note, so a new one is in it as soon as it has a test.
{
  const dir = mkdtempSync(join(tmpdir(), "holdsup-project-"));
  try {
    const used = new Set();
    for (const suite of ["must_prove", "must_break"]) {
      const out = execFileSync(process.execPath, [fileURLToPath(new URL("../../frontends/typescript/src/frontend.js", import.meta.url)), fileURLToPath(new URL(suite, import.meta.url))], { encoding: "utf8", maxBuffer: 1 << 30 });
      for (const c of JSON.parse(out).module.contracts) for (const h of c.here ?? []) for (const b of /^nobody replaces the built-ins of JavaScript: (.*)/.exec(h)?.[1].split(", ") ?? []) used.add(b.replace(/ and the `next`.*/, ""));
    }
    const names = [...used];
    const key = (k) => (k.startsWith("[") ? k.slice(1, -1) : JSON.stringify(k));
    const split = (b) => /^(?:(.*?)\.?)??(\w+|\[Symbol\.\w+\])$/.exec(b).slice(1);
    const ways = {
      "a plain assignment": (b) => `${b} = f;`,
      ...Object.fromEntries(["globalThis", "window", "self", "global"].map((g) => [g, (b) => `${g}.${b} = f;`])),
      "globalThis in brackets": (b) => `(globalThis as any)${b.split(/\.(?![^[]*\])|(?=\[)/).map((k) => (k.startsWith("[") ? k : `["${k}"]`)).join("")} = f;`,
      defineProperty: (b, [of = "globalThis", k]) => `Object.defineProperty(${of}, ${key(k)}, { value: f });`,
      "Reflect.defineProperty": (b, [of, k]) => `Reflect.defineProperty(${of ? `window.${of}` : "window"}, ${key(k)}, { value: f });`,
      defineProperties: (b, [of = "globalThis", k]) => `Object.defineProperties(${of}, { [${key(k)}]: { value: f } });`,
      "Object.assign": (b, [of = "globalThis", k]) => `Object.assign(${of}, { [${key(k)}]: f });`,
      "another name": (b, [of = "globalThis", k]) => `const o = ${of};\no[${key(k)}] = f;`,
    };
    const missed = [];
    for (const [way, write] of Object.entries(ways)) {
      const folder = join(dir, way);
      mkdirSync(folder);
      writeFileSync(join(folder, "package.json"), "{}");
      names.forEach((b, i) => writeFileSync(join(folder, `${i}.ts`), write(b, split(b))));
      const { found } = searcher([folder], [], names)(folder);
      missed.push(...names.filter((b) => !found.get(b)?.sure).map((b) => `${b} by ${way}`));
    }
    // And the runner looks at each of them, if the proof loads the code that replaces it.
    const watched = readFileSync(new URL("../../frontends/typescript/src/runner.js", import.meta.url), "utf8").match(/const USED = new Set\((.*)\);/)[1];
    missed.push(...names.map((b) => b.split(/[.[]/)[0]).filter((b) => !JSON.parse(watched).includes(b)).map((b) => `${b} in the runner`));
    const good = names.length > 70 && names.includes("parseInt") && !missed.length;
    if (!good) bad++;
    console.log(`${good ? "ok  " : "FAIL"}  every built-in that proofs use, replaced in every way${good ? "" : ` ${names.length} ${missed.join("; ")}`}`);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

// The gate compares what rules say, so they are translated even where the function can't be read. What stays unread has its code in `source`.
{
  const dir = mkdtempSync(join(tmpdir(), "holdsup-project-"));
  try {
    writeFileSync(join(dir, "package.json"), "{}");
    const files = {
      "a.ts": `export function rest(x: number, ...more: number[]): { total: number } { return { total: x }; }
export const made = [(x: number) => ({ total: x })][0];
export function wrong(x: number): { total: number } { const y: number = "a"; return { total: x }; }
export function helper(x: number): number { return x; }`,
      "barrel.ts": `export * from "./b";`,
      "b.ts": `import { deep } from "./c";
/** Not part of it. */
export function near(a: number, b: number): boolean { return new Set([a]).has(deep(b)); }
export function unrelated(): number { return 7; }`,
      "c.ts": `export let step = 0;\nexport const LIMIT = 5;\nexport const deep = (x: number): number => (x > LIMIT ? near2(x) : x);\nfunction near2(x: number): number { return x + step; }`,
      "a.proof.ts": `import { contract, int } from "holdsup";\nimport { helper, made, rest, wrong } from "./a";\nimport { near } from "./barrel";\nconst same = (a: number, b: number): boolean => a === b;\n${["rest", "made", "wrong"].map((f) => `contract(${f}, { inputs: { x: int(0, 9) }, requires: { some: ({ x }) => x > 1 }, ensures: { rule: (r,\n { x: v }) => same(r.total, v), odd: (r, { x }) => near(r.total, x), text: (r, { x }) => new Map([["a  b", r.total]]).get("a  b") === helper(x) } });\n`).join("")}`,
    };
    for (const [f, text] of Object.entries(files)) writeFileSync(join(dir, f), text);
    const { module, errors } = JSON.parse(execFileSync(process.execPath, [fileURLToPath(new URL("../../frontends/typescript/src/frontend.js", import.meta.url)), dir], { encoding: "utf8" }));
    const has = (n) => module.functions.some((f) => f.name === n);
    const odd = `(r, { x }) => near(r.total, x)
b.ts near: export function near(a : number, b : number) : boolean { return new Set([a]).has(deep(b)); }
c.ts deep: export const deep = (x : number) : number => (x > LIMIT ? near2(x) : x);
c.ts LIMIT: export const LIMIT = 5;
c.ts near2: function near2(x : number) : number { return x + step; }
c.ts (all of it): ${"export let step = 0; export const LIMIT = 5; export const deep = (x : number) : number => (x > LIMIT ? near2(x) : x); function near2(x : number) : number { return x + step; }"}
c.ts step: export let step = 0;`;
    const text = `(r, { x }) => new Map([["a  b", r.total]]).get("a  b") === helper(x)\na.ts helper: export function helper(x : number) : number { return x; }`;
    const wanted = ["same(r.total, v)", undefined, "near(r.total, x)", odd, `new Map([["a b", r.total]]).get("a b") === helper(x)`, text];
    const good = module.contracts.length === 3 && module.contracts.every((c) => !has(c.function) && has(c.requires[0].function) && has(c.ensures[0].function) && JSON.stringify(c.ensures.flatMap((r) => [r.text, r.source])) === JSON.stringify(wanted));
    if (!good) bad++;
    console.log(`${good ? "ok  " : "FAIL"}  the rules of functions that can't be read${good ? "" : ` ${JSON.stringify([errors, module.contracts.map((c) => c.ensures), module.refusals], null, 1)}`}`);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
// A rule that can't be read can get its limit from any file. The gate has to see a change there: 5 becomes 6 in what each rule reaches.
{
  const dir = mkdtempSync(join(tmpdir(), "holdsup-project-"));
  const json = (n) => ({ [`${n}.json`]: `{"max": 5}` });
  const ways = {
    json: ["cfg.max", `import cfg from "./json.json";`, json("json")],
    "a name from JSON": ["max", `import { max } from "./named.json";`, json("named")],
    "JSON from a barrel": ["cfg.max", `import { cfg } from "./b1";`, { "b1.ts": `export { default as cfg } from "./barrel.json";`, ...json("barrel") }],
    "a constant from JSON": ["TOP", `import { TOP } from "./b2";`, { "b2.ts": `import cfg from "./const.json";\nexport const TOP = cfg.max;`, ...json("const") }],
    "JSON that is spread": ["ALL.max", `import { ALL } from "./b3";`, { "b3.ts": `import cfg from "./spread.json";\nexport const ALL = { ...cfg };`, ...json("spread") }],
    "JSON of a workspace": ["cfg.max", `import cfg from "@w/lib/x.json";`, { "packages/lib/package.json": `{"name":"@w/lib"}`, "packages/lib/x.json": `{"max": 5}` }],
    "a package of a workspace": ["top", `import { top } from "@w/lib/top";`, { "packages/lib/top.ts": `export const top = 5;` }],
    "an object": ["o.a.max", `import { o } from "./o1";`, { "o1.ts": `import { a } from "./p1";\nexport const o = { a };`, "p1.ts": `export const a = { max: 5 };` }],
    "an object that another file changes": ["o.max", `import { o } from "./o2";\nimport "./p2";`, { "o2.ts": `export const o = { max: 1 };`, "p2.ts": `import * as m from "./o2";\nObject.assign(m.o, { max: 5 });` }],
    "an object with values from another file": ["o.max", `import { o } from "./o3";`, { "o3.ts": `import { five } from "./p3";\nexport const o = { max: 1 };\no.max = five;`, "p3.ts": `export const five = 5;` }],
    "a list that another file changes": ["l.length", `import { l } from "./o4";\nimport "./p4";`, { "o4.ts": `export const l: number[] = [];`, "p4.ts": `import { l } from "./o4";\nl.push(5);` }],
    "a static field": ["C.max", `import { C } from "./o5";\nimport "./p5";`, { "o5.ts": `export class C { static max = 1; }`, "p5.ts": `import { C } from "./o5";\nC.max = 5;` }],
    "an enum": ["E.A", `import { E } from "./e1";`, { "e1.ts": `import { BASE } from "./e2";\nexport enum E { A = BASE }`, "e2.ts": `export const BASE = 5;` }],
    "a name that stands for another one": ["m", `import { m } from "./r1";`, { "r1.ts": `export { m5 as m } from "./s1";`, "s1.ts": `export const m5 = 1, m6 = 2;` }],
    "export *": ["m", `import { m } from "./r2";`, { "r2.ts": `export * from "./s2";`, "s2.ts": `export * from "./t2";`, "t2.ts": `export const m = 5;` }],
    "a module by name": ["n.m", `import * as n from "./r3";`, { "r3.ts": `export * from "./s3";`, "s3.ts": `export const m = 5;` }],
    "a module that is handed on": ["Object.values(n)[0]", `import * as n from "./r4";`, { "r4.ts": `export * from "./s4";`, "s4.ts": `export { m } from "./t4";`, "t4.ts": `export const m = 5;` }],
    "a namespace": ["N.In.m", `import { N } from "./n1";`, { "n1.ts": `export namespace N { export namespace In { const k = 5; export const m = k; } }` }],
    "a default export": ["d.max", `import d from "./d1";`, { "d1.ts": `export default { max: 5 };` }],
    "JavaScript": ["j", `import { j } from "./j1.js";`, { "j1.js": `export let j = 1;\nj = 5;` }],
    "JavaScript with types beside it": ["j", `import { j } from "./j2.js";`, { "j2.js": `export const j = 5;`, "j2.d.ts": `export declare const j: number;` }],
    "module.exports": ["c.max", `import c from "./c1.cjs";`, { "c1.cjs": `const { max } = require("./c2.cjs");\nmodule.exports = { max };`, "c2.cjs": `module.exports = { max: 5 };` }],
    "require of JSON": ["c.max", `import c from "./c3.cjs";`, { "c3.cjs": `module.exports = require("./c4.json");`, ...json("c4") }],
    "a package": ["z", `import { z } from "./z1";`, { "z1.ts": `export { z } from "ext5";` }],
    "a file that is loaded": ["m", `import { m } from "./l1";`, { "l1.ts": `import "./l2";\nexport const m: number = (globalThis as any).five;`, "l2.ts": `(globalThis as any).five = 5;` }],
  };
  const same = {
    "other code around a constant": ["K", `import { K } from "./k1";`, { "k1.ts": `// 5\nexport const K = 1;\nexport const other = 5;` }],
    "a package that is newer": ["z", `import { z } from "ext7";`, { "node_modules/ext7/index.js": `export const z = 5;` }],
  };
  const sources = (n) => {
    const put = (f, text) => (mkdirSync(dirname(join(dir, f)), { recursive: true }), writeFileSync(join(dir, f), text.replace(/(?<![\w./-])5(?!\w)|(?<=\b(m|ext))5(?!\w)(?!\b = )/g, n)));
    put("package.json", "{}");
    put("tsconfig.json", `{ "compilerOptions": { "resolveJsonModule": true, "allowJs": true, "module": "esnext", "moduleResolution": "bundler", "target": "es2022" } }`);
    for (const e of ["ext5", "ext6", "ext7"]) for (const [f, text] of [["package.json", `{"name":"${e}","types":"./index.d.ts"}`], ["index.d.ts", `export declare const z: number;`]]) mkdirSync(join(dir, "node_modules", e), { recursive: true }), writeFileSync(join(dir, "node_modules", e, f), text);
    const all = Object.entries({ ...ways, ...same });
    all.forEach(([, [value, imports, files]], i) => {
      for (const [f, text] of Object.entries(files)) put(f, text);
      writeFileSync(join(dir, `w${i}.proof.ts`), `import { contract, int } from "holdsup";\nimport { f } from "./f";\n${imports}\ncontract(f, { inputs: { x: int(0, 9) }, ensures: { rule: (r) => new Set<unknown>([r]).has(${value}) } });\n`);
    });
    put("f.ts", `export function f(x: number): number { return x; }`);
    if (!existsSync(join(dir, "node_modules/@w"))) mkdirSync(join(dir, "node_modules/@w")), symlinkSync(join(dir, "packages/lib"), join(dir, "node_modules/@w/lib"), "junction");
    const { module, errors } = JSON.parse(execFileSync(process.execPath, [fileURLToPath(new URL("../../frontends/typescript/src/frontend.js", import.meta.url)), dir], { encoding: "utf8", maxBuffer: 1 << 28 }));
    return all.map((_, i) => module.contracts.find((c) => c.id.startsWith(`w${i}.`))?.ensures[0].source ?? JSON.stringify(errors));
  };
  try {
    const [before, after] = [sources("5"), sources("6")];
    Object.keys({ ...ways, ...same }).forEach((n, i) => {
      const good = before[i].startsWith("(r) =>") && (before[i] === after[i]) === n in same && !before[i].includes(dir);
      if (!good) bad++;
      console.log(`${good ? "ok  " : "FAIL"}  what a rule that can't be read reaches: ${n}${good ? "" : ` ${JSON.stringify(before[i])}`}`);
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
// The way to a project makes no difference. On a Mac, the folder for temporary files is always behind a link.
{
  const dir = mkdtempSync(join(tmpdir(), "holdsup-project-"));
  try {
    const [real, via] = [join(dir, "real"), join(dir, "via")];
    const files = {
      "package.json": "{}", "a.ts": `export function f(x: number): number { return x; }`, "packages/lib/package.json": `{"name":"@w/lib"}`, "packages/lib/top.ts": `export const top = 5;`,
      "a.proof.ts": `import { top } from "@w/lib/top";\n${proof("new Set([r]).has(top) || r >= 0")}`,
    };
    for (const [f, text] of Object.entries(files)) mkdirSync(dirname(join(real, f)), { recursive: true }), writeFileSync(join(real, f), text);
    mkdirSync(join(real, "node_modules/@w"), { recursive: true });
    symlinkSync(join(real, "packages/lib"), join(real, "node_modules/@w/lib"), "junction");
    symlinkSync(real, via, "junction");
    const frontend = fileURLToPath(new URL("../../frontends/typescript/src/frontend.js", import.meta.url));
    const read = (root) => execFileSync(process.execPath, [frontend, root], { encoding: "utf8" });
    const ids = (cwd, ...args) => JSON.parse(spawnSync(holdsup, ["check", "--json", ...args], { cwd, encoding: "utf8" }).stdout).results.map((r) => `${r.id} ${r.location?.file}`).join();
    const [text, names] = [read(real), ids(real)];
    const same = [read(via) === text, ...[ids(via), ids(via, via), ids(real, join(via, "a.proof.ts")), ids(real, "../via/a.proof.ts")].map((t) => t === names)];
    const good = text.includes("\\npackages/lib/top.ts top: ") && names.startsWith("a.proof.ts#f/") && !same.includes(false);
    if (!good) bad++;
    console.log(`${good ? "ok  " : "FAIL"}  a project behind a link${good ? "" : ` ${JSON.stringify([same, names, text])}`}`);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
// An error in holdsup itself, which is made here by breaking a part of it, only stops the contract that needs that part.
for (const [part, breaks, how = 'throw new TypeError("broken for this test")', words = "broken for this test"] of [["constant", "true"], ["rule", 'a[0].includes("bad")'], ...["constant", "rule"].map((p) => [p, p === "rule" ? 'a[0].includes("bad")' : "true", "(function f() { f(); })()", "Maximum call stack size exceeded"])]) {
  const dir = mkdtempSync(join(tmpdir(), "holdsup-project-"));
  try {
    writeFileSync(join(dir, "package.json"), "{}");
    writeFileSync(join(dir, "a.ts"), "const FIVE = 5;\nexport const bad = (x: number): number => x + FIVE;\nexport const good = (x: number): number => x;\n");
    writeFileSync(join(dir, "a.proof.ts"), `import { contract, int } from "holdsup";\nimport { bad, good } from "./a";\n${["bad", "good"].map((f) => `contract(${f}, { inputs: { x: int(0, 9) }, ensures: { rule: (r) => r >= 0 } });\n`).join("")}`);
    const src = new URL("../../frontends/typescript/src/", import.meta.url).href;
    const text = `import { Lowerer } from "${src}lower.js"; import { translate } from "${src}contracts.js"; const old = Lowerer.prototype.${part}; Lowerer.prototype.${part} = function (...a) { if (${breaks}) ${how}; return old.apply(this, a); }; process.stdout.write(JSON.stringify(translate(${JSON.stringify(dir)}, [${JSON.stringify(join(dir, "a.proof.ts"))}])));`;
    const { status, stdout, stderr } = spawnSync(process.execPath, ["--input-type=module", "-e", text], { encoding: "utf8" });
    const { module, errors } = status === 0 ? JSON.parse(stdout) : {};
    const said = [...(errors ?? []), ...(module?.refusals ?? [])];
    const ok = said.length === 1 && new RegExp(`which is a bug in holdsup: ${words}$`).test(said[0].message ?? said[0].reason) && module.contracts.some((c) => c.id === "a.proof.ts#good" && module.functions.some((f) => f.name === c.function));
    if (!ok) bad++;
    console.log(`${ok ? "ok  " : "FAIL"}  an error in holdsup's \`${part}\` only stops one contract${how.startsWith("throw") ? "" : ", also if the stack runs out"}${ok ? "" : ` ${stderr} ${JSON.stringify(said)}`}`);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
// What is nested deeper than holdsup can go only stops its own contract, even where Node.js itself would run out of stack.
for (const [what, body] of Object.entries({
  "a switch": `{ switch (x) { ${Array.from({ length: 5000 }, (_, i) => `case ${i}: return ${i};`).join("\n")} default: return 0; } }`,
  "a sum in brackets": `{ return ${"(".repeat(3000)}x${" + 1)".repeat(3000)}; }`,
})) {
  const dir = mkdtempSync(join(tmpdir(), "holdsup-project-"));
  try {
    writeFileSync(join(dir, "package.json"), `{"type":"module"}`);
    writeFileSync(join(dir, "a.ts"), `export function deep(x: number): number ${body}\nexport const small = (x: number): number => x + 1;`);
    writeFileSync(join(dir, "a.proof.ts"), `import { contract, int } from "holdsup";\nimport { deep, small } from "./a";\ncontract(deep, { inputs: { x: int(0, 5) }, ensures: { rule: (r) => r >= 0 } });\ncontract(small, { inputs: { x: int(0, 5) }, ensures: { rule: (r) => r >= 0 } });`);
    const { stdout, stderr } = spawnSync(holdsup, ["check", "--json"], { cwd: dir, encoding: "utf8" });
    const said = stdout ? JSON.parse(stdout).results.map((r) => `${r.verdict} ${r.reason ?? ""}`) : [];
    const ok = said.length === 4 && said.slice(0, 2).every((r) => /^UNKNOWN this is nested too deeply/.test(r)) && said.slice(2).every((r) => r === "PROVEN ");
    if (!ok) bad++;
    console.log(`${ok ? "ok  " : "FAIL"}  ${what} that is nested too deeply${ok ? "" : ` ${stderr} ${JSON.stringify(said)}`}`);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

// What is said about functions that can't be read, and where.
{
  const dir = mkdtempSync(join(tmpdir(), "holdsup-project-"));
  try {
    writeFileSync(join(dir, "package.json"), "{}");
    const cases = {
      made: [`const by = (g: number) => (x: number): number => x * g;\nexport const made = by(2);`, undefined, "`made` is not a plain function that can be read. It is the value of `by(2)`, which only the running program knows. If a proof file can import the function behind it, write a contract for that one"],
      date: [`export function date(x: number): number { const d = new Date(x); return d.getTime(); }`, 1, "`new Date` is not supported yet"],
      holes: [`export function holes(x: number): number { return new Array(x).length; }`, 1, "`new Array(n)` has holes instead of items, so it is only supported as `new Array(n).fill(x)`"],
      keys: [`export function keys(x: number): number {\n  return Object.keys({ x }).length;\n}`, 2, "going through the fields of an object is not supported, because their order and any field that is there but undefined can make a difference"],
      each: [`export function each(x: number): number {\n  let n = 0;\n  for (const k in { x }) n += k.length;\n  return n;\n}`, 3, "going through the fields of an object is not supported, because their order and any field that is there but undefined can make a difference"],
      parsed: [`export function parsed(x: number): number {\n  let y: any;\n  y = x;\n  return y;\n}`, 2, "`y` has type `any`, so its values are unknown. Give it a type"],
      gaps: [`export function gaps(x: number): number { const xs: (number | null)[] = [x, null]; const y = xs as any as number; return y + 1; }`, 1, "using `(number | null)[]` as a number is not supported"],
      sides: [`export function sides(x: number): number { const xs: ("a" | "b")[] = ["a", "b"]; return (xs as unknown as number) + x; }`, 1, 'using `("a" | "b")[]` as a number is not supported'],
      power: [`export const power = (x: number): number =>\n  [x].map((y) => Math.pow(1.1, y)).length;`, undefined, "JavaScript does not say exactly what `Math.pow(1.1, y)` is, so the result can differ between machines. For a whole power, write it out, as in `x * x`"],
    };
    for (const [n, [text]] of Object.entries(cases)) writeFileSync(join(dir, `${n}.ts`), text);
    writeFileSync(join(dir, "a.proof.ts"), `import { contract, int } from "holdsup";\n${Object.keys(cases).map((n) => `import { ${n} } from "./${n}";\ncontract(${n}, { inputs: { x: int(0, 9) }, ensures: { rule: (r) => r >= 0 } });\n`).join("")}`);
    let out;
    try {
      out = execFileSync(holdsup, ["check", "--json"], { cwd: dir, encoding: "utf8", stdio: "pipe" });
    } catch (e) {
      out = e.stdout;
    }
    for (const [n, [, line, reason]] of Object.entries(cases)) {
      const r = JSON.parse(out).results.find((r) => r.function === n && r.rule === "rule");
      const good = r?.verdict === "UNKNOWN" && r.reason === reason && (line === undefined ? r.location.line > 0 : r.location.line === line);
      if (!good) bad++;
      console.log(`${good ? "ok  " : "FAIL"}  what is said about ${n}${good ? "" : ` ${JSON.stringify(r)}`}`);
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

// What the gate compares: a text and the number or boolean that looks like it have different names, and `null` and `undefined` have theirs.
// `holdsup replay` takes an input as the report prints it.
{
  const dir = mkdtempSync(join(tmpdir(), "holdsup-project-"));
  try {
    const values = [`"5"`, `5`, `"-0"`, `-0`, `0`, `"true"`, `true`, `"the number 5"`, `"\\"the number 5\\""`, `"the boolean true"`, `"NaN"`, `"Infinity"`];
    writeFileSync(join(dir, "package.json"), `{"type":"module"}`);
    writeFileSync(join(dir, "a.ts"), `${values.map((_, i) => `export const f${i} = (x: string | number | boolean): number => 1;\n`).join("")}export const nul = (xs: number[]): number | null => xs[0] ?? null;\nexport const undef = (xs: number[]): number | undefined => xs[0];`);
    const contracts = values.map((v, i) => `contract(f${i}, { inputs: { x: oneOf(${v}) }, ensures: { rule: (r) => r === 0 } });`);
    writeFileSync(join(dir, "a.proof.ts"), `import { array, contract, int, oneOf } from "holdsup";\nimport { nul, undef, ${values.map((_, i) => `f${i}`).join(", ")} } from "./a";\n${contracts.join("\n")}\nconst xs = array(int(0, 9), { max: 1 });\ncontract(nul, { inputs: { xs }, ensures: { rule: (r) => r === null } });\ncontract(undef, { inputs: { xs }, ensures: { rule: (r) => r === undefined } });`);
    const { module, errors } = JSON.parse(execFileSync(process.execPath, [fileURLToPath(new URL("../../frontends/typescript/src/frontend.js", import.meta.url)), dir], { encoding: "utf8" }));
    const ranges = module.contracts.slice(0, values.length).map((c) => JSON.stringify(c.inputs));
    const results = module.contracts.slice(values.length).map((c) => module.functions.find((f) => f.name === c.ensures[0].function)?.params[0][1].absent);
    const { results: found } = JSON.parse(spawnSync(holdsup, ["check", "--json"], { cwd: dir, encoding: "utf8" }).stdout);
    const broken = found.filter((r) => r.rule === "rule" && r.verdict === "BROKEN");
    const again = broken.map((r) => spawnSync(holdsup, ["replay", r.id, JSON.stringify(r.input)], { cwd: dir, encoding: "utf8" }));
    const good = new Set(ranges).size === values.length && results.join() === "null,undefined" && broken.length === values.length + 2 && again.every((r) => r.status === 1);
    if (!good) bad++;
    console.log(`${good ? "ok  " : "FAIL"}  names that the gate can tell apart${good ? "" : ` ${JSON.stringify([errors, ranges, results, found.map((r) => [r.id, r.verdict, r.reason, r.input]), again.map((r) => [r.status, r.stdout, r.stderr])], null, 1)}`}`);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

// How the report shows a text that the code returned: as code would have it, so that `"0"` with quotes in it isn't taken for `0`.
{
  const dir = mkdtempSync(join(tmpdir(), "holdsup-project-"));
  try {
    const shows = [`"abc"`, `"-0"`, `"NaN"`, `"Infinity"`, `"-Infinity"`, `"the number 3"`, `"\\"0\\""`, `""`, `"null"`];
    const all = [...shows.map((v) => [v, "string"]), [`["-0", "the boolean true"]`, "string[]"], [`("\\ud83d\\ude00" + x).slice(0, 1)`, "string", `"\\ud83d"`], [`({ a: "NaN", b: [""] })`, "{ a: string; b: string[] }", `{a: "NaN", b: [""]}`], [`-0`, "number"], [`NaN`, "number"]];
    writeFileSync(join(dir, "package.json"), `{"type":"module"}`);
    writeFileSync(join(dir, "a.ts"), all.map(([v, t], i) => `export const f${i} = (x: number): ${t} => ${v};\n`).join(""));
    writeFileSync(join(dir, "a.proof.ts"), `import { contract, int } from "holdsup";\nimport { ${all.map((_, i) => `f${i}`).join(", ")} } from "./a";\n${all.map((_, i) => `contract(f${i}, { inputs: { x: int(0, 1) }, ensures: { rule: (r, { x }) => x > 5 } });\n`).join("")}`);
    const { stdout } = spawnSync(holdsup, ["check"], { cwd: dir, encoding: "utf8" });
    const plain = stdout.replaceAll(/\x1b\[\d*m/g, "");
    const missing = all.map(([v, , as = v], i) => [`f${i}`, as]).filter(([f, as]) => !plain.split("\n").some((l) => l.includes(f) && l.replaceAll(" ", "").includes(as.replaceAll(" ", ""))));
    if (missing.length) bad++;
    console.log(`${missing.length ? "FAIL" : "ok  "}  texts in the report${missing.length ? ` ${JSON.stringify(missing)}\n${plain}` : ""}`);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

// Of all settings of TypeScript, only `exactOptionalPropertyTypes` changes what a contract says, and then the gate has to see it. The lock has the ranges, the type of the result and what the rules do.
{
  const dir = mkdtempSync(join(tmpdir(), "holdsup-project-"));
  try {
    const files = {
      "package.json": `{ "type": "module" }`,
      "a.ts": `export type O = { days?: number };\nexport function f(o: O): number { return o.days ?? 1; }\nexport function g(xs: number[]): number | undefined { return xs[0]; }\nexport function h(x: number): O { return x > 1 ? {} : { days: x }; }`,
      "a.proof.ts": `import { array, contract, int, object, optional } from "holdsup";\nimport { f, g, h } from "./a";\nconst x = int(0, 9);\ncontract(f, { inputs: { o: object({ days: optional(x) }) }, requires: { few: ({ o }) => (o.days ?? 0) < 5 }, ensures: { rule: (r) => r >= 0 } });\ncontract(g, { inputs: { xs: array(x, { max: 2 }) }, ensures: { rule: (r, { xs }) => r === xs[0] } });\ncontract(h, { inputs: { x }, ensures: { rule: (r) => r.days !== 5 } });`,
    };
    for (const [f, text] of Object.entries(files)) writeFileSync(join(dir, f), text);
    const said = (more) => {
      writeFileSync(join(dir, "tsconfig.json"), config({ target: "es2023", ...more }));
      const { module, errors } = JSON.parse(execFileSync(process.execPath, [fileURLToPath(new URL("../../frontends/typescript/src/frontend.js", import.meta.url)), dir], { encoding: "utf8" }));
      const of = (name) => module.functions.find((f) => f.name === name);
      return JSON.stringify([errors, module.contracts.map((c) => [c.inputs, c.unroll, of(c.function)?.result, [...c.requires, ...c.ensures].map((r) => [r.source, of(r.function)?.params.map((p) => p[1]), of(r.function)?.body])])]).replace(/\$\d+/g, "$");
    };
    const plain = said({});
    const same = { strict: false, strictNullChecks: false, noUncheckedIndexedAccess: true, useDefineForClassFields: false, target: "es2015", lib: ["es2023", "dom"], allowJs: false, checkJs: false, jsx: "react", isolatedModules: true, verbatimModuleSyntax: true, noImplicitAny: false, strictFunctionTypes: false, module: "nodenext", moduleResolution: "nodenext", esModuleInterop: false, removeComments: true, types: [], noEmit: false, declaration: true, experimentalDecorators: true, noImplicitReturns: true };
    const wrong = Object.entries(same).filter(([k, v]) => said(k.startsWith("module") ? { module: "nodenext", moduleResolution: "nodenext" } : { [k]: v }) !== plain).map(([k]) => k);
    const exact = said({ exactOptionalPropertyTypes: true });
    // All that `f` and `h` say about the field, and nothing of what `g` says about its result.
    const good = !wrong.length && exact !== plain && exact.replaceAll(`"missing"`, `"undefined"`) === plain && exact.split(`"undefined"`).length === 4;
    if (!good) bad++;
    console.log(`${good ? "ok  " : "FAIL"}  settings that change what a contract says${good ? "" : ` ${JSON.stringify([wrong, plain, exact])}`}`);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

// On Windows, cmd.exe would run a script, and a part of its path as a command.
{
  const command = fileURLToPath(new URL("../../frontends/typescript/src/command.cjs", import.meta.url));
  const said = (bin) => spawnSync(process.execPath, [command, "--version"], { encoding: "utf8", env: { ...process.env, HOLDSUP_BIN: bin } });
  const scripts = ["holdsup.cmd", "x&calc&y/holdsup.CMD", "C:\\x\\holdsup.bat", "./holdsup.Bat. .", "holdsup.cmd "].filter((bin) => said(bin).stderr !== "holdsup: HOLDSUP_BIN has to be holdsup.exe itself, not a script\n" || said(bin).status !== 3);
  const others = ["./holdsup.cmd/engine", "./cmd", "./holdsup.exe"].filter((bin) => !said(bin).stderr.startsWith("holdsup's engine was not found"));
  const good = !scripts.length && !others.length && said(holdsup).status === 0;
  if (!good) bad++;
  console.log(`${good ? "ok  " : "FAIL"}  the engine is never a script${good ? "" : ` ${JSON.stringify([scripts, others, said(holdsup)])}`}`);
}

// A text is shown as one, and what nobody can see in it as a number. The JSON has its UTF-16 units.
{
  const dir = mkdtempSync(join(tmpdir(), "holdsup-project-"));
  try {
    writeFileSync(join(dir, "package.json"), "{}");
    writeFileSync(join(dir, "a.ts"), `export function f(s: string): string { return s + "!"; }`);
    writeFileSync(join(dir, "a.proof.ts"), `import { contract, texts } from "holdsup";\nimport { f } from "./a";\ncontract(f, { inputs: { s: texts({ max: 4, min: 4 }) }, ensures: { rule: (_, { s }) => !(s.startsWith("\\u200b😀") && s.charCodeAt(3) === 0xd83d) } });\n`);
    const run = (...more) => spawnSync(holdsup, ["check", ...more], { cwd: dir, encoding: "utf8" }).stdout;
    const [text, json] = [run(), JSON.parse(run("--json"))];
    const wanted = [`f(s: "\\u200b😀\\ud83d") returned "\\u200b😀\\ud83d!"`, "s is a text of 4 UTF-16 units of any kind, also halves of characters (one above U+FFFF counts as 2)"];
    const good = text.includes(wanted[0]) && JSON.stringify(json).includes(wanted[1]) && JSON.stringify(json.results.find((r) => r.rule === "rule").input) === `{"s":[8203,55357,56832,55357]}`;
    if (!good) bad++;
    console.log(`${good ? "ok  " : "FAIL"}  texts are shown as texts${good ? "" : ` ${text} ${JSON.stringify(json)}`}`);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

// An input of several kinds is shown as the object that the function gets, and a limit with its number.
{
  const dir = mkdtempSync(join(tmpdir(), "holdsup-project-"));
  try {
    writeFileSync(join(dir, "package.json"), "{}");
    writeFileSync(join(dir, "a.ts"), `type P = { k: "a"; s: string } | { k: "b"; n: number };\nexport function f(p: P): P { return p.k === "a" && p.s === "xy" ? { k: "b", n: 1 } : p; }\nexport function g(s: string): number { return [...s].length; }`);
    writeFileSync(join(dir, "a.proof.ts"), `import { contract, int, object, oneOf, texts, union } from "holdsup";\nimport { f, g } from "./a";\ncontract(f, { inputs: { p: union(object({ k: oneOf("a"), s: texts({ max: 2 }) }), object({ k: oneOf("b"), n: int(0, 9) })) }, ensures: { rule: (r, { p }) => r.k === p.k } });\ncontract(g, { inputs: { s: texts({ max: 33 }) }, ensures: { rule: (r) => r <= 33 } });\n`);
    const text = spawnSync(holdsup, ["check"], { cwd: dir, encoding: "utf8" }).stdout;
    const wanted = [`f(p: {k: "a", s: "xy"}) returned {k: "b", n: 1}`, "no loop runs more than 33 times and no list that the code builds gets longer than 32. Anything"];
    const good = wanted.every((w) => text.includes(w));
    if (!good) bad++;
    console.log(`${good ? "ok  " : "FAIL"}  inputs of several kinds, and limits${good ? "" : ` ${text}`}`);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

// An old Node.js can't run the code. It is said once, and not for every rule.
{
  const dir = mkdtempSync(join(tmpdir(), "holdsup-project-"));
  try {
    writeFileSync(join(dir, "package.json"), "{}");
    writeFileSync(join(dir, "old.cjs"), `delete require("node:module").registerHooks;`);
    writeFileSync(join(dir, "a.ts"), `export function f(x: number): number { return x; }`);
    writeFileSync(join(dir, "a.proof.ts"), proof("r >= 0"));
    writeFileSync(join(dir, "b.proof.ts"), proof("r >= 0"));
    const r = spawnSync(holdsup, ["check", "--json"], { cwd: dir, encoding: "utf8", env: { ...process.env, NODE_OPTIONS: `--require ${JSON.stringify(join(dir, "old.cjs"))}` } });
    const { errors, results } = JSON.parse(r.stdout);
    const good = r.status === 3 && results.length === 0 && errors.length === 1 && errors[0].message === `holdsup needs Node.js 22.15 or newer, but this is ${process.versions.node}`;
    if (!good) bad++;
    console.log(`${good ? "ok  " : "FAIL"}  a Node.js that is too old${good ? "" : ` ${r.status} ${r.stdout}`}`);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
console.log(bad ? `${bad} wrong` : "all as expected");
process.exit(bad ? 1 : 0);
