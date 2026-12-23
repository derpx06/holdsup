"use strict";
const { createRequire } = require("node:module");
const { afterAll, afterEach, describe, expect, jest: mocks, test: declared } = require("@jest/globals");
const { LATE, declare, packageOf } = require("./testing.cjs");

// Jest chooses the tests for `--watch`, `--onlyChanged` and `--findRelatedTests` by what the test file requires, so these skip the contracts
// when only the code or a proof file changed, and Jest has no setting against that. `--watchAll` and a plain `jest` run them.
// If something asks for an `expect` in every test, this has one.
const test = (name, run) => declared(name, async () => (await run(), expect(true).toBe(true)));
// Jest forgets what it has loaded before each test if its settings say so.
const loaded = new Set();
const look = () => Object.keys(require.cache).forEach((f) => loaded.add(f));
let calls = 0;
const again = [];
exports.checkContracts = (paths, settings) => {
  calls++;
  // Jest has no public way to ask for its `rootDir`.
  again.push(declare({ describe, test, session, root: () => expect.getState().snapshotState?._rootDir ?? packageOf(expect.getState().testPath) }, paths, settings));
};
afterEach(look);
// With `automock`, Jest runs this file to see what it exports, and then gives the tests a `checkContracts` that does nothing.
afterAll(async () => {
  if (!calls) throw new Error('`checkContracts` never ran, so no contract was checked. With `automock`, add `unmockedModulePathPatterns: ["/node_modules/holdsup/"]` to the settings of Jest');
  if (again.length !== calls) throw new Error(LATE);
  for (const same of again) await same();
});

// Jest replaces `createRequire`, so this follows its settings.
const session = () => ({
  file: expect.getState().testPath,
  loaded: () => (look(), loaded),
  resolve: async (from, name) => [attempt(() => createRequire(from).resolve(name))],
  // By its name too: what `__mocks__` has for a package is used without any `jest.mock`, but only for that.
  mocked: (file, from, name) =>
    attempt(() => require(file) !== mocks.requireActual(file)) || attempt(() => createRequire(from)(name) !== mocks.requireActual(createRequire(from).resolve(name))),
});
const attempt = (f) => {
  try {
    return f();
  } catch {
    return undefined;
  }
};
