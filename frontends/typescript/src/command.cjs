#!/usr/bin/env node
// The `holdsup` command: the engine, set up for this Node and this package.
"use strict";
const { spawnSync } = require("node:child_process");
const { engine } = require("./testing.cjs");

try {
  const [bin, env] = engine();
  const run = spawnSync(bin, process.argv.slice(2), { stdio: "inherit", env: { ...process.env, HOLDSUP_NODE: process.execPath, ...env } });
  if (run.error) console.error(`holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n${run.error.message}`);
  process.exitCode = run.status ?? 3;
} catch (e) {
  console.error(`holdsup: ${e.message}`);
  process.exitCode = 3;
}
