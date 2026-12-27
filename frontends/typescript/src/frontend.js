#!/usr/bin/env node
// `frontend.js ROOT [PATH...]` prints a VIR module for the proof files it finds.
import module from "node:module";
import { realpathSync, writeFileSync } from "node:fs";
import { relative } from "node:path";
import { getHeapStatistics } from "node:v8";
import { isMainThread, parentPort, Worker } from "node:worker_threads";

// TypeScript and holdsup go down into code as deep as it is nested, and only another thread can have a stack for that.
if (isMainThread) {
  const resourceLimits = { stackSizeMb: 64, maxOldGenerationSizeMb: Math.floor(getHeapStatistics().heap_size_limit / 2 ** 20) };
  new Worker(new URL(import.meta.url), { argv: process.argv.slice(2), resourceLimits }).on("message", (text) => process.stdout.write(text));
} else {
  const { find, translate } = await import("./contracts.js");
  const [at, ...paths] = process.argv.slice(2);
  // Files of other packages have their real paths, and what a report calls a file may not depend on the way to the project.
  const root = realpathSync(at);
  const files = find(root, paths);
  // The runner needs this. Without it, every rule would fail with the same riddle.
  const old = !module.registerHooks && {
    module: { vir: 1, language: "typescript", frontend: "holdsup-typescript", functions: [], contracts: [], refusals: [] },
    errors: files.slice(0, 1).map((f) => ({ file: relative(root, f), line: 1, message: `holdsup needs Node.js 22.15 or newer, but this is ${process.versions.node}` })),
  };
  const read = old || translate(root, files);
  // For the library, which asks the test runner whether it would load the same files.
  if (process.env.HOLDSUP_LOADS) writeFileSync(process.env.HOLDSUP_LOADS, JSON.stringify(read.setup?.manifest ?? {}));
  parentPort.postMessage(JSON.stringify(read));
}
