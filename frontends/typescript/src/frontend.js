#!/usr/bin/env node
// `frontend.js ROOT [PATH...]` prints a VIR module for the proof files it finds.
import module from "node:module";
import { writeFileSync } from "node:fs";
import { relative } from "node:path";
import { find, translate } from "./contracts.js";

const [root, ...paths] = process.argv.slice(2);
const files = find(root, paths);
// The runner needs this. Without it, every rule would fail with the same riddle.
const old = !module.registerHooks && {
  module: { vir: 1, language: "typescript", frontend: "holdsup-typescript", functions: [], contracts: [], refusals: [] },
  errors: files.slice(0, 1).map((f) => ({ file: relative(root, f), line: 1, message: `holdsup needs Node.js 22.15 or newer, but this is ${process.versions.node}` })),
};
const read = old || translate(root, files);
// For the library, which asks the test runner whether it would load the same files.
if (process.env.HOLDSUP_LOADS) writeFileSync(process.env.HOLDSUP_LOADS, JSON.stringify(read.setup?.manifest ?? {}));
process.stdout.write(JSON.stringify(read));
