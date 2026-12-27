// ways.mjs RUNNER: in a project that has holdsup, small projects of their own in which something is left out, or other code runs than the one that was checked.
import { spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";

const ts = createRequire(resolve("package.json"))("typescript");
// Node.js 22 has another name for it.
const ALONE = ["--test-isolation=none", "--experimental-test-isolation=none"].find((flag) => spawnSync("node", [flag, "-e", "0"]).status === 0);
const runner = process.argv[2];
const dir = resolve("ways");
rmSync(dir, { recursive: true, force: true });
const HEAD = {
  node: 'import { describe, test } from "node:test";\nimport assert from "node:assert";\nimport { checkContracts } from "holdsup/node";\nimport { check, results } from "holdsup/testing";\n',
  vitest: 'import { describe, expect, test } from "vitest";\nimport { checkContracts } from "holdsup/vitest";\nimport { check, results } from "holdsup/testing";\n',
  jest: 'const { checkContracts } = require("holdsup/jest");\nconst { check, results } = require("holdsup/testing");\n',
}[runner];
const ending = runner === "jest" ? "a.test.cjs" : "a.test.mjs";
// `check` counts from where the tests were started, and that is another folder here.
const HERE = runner === "jest" ? "`${__dirname}/src`" : "`${import.meta.dirname}/src`";
const load = (name, from) => (runner === "jest" ? `const { ${name} } = require("${from}");\n` : `import { ${name} } from "${from}";\n`);

const GOOD = "Math.max(0, price - cut)";
const BAD = "price - cut";
const code = (body) => `export function off(price: number, cut: number): number {\n  return ${body};\n}\n`;
const proof = `import { contract, int } from "holdsup";\nimport { off } from "./shop";\ncontract(off, { inputs: { price: int(0, 9), cut: int(0, 9) }, ensures: { "never negative": (r) => r >= 0 } });\n`;
const src = (body, at = "src") => ({ [`${at}/shop.ts`]: code(body), [`${at}/shop.proof.ts`]: proof });
/** What `tsc` makes of a text, as a module or for `require`. */
const built = (text, more = {}) => ts.transpileModule(text, { compilerOptions: { target: ts.ScriptTarget.ES2022, module: runner === "jest" ? ts.ModuleKind.CommonJS : ts.ModuleKind.ESNext, ...more } });
const config = { "tsconfig.json": '{ "compilerOptions": { "target": "es2022", "module": "esnext", "moduleResolution": "bundler", "rootDir": "src", "outDir": "dist" }, "include": ["src"] }' };
const own = (json) => ({ "package.json": JSON.stringify({ name: "own", ...(runner === "jest" ? {} : { type: "module" }), ...json }) });
const uses = 'test("uses it", () => { off(1, 0); });\n';
const map = (text) => {
  const { outputText, sourceMapText } = built(text, { sourceMap: true, inlineSources: true });
  return { "dist/deep/x.js": outputText.replace(/sourceMappingURL=.*/, "sourceMappingURL=x.js.map"), "dist/deep/x.js.map": JSON.stringify({ ...JSON.parse(sourceMapText), sourceRoot: "", sources: ["../../src/shop.ts"] }) };
};
const engine = (text) => ({ engine: `#!/bin/sh\n${text}\n` });
const real = resolve(`node_modules/@holdsup/${process.platform}-${process.arch}/holdsup`);
const option = (list, text) => ({ files: src(GOOD), test: `checkContracts("src", { options: ${JSON.stringify(list)} });`, text });

/** Each has files, the body of a test file, and the text that says what is wrong, if it must fail. */
const ways = {
  "a time limit": option(["--timeout", "30"]),
  "only what changed": option(["--changed"], "`--changed` can leave out contracts"),
  "only what changed since": option(["--timeout", "30", "--base", "HEAD"], "`--base` can leave out contracts"),
  "another language": option(["--language", "python"], "`--language` can leave out contracts"),
  "a verdict that passes, among the options": option(["--accept", "UNKNOWN"], "Use `accept` for that"),
  "a path among the options": { files: { ...src(GOOD), ...src(BAD, "other") }, test: 'checkContracts([], { options: ["src"] });', text: "`src` is not an option for tests" },
  // Windows can't start a script in place of the engine.
  ...(process.platform !== "win32" && { "contracts that the engine left out": {
    files: { ...src(GOOD), ...engine(`HOLDSUP_LIBRARY='typescript=${resolve("node_modules/holdsup")}' '${real}' "$@" | sed 's/"left_out": 0/"left_out": 2/'`) },
    before: `process.env.HOLDSUP_BIN = ${JSON.stringify(`${dir}/contracts-that-the-engine-left-out/engine`)};`,
    test: 'checkContracts("src");',
    text: "left out 2 proof files",
  } }),
  "a link out of the package": { files: src(GOOD), link: ["src/shared", BAD], test: 'checkContracts("src");', text: "`src/shared` is a link out of the project" },
  "a link out of the package, on purpose": { files: src(GOOD), link: ["src/shared", BAD], test: 'checkContracts("src", { skip: ["src/shared"] });' },
  "another link than the one on purpose": { files: src(GOOD), link: ["src/shared", BAD], test: 'checkContracts("src", { skip: "src/share" });', text: "`src/shared` is a link out of the project" },
  "a link out of the package, by a path that is around it": { files: src(GOOD), link: ["src/shared", BAD], test: 'checkContracts("src", { skip: ["src"] });', text: "`src/shared` is a link out of the project" },
  "a link out of the package that is checked too": { files: src(GOOD), link: ["src/shared", BAD], test: 'checkContracts(["src", "src/shared"]);', text: "BROKEN" },
  "a result that is not looked at": { files: src(BAD), test: `test("x", () => { check(${HERE}); });`, text: "BROKEN: off(" },
  "a result that is taken for true": { files: src(BAD), test: `test("x", () => { ${runner === "node" ? `assert.ok(check(${HERE}))` : `expect(check(${HERE})).toBeTruthy()`}; });`, text: "BROKEN: off(" },
  "a check that is fine": { files: src(GOOD), test: `test("x", () => { if (check(${HERE}).map((r) => r.verdict).join() !== "PROVEN,PROVEN") throw new Error("not that"); });` },
  "results to look at": { files: src(BAD), test: `test("x", () => { if (results(${HERE}).map((r) => r.verdict).join() !== "PROVEN,BROKEN") throw new Error("not that"); });` },
  "compiled code of now": { files: { ...src(GOOD), ...config, "dist/shop.js": built(code(GOOD)).outputText }, test: `${load("off", "./dist/shop.js")}checkContracts("src");\n${uses}` },
  "compiled code of before": { files: { ...src(GOOD), ...config, "dist/shop.js": built(code(BAD)).outputText }, test: `${load("off", "./dist/shop.js")}checkContracts("src");\n${uses}`, text: ["`off` isn't the same in", "dist/shop.js"] },
  "compiled code of before, where another file loads it": {
    files: { ...src(GOOD), ...config, "dist/shop.js": built(code(BAD)).outputText, "dist/all.js": built('import { off } from "./shop.js";\nexport const all = () => off(1, 0);\n').outputText },
    test: `${load("all", "./dist/all.js")}checkContracts("src");\ntest("x", () => { all(); });`,
    text: ["`off` isn't the same in", "dist/shop.js"],
  },
  "compiled code of before, which only a test loads": {
    files: { ...src(GOOD), ...config, "dist/shop.js": built(code(BAD)).outputText },
    test: `checkContracts("src");\ntest("x", async () => { ${runner === "jest" ? 'require("./dist/shop.js")' : 'await import(["./dist", "shop.js"].join("/"))'}; });`,
    text: ["`off` isn't the same in", "dist/shop.js"],
  },
  "a number of before in compiled code": {
    files: { ...src("LEAST > price - cut ? LEAST : price - cut"), ...config, "src/shop.ts": `const LEAST = 0;\n${code("LEAST > price - cut ? LEAST : price - cut")}`, "dist/shop.js": built(`const LEAST = -9;\n${code("LEAST > price - cut ? LEAST : price - cut")}`).outputText },
    test: `${load("off", "./dist/shop.js")}checkContracts("src");\n${uses}`,
    text: ["`LEAST` isn't the same in", "dist/shop.js"],
  },
  "a bundle of now": { files: { ...src(GOOD), ...own({ exports: "./dist/index.js" }), "dist/index.js": `var ${"x = 1"};\n${built(code(GOOD)).outputText}` }, test: `${load("off", "own")}checkContracts("src");\n${uses}` },
  "a bundle of before, by the name of the package": { files: { ...src(GOOD), ...own({ exports: "./dist/index.js" }), "dist/index.js": `var ${"x = 1"};\n${built(code(BAD)).outputText}` }, test: `${load("off", "own")}checkContracts("src");\n${uses}`, text: ["`off` isn't the same in", "dist/index.js"] },
  "a source map of now": { files: { ...src(GOOD), ...map(code(GOOD)) }, test: `${load("off", "./dist/deep/x.js")}checkContracts("src");\n${uses}` },
  "a source map of before": { files: { ...src(GOOD), ...map(code(BAD)) }, test: `${load("off", "./dist/deep/x.js")}checkContracts("src");\n${uses}`, text: ["`off` isn't the same in", "dist/deep/x.js"] },
  "code that can't be compared": { files: { ...src(GOOD), ...config, "dist/shop.js": `${runner === "jest" ? "const o = (e, t) => Math.max(0, e - t);\nexports.off = o;" : "const o = (e, t) => Math.max(0, e - t);\nexport { o as off };"}\n` }, test: `${load("off", "./dist/shop.js")}checkContracts("src");\n${uses}`, text: ["holdsup can't tell whether", "as it is now"] },
  "another file with a function of the same name": { files: { ...src(GOOD), "tools/other.js": built(code(BAD)).outputText }, test: `${load("off", "./tools/other.js")}checkContracts("src");\n${uses}` },
  ...(runner !== "node" && {
    "an alias for a name of its own": { files: { ...src(GOOD), "fakes/one.ts": code(BAD) }, alias: ["@/shop", "fakes/one.ts"], test: `${load("off", "@/shop")}checkContracts("src");\n${uses}`, text: ["`off` isn't the same in", "fakes/one.ts"] },
    "an alias for the code itself": { files: src(GOOD), alias: ["@/shop", "src/shop.ts"], test: `${load("off", "@/shop")}checkContracts("src");\n${uses}` },
    "tests that need an assertion": { files: src(GOOD), assertions: true, test: 'checkContracts("src");' },
  }),
};
const made = (name) => `${dir}/${name.replaceAll(/\W+/g, "-")}`;
for (const [name, { files, link, test, before = "", alias, assertions }] of Object.entries(ways)) {
  const at = made(name);
  // Whoever only wants the results doesn't need the rest.
  const head = /checkContracts/.test(test) ? HEAD : HEAD.replace(/.*checkContracts.*\n/, "");
  const all = { ...own({}), ...files, [ending]: `${head}${before}\n${test}\n${/\btest\(/.test(test) ? "" : 'test("another", () => { ASSERT; });\n'.replace("ASSERT", assertions ? "expect(1).toBe(1)" : "")}` };
  if (runner === "vitest") all["vitest.config.mjs"] = `export default { test: { name: ${JSON.stringify(name)}, include: ["*.test.mjs"], expect: { requireAssertions: ${!!assertions} } }, resolve: { alias: ${JSON.stringify(alias ? { [alias[0]]: `${at}/${alias[1]}` } : {})} } };`;
  if (assertions) all["each.cjs"] = "beforeEach(() => expect.hasAssertions());";
  if (link) Object.assign(all, Object.fromEntries(Object.entries(src(link[1], "../shared")).map(([f, t]) => [f, t])));
  for (const [f, text] of Object.entries(all)) {
    mkdirSync(dirname(`${at}/${f}`), { recursive: true });
    writeFileSync(`${at}/${f}`, text);
    if (f === "engine") chmodSync(`${at}/${f}`, 0o755);
  }
  if (link) symlinkSync("../../shared", `${at}/${link[0]}`);
}

// What each run said, and whether it was fine.
const said = new Map();
if (runner === "node") {
  for (const name of Object.keys(ways)) {
    const run = spawnSync("node", ["--test", ending], { cwd: made(name), encoding: "utf8" });
    said.set(name, [run.status === 0, run.stdout + run.stderr]);
  }
} else {
  writeFileSync(`${dir}/vitest.config.mjs`, `export default { test: { projects: ["*/vitest.config.mjs"], maxWorkers: 2 } };`);
  const projects = Object.entries(ways).map(([name, { alias, assertions }]) => ({ rootDir: made(name), displayName: name, testMatch: ["**/*.test.cjs"], transform: { "[.](ts|mjs)$": resolve("transform.cjs") }, moduleNameMapper: alias ? { [`^${alias[0]}$`]: `<rootDir>/${alias[1]}` } : {}, setupFilesAfterEnv: assertions ? ["<rootDir>/each.cjs"] : [] }));
  writeFileSync(`${dir}/jest.config.cjs`, `module.exports = ${JSON.stringify({ projects, maxWorkers: 2 })};`);
  const start = { vitest: ["../node_modules/vitest/vitest.mjs", "run", "--reporter=json"], jest: ["../node_modules/jest/bin/jest.js", "--json"] }[runner];
  const run = spawnSync("node", [...start, "--outputFile=out.json"], { cwd: dir, encoding: "utf8" });
  const tests = JSON.parse(readFileSync(`${dir}/out.json`, "utf8")).testResults;
  for (const name of Object.keys(ways)) {
    const of = tests.find((t) => resolve(t.name).startsWith(join(made(name), "/")));
    said.set(name, [of?.status === "passed", of ? JSON.stringify(of).replaceAll('\\"', '"') : `it did not run: ${run.stdout}${run.stderr}`]);
  }
}
let wrong = 0;
for (const [name, { text }] of Object.entries(ways)) {
  const [fine, output] = said.get(name);
  const good = text ? !fine && [text].flat().every((t) => output.includes(t)) : fine;
  if (!good) wrong++;
  console.log(good ? `ok: ${name} (${runner})` : `WRONG: ${name} (${runner}): it ${fine ? "passes" : "fails"}, but it must ${text ? `fail with '${text}'` : "pass"}\n${output.slice(0, 3000)}`);
}

// What is only told, and doesn't fail. If an AI agent runs Vitest, it leaves out what passing tests print, unless it is told not to.
{
  const at = `${dir}/told`;
  for (const [f, text] of Object.entries({ ...own({}), ...src(GOOD), ...src(BAD, "build"), "vitest.config.mjs": "export default {};", [ending]: `${HEAD}checkContracts();\n` })) {
    mkdirSync(dirname(`${at}/${f}`), { recursive: true });
    writeFileSync(`${at}/${f}`, text);
  }
  const start = { node: ["--test", ending], vitest: ["../../node_modules/vitest/vitest.mjs", "run", "--root", ".", "--reporter=default"], jest: ["../../node_modules/jest/bin/jest.js", "--rootDir", ".", "--testMatch", "**/*.test.cjs"] }[runner];
  const run = spawnSync("node", start, { cwd: at, encoding: "utf8" });
  const good = run.status === 0 && /build\/shop\.proof\.ts` is not checked, because a build tool made that folder/.test(run.stdout + run.stderr);
  if (!good) wrong++;
  console.log(`${good ? "ok" : "WRONG"}: what the engine says about files that it leaves out (${runner})${good ? "" : `\n${run.stdout}${run.stderr}`}`);
}

// One process for all test files. Whoever asks for holdsup first is there before anything can watch it.
if (runner === "node") {
  const at = `${dir}/one`;
  const helper = 'import { checkContracts } from "holdsup/node";\nexport const contracts = (dir) => checkContracts(dir);\n';
  const silent = 'import { test } from "node:test";\nimport { contracts } from "./helper.mjs";\ntest("a", () => {});\n';
  const calls = 'import { contracts } from "./helper.mjs";\ncontracts("src");\n';
  const old = 'const { test } = require("node:test");\nconst { contracts } = require("./helper.cjs");\ntest("a", () => {});\n';
  const olds = 'const { checkContracts } = require("holdsup/node");\nexports.contracts = (dir) => checkContracts(dir);\n';
  const orders = {
    "the first file never calls the helper": [{ "a.test.mjs": silent, "b.test.mjs": calls }, "a.test.mjs"],
    "the last file never calls the helper": [{ "a.test.mjs": calls, "b.test.mjs": silent }, "b.test.mjs"],
    "the first file never calls the helper, which another file hands on": [{ "a.test.mjs": silent.replace("helper", "more"), "b.test.mjs": calls, "more.mjs": 'export * from "./helper.mjs";\n' }, "a.test.mjs"],
    "the first file never calls the helper, with require": [{ "a.test.cjs": old, "b.test.cjs": old.replace('test("a", () => {});', 'contracts("src");') }, "a.test.cjs"],
    "the first file never calls it itself": [{ "a.test.mjs": 'import { test } from "node:test";\nimport { checkContracts } from "holdsup/node";\ntest("a", () => checkContracts.name);\n', "b.test.mjs": calls }, "a.test.mjs"],
    "every file calls the helper": [{ "a.test.mjs": calls, "b.test.mjs": calls }],
    "the first file has nothing to do with it": [{ "a.test.mjs": 'import { test } from "node:test";\ntest("a", () => {});\n', "b.test.mjs": calls }],
  };
  for (const [name, [files, who]] of Object.entries(orders)) {
    rmSync(at, { recursive: true, force: true });
    for (const [f, text] of Object.entries({ ...own({}), ...src(GOOD), "helper.mjs": helper, "helper.cjs": olds, ...files })) {
      mkdirSync(dirname(`${at}/${f}`), { recursive: true });
      writeFileSync(`${at}/${f}`, text);
    }
    const run = spawnSync("node", ["--test", ALONE, ...Object.keys(files).filter((f) => f.includes("test"))], { cwd: at, encoding: "utf8" });
    const good = who ? run.status !== 0 && run.stdout.includes(join(at, who)) && run.stdout.includes("never ran") : run.status === 0;
    if (!good) wrong++;
    console.log(`${good ? "ok" : "WRONG"}: in one process, ${name}${good ? "" : `\n${run.stdout}${run.stderr}`}`);
  }
}
process.exitCode = wrong ? 1 : 0;
