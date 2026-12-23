// Runs the engine and turns its results into tests. CommonJS, because Jest can't load anything else without extra settings.
"use strict";
const { spawnSync } = require("node:child_process");
const { randomUUID } = require("node:crypto");
const { existsSync, readFileSync, realpathSync, rmSync } = require("node:fs");
const { tmpdir } = require("node:os");
const path = require("node:path");

function engine() {
  // A path counts from here, wherever the engine is started.
  if (process.env.HOLDSUP_BIN) return [/[\\/]/.test(process.env.HOLDSUP_BIN) ? path.resolve(process.env.HOLDSUP_BIN) : process.env.HOLDSUP_BIN, {}];
  try {
    const own = path.dirname(require.resolve(`@holdsup/${process.platform}-${process.arch}/package.json`));
    const bin = path.join(own, process.platform === "win32" ? "holdsup.exe" : "holdsup");
    if (existsSync(bin)) return [bin, { HOLDSUP_LIBRARY: `typescript=${path.dirname(__dirname)}` }];
  } catch {}
  // What is on PATH may be this package's own command, which has no engine either.
  if (process.env.HOLDSUP_ON_PATH) return [path.join(__dirname, "no engine"), {}];
  return ["holdsup", { HOLDSUP_ON_PATH: "1" }];
}

/** The results of a check, one for each rule, and which files the code was read from. Paths count from `cwd`. Throws if the check itself could not be done. */
function ask(paths = [], { accept = [], options = [] } = {}, cwd = process.cwd()) {
  const [bin, env] = engine();
  const args = ["check", "--json", "--language", "typescript", ...accept.flatMap((v) => ["--accept", v]), ...options];
  // A path that starts with a dash is still a path.
  args.push(...[paths].flat().map((p) => (path.isAbsolute(p) ? p : `./${p}`)));
  const note = path.join(tmpdir(), `holdsup-${randomUUID()}.json`);
  // The code has to run in the Node that runs the tests.
  const run = spawnSync(bin, args, { cwd, encoding: "utf8", maxBuffer: 2 ** 28, env: { ...process.env, HOLDSUP_NODE: process.execPath, HOLDSUP_LOADS: note, ...env } });
  const loads = existsSync(note) ? JSON.parse(readFileSync(note, "utf8")) : undefined;
  rmSync(note, { force: true });
  if (run.error) throw new Error(`holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n${run.error.message}`);
  let report;
  try {
    report = JSON.parse(run.stdout);
  } catch {
    throw new Error(run.stderr.trim() || "holdsup stopped without a result");
  }
  if (report.schema !== 1) throw new Error("this version of holdsup prints results that this package can't read");
  const problems = report.errors.map((e) => `${e.file}:${e.line}: ${e.message}`);
  if (problems.length || !report.results.length) throw new Error(problems.join("\n") || "holdsup found no contracts");
  if (!loads?.imports) throw new Error("this version of holdsup's engine doesn't say which files it read, which this package needs to know");
  return { loads, results: report.results.map((r) => ({ id: r.id, rule: r.rule, verdict: r.verdict, ok: r.ok === true, message: r.message })) };
}

/** Checks contracts and returns one result for each rule. Throws if the check itself could not be done. */
const check = (paths, settings) => ask(paths, settings).results;

/** Fails if the test runner would load another file than the one that a contract is about, because of an alias or a mock for example. */
async function compare({ read, imports }, { file, resolve, mocked }) {
  const real = (f) => (path.isAbsolute(f) ? realpathSync(f) : f);
  // And what the test file itself would get for a plain path to the code.
  const plain = read.filter((f) => /\.[jt]sx?$/.test(f) && !/\.proof\.\w+$/.test(f)).map((f) => [file, `./${path.relative(path.dirname(file), f).replaceAll("\\", "/").replace(/\.\w+$/, "")}`.replace("./../", "../"), f]);
  for (const [from, name, to] of [...imports, ...plain]) {
    if (/\.d\.[cm]?ts$/.test(to)) continue;
    // Where a runner can't find a file at all, it loads no other one either.
    const wrong = (await resolve(from, name)).find((f) => f && !(path.isAbsolute(f) && !existsSync(f)) && real(f) !== real(to));
    if (wrong) throw `The contracts are about ${to}, but the tests run other code: here, \`${name}\` in ${from} is ${wrong}. Look for an alias, a mock or a condition in the settings of the test runner`;
    if (mocked?.(to, from, name)) throw `The contracts are about ${to}, but the tests in this file get a mock instead. Call \`checkContracts\` in a test file without it`;
  }
}

/** The test that every call of `checkContracts` declares, by its name: the first, or the second if the check could not be done. */
const SAME = "the tests run the code that the contracts are about";
const DONE = "holdsup can check the contracts";
const LATE = "`checkContracts` never ran, or ran when it was too late to add tests, so contracts were left out. Call it at the top of a test file or in `describe`, and not in a hook, a test or a timer";

/** The folder of the package that a file belongs to. A `package.json` without a name only has settings for its folder. */
function packageOf(file) {
  for (let dir = path.dirname(file); ; dir = path.dirname(dir)) {
    try {
      if (JSON.parse(readFileSync(path.join(dir, "package.json"), "utf8")).name) return dir;
    } catch {}
    if (dir === path.dirname(dir)) return process.cwd();
  }
}

/**
 * Declares a group for each contract and a test for each of its rules. `session` is how this test runner finds files, and `root` the folder that
 * paths count from. Gives what has to run again after the tests, because they can replace the code too.
 */
function declare({ describe, test, session, root }, paths, settings) {
  const contracts = new Map();
  const fail = (e) => {
    const message = typeof e === "string" ? e : e instanceof TypeError ? e.stack : (e?.message ?? String(e));
    // The place in this file is of no use to anyone.
    throw Object.assign(new Error(message), { stack: message });
  };
  let loads;
  try {
    const from = root();
    const found = ask(paths, settings, from);
    loads = found.loads;
    for (const r of found.results) {
      // Seen from where the tests were started, so that it is clear which folder was checked.
      const contract = path.relative(process.cwd(), path.resolve(from, r.id.slice(0, r.id.lastIndexOf("/")))).replaceAll("\\", "/");
      contracts.set(contract, [...(contracts.get(contract) ?? []), r]);
    }
  } catch (e) {
    // Not every runner counts an exception in `describe` as a failure, and the caller may catch it.
    test(DONE, () => fail(e));
    return () => {};
  }
  const same = async () => {
    try {
      await compare(loads, session());
    } catch (e) {
      fail(e);
    }
  };
  test(SAME, same);
  for (const [contract, rules] of contracts) {
    describe(contract, () => {
      for (const r of rules) {
        test(r.rule, () => {
          if (!r.ok) fail(r.message);
        });
      }
    });
  }
  return same;
}

module.exports = { DONE, LATE, SAME, check, declare, engine, packageOf };
