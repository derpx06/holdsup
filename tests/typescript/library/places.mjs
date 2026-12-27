// places.mjs RUNNER: in a project that has holdsup, every kind of error in every place where a test file can call `checkContracts`. None may be green.
import { spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { basename, resolve } from "node:path";

const runner = process.argv[2];
const dir = resolve("places");
rmSync(dir, { recursive: true, force: true });
mkdirSync(`${dir}/t`, { recursive: true });
writeFileSync(`${dir}/package.json`, '{ "name": "places", "private": true }');

function code(folder, result, input = "cut") {
  mkdirSync(`${dir}/${folder}`);
  writeFileSync(`${dir}/${folder}/shop.ts`, `export function off(price: number, cut: number): number {\n  return ${result};\n}\n`);
  writeFileSync(`${dir}/${folder}/shop.proof.ts`, `import { contract, int } from "holdsup";\nimport { off } from "./shop";\ncontract(off, { inputs: { price: int(0, 9), ${input}: int(0, 9) }, ensures: { "never negative": (r) => r >= 0 } });\n`);
}
code("good", "Math.max(0, price - cut)");
code("bad", "price - cut");
code("wrong", "price", "cat");
function engine(name, text) {
  writeFileSync(`${dir}/${name}`, `#!/bin/sh\n${text}\n`);
  chmodSync(`${dir}/${name}`, 0o755);
  return `process.env.HOLDSUP_BIN = ${JSON.stringify(`${dir}/${name}`)};`;
}
const KINDS = {
  good: ["", '"good"'],
  "a broken rule": ["", '"bad"'],
  "a wrong contract": ["", '"wrong"'],
  "no such folder": ["", '"nowhere"'],
  "a wrong setting": ["", '"good", { accept: ["BROKEN"] }'],
  "a wrong option": ["", '"good", { options: ["--nonsense"] }'],
  "no settings": ["", '"good", null'],
  "no engine": ['process.env.HOLDSUP_BIN = "/nowhere/holdsup";', '"good"'],
  "a crash": [engine("crash", "kill -ABRT $$"), '"good"'],
  "no output": [engine("silent", "exit 0"), '"good"'],
  "half an output": [engine("half", "echo '{'"), '"good"'],
  "another output": [engine("other", `echo '{"schema":1}'`), '"good"'],
};
const PLACES = {
  "at the top": (call) => call,
  "in describe": (call) => `describe("x", () => { ${call} });`,
  "in describe in describe": (call) => `describe("x", () => { test("in", () => {}); describe("y", () => { ${call} }); });`,
  "in an async describe": (call) => `describe("x", async () => { await null; ${call} });`,
  "where it is caught": (call) => `describe("x", () => { try { ${call} } catch {} });`,
  "after a good one, where it is caught": (call) => `checkContracts("good"); test("t", () => { try { ${call} } catch {} });`,
};
/** What must pass. Jest has no async `describe`. Only Node.js takes tests while others run, and before version 24 it doesn't wait for them, so they fail. */
const waits = runner === "node" && Number.parseInt(process.versions.node) >= 24;
const passes = (place, kind) => kind === "good" && !(runner === "jest" && place === "in an async describe") && (waits || !place.startsWith("after"));
const HEAD = {
  node: 'import { describe, test } from "node:test";\nimport { checkContracts } from "holdsup/node";\n',
  vitest: 'import { describe, test } from "vitest";\nimport { checkContracts } from "holdsup/vitest";\n',
  jest: 'const { checkContracts } = require("holdsup/jest");\n',
}[runner];
const end = runner === "jest" ? ".test.cjs" : ".test.mjs";
const files = new Map();
for (const [place, around] of Object.entries(PLACES)) {
  for (const [kind, [before, args]] of Object.entries(KINDS)) {
    const name = `${kind}, ${place}`;
    files.set(name, passes(place, kind));
    writeFileSync(`${dir}/t/${name}${end}`, `${HEAD}${before}\n${around(`checkContracts(${args});`)}\ntest("another", () => {});\n`);
  }
}

const passed = new Map();
if (runner === "node") {
  for (const name of files.keys()) passed.set(name, spawnSync("node", ["--test", `t/${name}${end}`], { cwd: dir }).status === 0);
} else {
  writeFileSync(`${dir}/vitest.config.mjs`, 'export default { test: { include: ["t/*.test.mjs"], maxWorkers: 2 } };');
  writeFileSync(`${dir}/jest.config.cjs`, 'module.exports = { testMatch: ["**/t/*.test.cjs"], maxWorkers: 2, transform: { "[.]ts$": "<rootDir>/../transform.cjs" } };');
  const start = { vitest: ["../node_modules/vitest/vitest.mjs", "run", "--reporter=json"], jest: ["../node_modules/jest/bin/jest.js", "--json"] }[runner];
  spawnSync("node", [...start, "--outputFile=out.json"], { cwd: dir });
  for (const f of JSON.parse(readFileSync(`${dir}/out.json`, "utf8")).testResults) passed.set(basename(f.name, end), f.status === "passed");
}
const wrong = [...files].filter(([name, must]) => passed.get(name) !== must).map(([name, must]) => `${name}: ${passed.get(name) ? "it passes" : passed.has(name) ? "it fails" : "it did not run"}, but it must ${must ? "pass" : "fail"}`);
console.log(wrong.length ? `WRONG: errors in every place (${runner})\n${wrong.join("\n")}` : `ok: errors in every place (${runner}): ${files.size} files`);
process.exitCode = wrong.length ? 1 : 0;
