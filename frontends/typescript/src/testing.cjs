// Runs the engine and turns its results into tests. CommonJS, because Jest can't load anything else without extra settings.
"use strict";
const { spawnSync } = require("node:child_process");
const { randomUUID } = require("node:crypto");
const { existsSync, readFileSync, realpathSync, rmSync } = require("node:fs");
const { tmpdir } = require("node:os");
const path = require("node:path");
const { fileURLToPath } = require("node:url");
const { others } = require("./loaded.cjs");

function engine() {
  const set = process.env.HOLDSUP_BIN;
  // Windows starts these with cmd.exe, which would run a part of the path as a command. Older versions of Node.js don't refuse that. Windows ignores dots and spaces at the end.
  if (/\.(cmd|bat)[. ]*$/i.test(set)) throw new Error("HOLDSUP_BIN has to be holdsup.exe itself, not a script");
  // A path counts from here, wherever the engine is started.
  if (set) return [/[\\/]/.test(set) ? path.resolve(set) : set, {}];
  try {
    const own = path.dirname(require.resolve(`@holdsup/${process.platform}-${process.arch}/package.json`));
    const bin = path.join(own, process.platform === "win32" ? "holdsup.exe" : "holdsup");
    if (existsSync(bin)) return [bin, { HOLDSUP_LIBRARY: `typescript=${path.dirname(__dirname)}` }];
  } catch {}
  // What is on PATH may be this package's own command, which has no engine either.
  if (process.env.HOLDSUP_ON_PATH) return [path.join(__dirname, "no engine"), {}];
  return ["holdsup", { HOLDSUP_ON_PATH: "1" }];
}

/** The options that only change how long a check takes and how much of it is written down. */
const OPTIONS = { "--timeout": 1, "--inputs": 1, "--two-solvers": 0, "--no-cache": 0, "--debug": 0, "--try": 0 };
const LESS = ["--changed", "--base", "--language"];

/** The results of a check, one for each rule, and which files the code was read from. Paths count from `cwd`. Throws if the check itself could not be done. */
function ask(paths = [], { accept = [], skip = [], options = [] } = {}, cwd = process.cwd()) {
  for (let i = 0; i < options.length; i += 1 + OPTIONS[options[i]]) {
    const o = options[i];
    if (LESS.includes(o)) throw new Error(`\`${o}\` can leave out contracts, so the tests would pass without them. Use it with \`holdsup check\` on the command line`);
    if (o === "--accept") throw new Error("`--accept` changes which verdicts pass. Use `accept` for that");
    if (!Object.hasOwn(OPTIONS, o)) throw new Error(`\`${o}\` is not an option for tests. There are ${Object.keys(OPTIONS).join(", ")}`);
  }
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
  if (report.left_out !== 0) throw new Error(`holdsup left out ${report.left_out ?? "an unknown number of"} proof files, so the tests would pass without them`);
  const problems = report.errors.map((e) => `${e.file}:${e.line}: ${e.message}`);
  if (problems.length || !report.results.length) throw new Error(problems.join("\n") || "holdsup found no contracts");
  // What the engine only tells people, because it isn't sure that it matters.
  const said = run.stderr.trim().split("\n").filter((line) => {
    const [, file, away] = /^holdsup: `(.+)` is not checked, because (that is a link out of the project)?/.exec(line) ?? [];
    if (!away) return line;
    // Its own package may check it, or nobody.
    const [link, at] = linkTo(cwd, file);
    if (![paths, skip].flat(2).some((d) => existsSync(path.resolve(cwd, d)) && under(realpathSync(path.resolve(cwd, d)), at))) {
      throw new Error(`\`${link}\` is a link out of the project, so what is there is not checked, and there are proof files. Add it to the paths, or to \`skip\` if other tests check them`);
    }
  });
  if (said.length) console.warn(said.join("\n"));
  if (!loads?.imports) throw new Error("this version of holdsup's engine doesn't say which files it read, which this package needs to know");
  return { loads, results: report.results.map((r) => ({ id: r.id, rule: r.rule, verdict: r.verdict, ok: r.ok === true, message: r.message })) };
}

const under = (dir, f) => !/^\.\.([\\/]|$)/.test(path.relative(dir, f)) && !path.isAbsolute(path.relative(dir, f));

/** The link out of `root` that a file in it is behind, and where that leads. */
function linkTo(root, file) {
  const parts = path.relative(root, path.resolve(root, file)).split(path.sep);
  for (let i = 1; i < parts.length; i++) {
    const link = path.join(root, ...parts.slice(0, i));
    if (!under(realpathSync(root), realpathSync(link))) return [parts.slice(0, i).join("/"), realpathSync(link)];
  }
  return [file, path.resolve(root, file)];
}

/** Checks contracts and returns one result for each rule, whatever it is. Throws if the check itself could not be done. */
const results = (paths, settings) => ask(paths, settings, packageOf(caller())).results;

/** The file outside of this one that made the call. The tests can be started anywhere, and another package there can have a `src` too. */
function caller() {
  const { prepareStackTrace: before, stackTraceLimit: limit } = Error;
  try {
    Error.stackTraceLimit = 100;
    Error.prepareStackTrace = (_, sites) => sites.map((s) => s.getFileName());
    const files = new Error().stack.filter(Boolean).map((f) => (f.startsWith("file:") ? fileURLToPath(f) : f));
    const file = files.find((f) => f !== __filename && path.isAbsolute(f));
    if (!file) throw new Error("holdsup can't tell which test file calls it, and so in which project. Call it in a function of that file, as in `() => check(\"src\")`");
    return file;
  } finally {
    Error.prepareStackTrace = before;
    Error.stackTraceLimit = limit;
  }
}

/** The same, but throws if a rule is not fine, so that nobody has to look at the results. */
function check(paths, settings) {
  const all = results(paths, settings);
  const bad = all.filter((r) => !r.ok);
  if (bad.length) throw new Error(bad.map((r) => `${r.id}\n${r.message}`).join("\n\n"));
  return all;
}

/**
 * Fails if this test file gets other code than the one that a contract is about, because of an alias, a mock or an old build for example.
 * It can only know what has been loaded by now, and in Jest only what the text of the files names.
 */
async function compare({ read, imports }, session) {
  const { file, resolve, mocked } = session;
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
  await others(read, session);
}

/** The test that every call of `checkContracts` declares, by its name: the first, or the second if the check could not be done. */
const SAME = "what this test file loads is the code that the contracts are about";
const DONE = "holdsup can check the contracts";
const LATE = "`checkContracts` never ran, or ran when it was too late to add tests, so contracts were left out. Call it at the top of a test file or in `describe`, and not in a hook, a test or a timer";

/** The folder of the package that a file belongs to. A `package.json` without a name only has settings for its folder. */
function packageOf(file) {
  for (let dir = path.dirname(file); ; dir = path.dirname(dir)) {
    const about = path.join(dir, "package.json");
    if (existsSync(about)) {
      try {
        // Some editors on Windows start a file with this mark, which Node.js accepts in a package.json.
        if (JSON.parse(readFileSync(about, "utf8").replace(/^\uFEFF/, "")).name) return dir;
      } catch (e) {
        // The next one above is another package.
        throw new Error(`can't tell to which package ${file} belongs, because ${about} can't be read: ${e.message}`);
      }
    }
    if (dir === path.dirname(dir)) return process.cwd();
  }
}

/**
 * Declares a group for each contract and a test for each of its rules. `session` is how this test runner finds files, and `root` the folder that
 * paths count from. Gives what has to run again after the tests, because they can replace the code too, with `bad`: what is not fine.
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
    return Object.assign(() => {}, { bad: [{ id: DONE, message: e?.message ?? String(e) }] });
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
  same.bad = [...contracts.values()].flat().filter((r) => !r.ok);
  return same;
}

module.exports = { DONE, LATE, SAME, check, declare, engine, packageOf, results };
