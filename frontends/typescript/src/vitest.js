import { createRequire } from "node:module";
import { afterAll, describe, expect, test as declared } from "vitest";
import { scripts } from "./scripts.js";
import { DONE, LATE, SAME, declare } from "./testing.cjs";

// Vitest chooses the tests for `--watch`, `--changed` and `related` by the imports in the test file, before anything here runs. It can't
// see which files the engine reads, so `vitest.config` has to say that a change in them concerns every test:
//   forceRerunTriggers: [...configDefaults.forceRerunTriggers, `${import.meta.dirname.replaceAll("\\", "/")}/src/**`]
// `**/src/**` would miss projects inside a folder that starts with a dot. In watch mode, a new proof file is only noticed with the next change.
// With `requireAssertions`, a test needs an `expect`.
const test = (name, run) => declared(name, async () => (await run(), expect(true).toBe(true)));
export const checkContracts = (paths, settings) => {
  const file = watch();
  file.calls++;
  // A file has no tests until Vitest has collected all of them.
  if (globalThis.__vitest_worker__?.current?.file?.tasks?.length) throw new Error(LATE);
  file.again.push(declare({ describe, test, session, root: () => globalThis.__vitest_worker__?.config?.root ?? process.cwd() }, paths, settings));
};

// Vitest says nothing about tests that are declared after it has collected them. So at the end, this looks for them in what it collected.
// Without `isolate`, several test files share this module.
const files = new Map();
function watch() {
  const path = globalThis.__vitest_worker__?.filepath;
  if (!files.has(path)) {
    const file = { calls: 0, again: [] };
    files.set(path, file);
    const count = (task) => (task.tasks ?? []).reduce((n, t) => n + count(t), [DONE, SAME].includes(task.name) ? 1 : 0);
    // What Vitest gives to a hook differs between its versions, and it reads the names of the parameters.
    afterAll(async function () {
      if (!file.calls || count([...arguments].find((a) => a?.tasks)?.file ?? {}) < file.calls) throw new Error(LATE);
      for (const same of file.again) await same();
    });
  }
  return files.get(path);
}
watch();

/** Vitest has no public way to ask where an import leads. */
function session() {
  const { version } = createRequire(import.meta.url)("vitest/package.json");
  const { filepath, environment, rpc } = globalThis.__vitest_worker__ ?? {};
  const ask = globalThis.__vitest_worker__?.rpc?.[+version.split(".")[0] < 4 ? "resolveId" : "resolve"];
  if (!ask || !filepath || !environment) throw `holdsup can't ask Vitest ${version} which files it loads. Look for a newer version of holdsup`;
  const kind = environment.viteEnvironment ?? environment.transformMode ?? environment.name;
  return {
    file: filepath,
    resolve: async (from, name) => [(await ask.call(rpc, name, from, kind).catch(() => undefined))?.id?.replace(/[?#].*$/, "")],
    loaded: scripts,
    complete: true,
    mocked: (file) => !!globalThis.__vitest_mocker__?.getDependencyMock(file.replaceAll("\\", "/")),
  };
}
