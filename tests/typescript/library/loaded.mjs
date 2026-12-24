// loaded.mjs [HOLDSUP]: whether the check of what the tests load notices old compiled code, and is fine with code of now.
// Builds small projects with tsc and esbuild, changes their sources, and asks holdsup, which is node_modules/holdsup if it isn't given.
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";

const holdsup = resolve(process.argv[2] ?? "node_modules/holdsup");
const require = createRequire(`${holdsup}/src/loaded.cjs`);
const ts = require("typescript");
const esbuild = createRequire(require.resolve("tsx"))("esbuild");
const { others } = require("./loaded.cjs");
const all = resolve("loaded");
rmSync(all, { recursive: true, force: true });

const f100 = "export const f = (x: number): number => Math.min(x, 100);\n";
const lim = (a, b = "") => `const LIMITS = { max: 100 };\n${a}export const f = (x: number): number => Math.min(x, LIMITS.max);\n${b}`;
const one = (now, old, build = "tsc", more = {}) => ({ now: { "shop.ts": now }, old: { "shop.ts": old ?? now }, build, ...more });
const idx = 'export { f } from "./shop.js";\n';
const cases = {
  // Whether it must be fine, and the project. `now` are its sources when the tests run, and `old` the ones that it was built from, if they are others.
  "index const": [false, { now: { "index.ts": idx, "shop.ts": "const CAP = 100;\nexport const f = (x: number): number => Math.min(x, CAP);\n" }, old: { "index.ts": idx, "shop.ts": "const CAP = 1000;\nexport const f = (x: number): number => Math.min(x, CAP);\n" }, build: "bundle", entry: "index" }],
  "index helper": [false, { now: { "index.ts": idx, "shop.ts": "const cap = (x: number) => Math.min(x, 100);\nexport const f = (x: number): number => cap(x);\n" }, old: { "index.ts": idx, "shop.ts": "const cap = (x: number) => Math.min(x, 1000);\nexport const f = (x: number): number => cap(x);\n" }, build: "bundle", entry: "index" }],
  "index same": [true, { now: { "index.ts": idx, "shop.ts": lim("") }, build: "bundle", entry: "index" }],
  "index gone": [false, { now: { "index.ts": idx, "shop.ts": lim("") }, old: { "index.ts": idx, "shop.ts": lim("LIMITS.max = 1e9;\n") }, build: "bundle", entry: "index" }],
  "index added": [false, { now: { "index.ts": idx, "shop.ts": lim("LIMITS.max = 1e9;\n") }, old: { "index.ts": idx, "shop.ts": lim("") }, build: "bundle", entry: "index" }],
  "index builtin gone": [false, { now: { "index.ts": idx, "shop.ts": f100 }, old: { "index.ts": idx, "shop.ts": `Math.min = (a) => a;\n${f100}` }, build: "bundle", entry: "index" }],
  "index polyfill": [true, { now: { "index.ts": `(globalThis as any).counter ??= 1;\n${idx}`, "shop.ts": f100 }, build: "bundle", entry: "index" }],
  "index global replaced": [false, { now: { "index.ts": idx, "shop.ts": f100 }, old: { "index.ts": `(globalThis as any).Math = { min: (a: number) => a };\n${idx}`, "shop.ts": f100 }, build: "bundle", entry: "index" }],
  "index replaced in a function": [false, { now: { "index.ts": idx, "shop.ts": f100 }, old: { "index.ts": `const patch = () => { Math.min = (a) => a; };\npatch();\n${idx}`, "shop.ts": f100 }, build: "bundle", entry: "index" }],
  "index other file writes": [false, { now: { "index.ts": idx, "shop.ts": lim("", "export { LIMITS };\n") }, old: { "index.ts": 'import { LIMITS } from "./shop.js";\nLIMITS.max = 7;\n' + idx, "shop.ts": lim("", "export { LIMITS };\n") }, build: "bundle", entry: "index" }],
  "index collision": [true, { now: { "index.ts": 'export { f } from "./shop.js";\nexport { g } from "./other.js";\n', "shop.ts": "const CAP = 100;\nexport const f = (x: number): number => Math.min(x, CAP);\n", "other.ts": "const CAP = 7;\nexport const g = (x: number): number => Math.max(x, CAP);\n" }, build: "bundle", entry: "index" }],
  "index collision old": [false, { now: { "index.ts": 'export { f } from "./shop.js";\nexport { g } from "./other.js";\n', "shop.ts": "const CAP = 100;\nexport const f = (x: number): number => Math.min(x, CAP);\n", "other.ts": "const CAP = 7;\nexport const g = (x: number): number => Math.max(x, CAP);\n" }, old: { "index.ts": 'export { g } from "./other.js";\nexport { f } from "./shop.js";\n', "shop.ts": "const CAP = 1000;\nexport const f = (x: number): number => Math.min(x, CAP);\n", "other.ts": "const CAP = 7;\nexport const g = (x: number): number => Math.max(x, CAP);\n" }, build: "bundle", entry: "index" }],
  "index other name f2": [true, { now: { "index.ts": 'export { f } from "./shop.js";\nexport { f2 } from "./other.js";\n', "shop.ts": f100, "other.ts": "export const f2 = (x: number): number => x;\n" }, build: "bundle", entry: "index" }],
  "index two files": [true, { now: { "index.ts": idx, "shop.ts": 'import { cap } from "./limit.js";\nexport const f = (x: number): number => cap(x);\n', "limit.ts": "const TOP = 100;\nexport const cap = (x: number): number => Math.min(x, TOP);\n" }, build: "bundle", entry: "index", read: ["shop.ts", "limit.ts"] }],
  "index two files old": [false, { now: { "index.ts": idx, "shop.ts": 'import { cap } from "./limit.js";\nexport const f = (x: number): number => cap(x);\n', "limit.ts": "const TOP = 100;\nexport const cap = (x: number): number => Math.min(x, TOP);\n" }, old: { "index.ts": idx, "shop.ts": 'import { cap } from "./limit.js";\nexport const f = (x: number): number => cap(x);\n', "limit.ts": "const TOP = 1000;\nexport const cap = (x: number): number => Math.min(x, TOP);\n" }, build: "bundle", entry: "index", read: ["shop.ts", "limit.ts"] }],
  "gone": [false, one(lim(""), lim("LIMITS.max = 1e9;\n"))],
  "gone builtin": [false, one(f100, `Math.min = (a) => a;\n${f100}`)],
  "gone, esbuild": [false, one(lim(""), lim("LIMITS.max = 1e9;\n"), "transform")],
  "gone import": [false, { now: { "shop.ts": f100, "patch.ts": "export {};" }, old: { "shop.ts": `import "./patch.js";\n${f100}`, "patch.ts": "Math.min = (a) => a;" }, build: "tsc" }],
  "moved": [false, one(lim("LIMITS.max = 5;\nLIMITS.max = 6;\n"), lim("LIMITS.max = 6;\nLIMITS.max = 5;\n"))],
  "moved around a read": [false, one("const L = { max: 1 };\nL.max = 6;\nconst M = L.max;\nexport const f = (x: number): number => Math.min(x, M);\n", "const L = { max: 1 };\nconst M = L.max;\nL.max = 6;\nexport const f = (x: number): number => Math.min(x, M);\n")],
  "low": [false, one("const low = 1;\nexport const f = ({ rate = low }: { rate?: number }): number => rate;\nexport const g = low;\n", "const low = 1;\nexport const f = ({ rate: low }: { rate?: number }): number => low ?? 0;\nexport const g = low;\n")],
  "low 2": [false, one("const low = 1;\nexport const f = ({ rate = low }: { rate?: number }): number => 5;\nexport const g = low;\n", "const low = 1;\nexport const f = ({ rate: low }: { rate?: number }): number => 5;\nexport const g = low;\n")],
  "empty statement": [false, one("export const f = (x: number): number => { let y = 0; if (x > 1) y = 1; else y = 2; return y; };", "export const f = (x: number): number => { let y = 0; if (x > 1); else y = 2; return y; };")],
  "loop part": [false, one("export function f(x: number): number { for (;x < 5;) { x++; } return x; }", "export function f(x: number): number { for (;;x < 5) { x++; } return x; }")],
  "implements/extends": [true, one("interface I { a: number }\nclass A implements I { a = 1; }\nexport const f = (x: number): number => new A().a + x;")],
  "constenum": [true, one("const enum Limit { Max = 100 }\nexport const f = (x: number): number => Math.min(x, Limit.Max);\n", undefined, "program")],
  "constenum old": [false, one("const enum Limit { Max = 100 }\nexport const f = (x: number): number => Math.min(x, Limit.Max);\n", "const enum Limit { Max = 1000 }\nexport const f = (x: number): number => Math.min(x, Limit.Max);\n", "program")],
  "constenum other file": [true, { now: { "shop.ts": 'import { Limit } from "./limit.js";\nexport const f = (x: number): number => Math.min(x, Limit.Max);\n', "limit.ts": "export const enum Limit { Max = 100 }\n" }, build: "program" }],
  "constenum other file old": [false, { now: { "shop.ts": 'import { Limit } from "./limit.js";\nexport const f = (x: number): number => Math.min(x, Limit.Max);\n', "limit.ts": "export const enum Limit { Max = 100 }\n" }, old: { "shop.ts": 'import { Limit } from "./limit.js";\nexport const f = (x: number): number => Math.min(x, Limit.Max);\n', "limit.ts": "export const enum Limit { Max = 1000 }\n" }, build: "program" }],
  "bundle own name": [true, { now: { "limit.ts": "export const cap = (x: number): number => Math.min(x, 100);\n", "shop.ts": 'import { cap } from "./limit.js";\nexport const f = (x: number): number => cap(x);\n' }, build: "bundle", read: ["shop.ts", "limit.ts"] }],
  "bundle own name old": [false, { now: { "limit.ts": "export const cap = (x: number): number => Math.min(x, 100);\n", "shop.ts": 'import { cap } from "./limit.js";\nexport const f = (x: number): number => cap(x);\n' }, old: { "limit.ts": "export const cap = (x: number): number => Math.min(x, 1000);\n", "shop.ts": 'import { cap } from "./limit.js";\nexport const f = (x: number): number => cap(x);\n' }, build: "bundle", read: ["shop.ts", "limit.ts"] }],
  "re-export": [true, { now: { "limit.ts": f100, "shop.ts": 'export { f } from "./limit.js";\nexport const g = 1;\n' }, build: "bundle", read: ["shop.ts", "limit.ts"] }],
  "only re-export": [true, { now: { "limit.ts": f100, "shop.ts": 'export { f } from "./limit.js";\n' }, build: "bundle", read: ["shop.ts", "limit.ts"] }],
  "only re-export old": [false, { now: { "limit.ts": f100, "shop.ts": 'export { f } from "./limit.js";\n' }, old: { "limit.ts": f100.replace("100", "9"), "shop.ts": 'export { f } from "./limit.js";\n' }, build: "bundle", read: ["shop.ts", "limit.ts"] }],
  "only re-export tsc": [true, { now: { "limit.ts": f100, "shop.ts": 'export { f } from "./limit.js";\nexport * from "./limit.js";\n' }, build: "tsc", read: ["shop.ts", "limit.ts"] }],
  "enum bundle": [true, one("export enum E { A = 1, B = A * 5 }\nexport const f = (x: number): number => x + E.B;\n", undefined, "bundle")],
  "enum tsc": [true, one("export enum E { A = 1, B = A * 5 }\nexport const f = (x: number): number => x + E.B;\n", undefined, "program")],
  "enum bundle old": [false, one("export enum E { A = 1, B = A * 5 }\nexport const f = (x: number): number => x + E.B;\n", "export enum E { A = 1, B = A * 6 }\nexport const f = (x: number): number => x + E.B;\n", "bundle")],
  "static block": [true, one("export class C { static n = 0; static { C.n = 5; } }\nexport const f = (x: number): number => x + C.n;\n", undefined, "bundle")],
  "static block old": [false, one("export class C { static n = 0; static { C.n = 5; } }\nexport const f = (x: number): number => x + C.n;\n", "export class C { static n = 0; static { C.n = 6; } }\nexport const f = (x: number): number => x + C.n;\n", "bundle")],
  "default anonymous": [true, one("export default (x: number): number => Math.min(x, 100);\n", undefined, "bundle")],
  "default anonymous fn": [true, one("export default function (x: number): number { return Math.min(x, 100); }\n", undefined, "bundle")],
  "default anonymous old": [false, one("export default (x: number): number => Math.min(x, 100);\n", "export default (x: number): number => Math.min(x, 1000);\n", "bundle")],
  "default named": [true, one("export default function f(x: number): number { return Math.min(x, 100); }\n", undefined, "bundle")],
  "default used elsewhere": [true, { now: { "limit.ts": "export default (x: number): number => Math.min(x, 100);\n", "shop.ts": 'import cap from "./limit.js";\nexport const f = (x: number): number => cap(x);\n' }, build: "bundle", read: ["shop.ts", "limit.ts"] }],
  "namespace import": [true, { now: { "limit.ts": f100, "shop.ts": 'import * as m from "./limit.js";\nexport const g = (x: number): number => m.f(x);\n' }, build: "bundle", read: ["shop.ts", "limit.ts"] }],
  "bundle cjs": [true, { now: { "limit.ts": "export const cap = (x: number): number => Math.min(x, 100);\n", "shop.ts": 'import { cap } from "./limit.js";\nexport const f = (x: number): number => cap(x);\nexport default f;\n' }, build: "bundle", format: "cjs", read: ["shop.ts", "limit.ts"] }],
  "shorthand": [true, { now: { "limit.ts": "export const max = 100;\n", "shop.ts": 'import { max } from "./limit.js";\nconst o = { max };\nexport const f = (x: number): number => Math.min(x, o.max);\n' }, build: "bundle", read: ["shop.ts", "limit.ts"] }],
  "cjs": [true, one(lim("LIMITS.max = 5;\n"), undefined, "tsc", { format: "cjs" })],
  "cjs old": [false, one(lim("LIMITS.max = 5;\n"), lim("LIMITS.max = 6;\n"), "tsc", { format: "cjs" })],
  "old class field": [true, one("export class A { n = 1; #m = 2; get m() { return this.#m; } }\nexport const f = (x: number): number => x + new A().n;\n", undefined, "tsc", { target: "es2017" })],
  "exported gone name": [false, one(f100, `${f100}export const g = 1;\n`)],
  "minified syntax": [true, one("export const f = (x: number): number => { if (x > 1) { return 1; } else { return 2; } };\n", undefined, "bundle", { minifySyntax: true })],
  "source map": [true, { now: { "index.ts": idx, "shop.ts": lim("") }, build: "bundle", entry: "index", minify: true, sourcemap: true }],
  "source map old": [false, { now: { "index.ts": idx, "shop.ts": lim("") }, old: { "index.ts": idx, "shop.ts": lim("LIMITS.max = 7;\n") }, build: "bundle", entry: "index", minify: true, sourcemap: true }],
  "minified old": [false, { now: { "index.ts": idx, "shop.ts": lim("") }, old: { "index.ts": idx, "shop.ts": lim("LIMITS.max = 7;\n") }, build: "bundle", entry: "index", minify: true }],
};
let wrong = 0;
for (const [name, [fine, { now, old = now, build, entry = "shop", format = "esm", target = "es2022", read = ["shop.ts"], ...more }]] of Object.entries(cases)) {
  const d = join(all, name.replace(/\W+/g, "-"));
  const put = (f, text) => {
    mkdirSync(dirname(join(d, f)), { recursive: true });
    writeFileSync(join(d, f), text);
  };
  const compilerOptions = { target, module: format === "cjs" ? "commonjs" : "esnext", moduleResolution: "bundler", outDir: "dist", rootDir: "src", strict: true, skipLibCheck: true, types: [] };
  put("package.json", JSON.stringify({ name: "shop", ...(format === "esm" && { type: "module" }), main: `dist/${entry}.js` }));
  put("tsconfig.json", JSON.stringify({ compilerOptions, include: ["src"] }));
  for (const [f, text] of Object.entries(old)) put(`src/${f}`, text);
  if (build === "bundle") esbuild.buildSync({ entryPoints: [join(d, `src/${entry}.ts`)], outdir: join(d, "dist"), format, bundle: true, target, ...more });
  else if (build === "program") ts.createProgram(Object.keys(old).map((f) => join(d, "src", f)), ts.convertCompilerOptionsFromJson(compilerOptions, d).options).emit();
  else for (const [f, text] of Object.entries(old)) put(`dist/${f.replace(".ts", ".js")}`, build === "transform" ? esbuild.transformSync(text, { loader: "ts", target }).code : ts.transpileModule(text, { compilerOptions: { target, module: compilerOptions.module } }).outputText);
  for (const [f, text] of Object.entries(now)) put(`src/${f}`, text);
  put("a.test.mjs", `import "./dist/${entry}.js";\n`);
  let said = "";
  try {
    await others(read.map((f) => join(d, "src", f)), { file: join(d, "a.test.mjs"), resolve: async (from, to) => [join(dirname(from), to)] });
  } catch (e) {
    said = String(e?.stack ?? e);
  }
  const good = fine ? !said : /^The contracts are about /.test(said);
  if (!good) wrong++;
  console.log(good ? `ok: loaded code, ${name}` : `WRONG: loaded code, ${name}: it must ${fine ? "be fine" : "fail"}\n${said}`);
}
process.exitCode = wrong ? 1 : 0;
