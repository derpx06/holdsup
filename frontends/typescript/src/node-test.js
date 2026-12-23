import { createRequire, registerHooks } from "node:module";
import { isAbsolute } from "node:path";
import { after, describe, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { getCallSites } from "node:util";
import { asked, textOf } from "./loaded.cjs";
import { scripts } from "./scripts.js";
import { LATE, declare, packageOf } from "./testing.cjs";

const pathOf = (url) => (url?.startsWith("file:") ? fileURLToPath(url) : url);
const ours = (f) => isAbsolute(f) && !/[\\/]node_modules[\\/]/.test(f) && !f.startsWith(import.meta.dirname);
let calls = 0;
const again = [];
// With `--test-isolation=none`, one process runs all test files.
const callers = new Set();
const importers = new Set();
// Who asked for each file, and by which name.
const links = new Map();
const link = (from, to, name) => (to === import.meta.filename ? importers.add(from) : links.set(to, (links.get(to) ?? new Map()).set(from, name)));
// What was there before this file ran, which nobody saw asking for others: at least the first one that wants holdsup.
const early = scripts();
registerHooks({
  resolve: (name, context, next) => {
    const found = next(name, context);
    const [from, to] = [context.parentURL, found.url].map((u) => u?.startsWith("file:") && pathOf(u.replace(/[?#].*$/, "")));
    if (from && to && ours(from) && (ours(to) || found.url === import.meta.url)) link(from, to, name);
    return found;
  },
});

export const checkContracts = (paths, settings) => {
  calls++;
  const file = testFile();
  callers.add(file);
  again.push(declare({ describe, test, session: () => session(file), root: () => packageOf(file) }, paths, settings));
};
after(async () => {
  try {
    const { resolve } = session(import.meta.filename);
    for (const f of early.filter(ours)) {
      for (const name of asked(textOf(f))) for (const to of await resolve(f, name)) if (to && (ours(to) || to === import.meta.filename)) link(f, to, name);
    }
    const without = importers.size ? silent((await import("typescript")).default) : [];
    if (!calls || again.length !== calls || without.length) throw new Error([LATE, ...without].join("\n"));
    for (const same of again) await same();
  } catch (e) {
    // If the tests run in this process, Node.js reports the error and still ends with 0.
    process.exitCode = 1;
    throw e;
  }
});

/** The files that import `checkContracts`, or a function of the project that uses it, and neither call it nor give it to others. */
function silent(ts) {
  const out = [];
  // What each file has that makes the call.
  const has = new Map([[import.meta.filename, new Set(["checkContracts"])]]);
  for (const [to, names] of has) {
    const from = to === import.meta.filename ? [...importers].map((f) => [f, "holdsup/node"]) : links.get(to) ?? [];
    for (const [file, name] of from) {
      const given = handsOn(ts, file, name, names);
      if (given?.size && !has.has(file)) has.set(file, given);
      if (!callers.has(file) && !given?.size && (given || importers.has(file))) out.push(file);
    }
  }
  return [...new Set(out)];
}

/** Under which names a file gives the functions `names` of `from` to others: what it exports is one of them, or has a function that uses one. Nothing if it doesn't mention them. */
function handsOn(ts, path, from, names) {
  const file = ts.createSourceFile(path, textOf(path), ts.ScriptTarget.Latest, true);
  const exported = [];
  // What each name at the top of the file stands for.
  const made = new Map();
  for (const s of file.statements) {
    const modifiers = (s.modifiers ?? []).map((m) => m.kind);
    const out = modifiers.includes(ts.SyntaxKind.ExportKeyword);
    if (ts.isVariableStatement(s)) for (const d of s.declarationList.declarations) if (ts.isIdentifier(d.name) && d.initializer) made.set(d.name.text, d.initializer), out && exported.push([d.name.text, d.initializer]);
    if (ts.isFunctionDeclaration(s) || ts.isClassDeclaration(s)) s.name && made.set(s.name.text, s), out && exported.push([modifiers.includes(ts.SyntaxKind.DefaultKeyword) ? "default" : s.name.text, s]);
    if (ts.isExportAssignment(s)) exported.push(["default", s]);
    if (ts.isExportDeclaration(s) && !s.isTypeOnly) {
      if (!s.exportClause) s.moduleSpecifier.text === from && names.forEach((n) => exported.push([n, s]));
      else if (ts.isNamespaceExport(s.exportClause)) exported.push([s.exportClause.name.text, s]);
      else if (!s.moduleSpecifier || s.moduleSpecifier.text === from) s.exportClause.elements.forEach((e) => exported.push([e.name.text, e.propertyName ?? e.name]));
    }
    if (ts.isExpressionStatement(s) && ts.isBinaryExpression(s.expression)) {
      const [, , name] = /^(module\.)?exports(?:\.(\w+))?$/.exec(s.expression.left.getText()) ?? [undefined];
      const { right } = s.expression;
      if (name) exported.push([name, right]);
      else if (/^module\.exports$/.test(s.expression.left.getText())) ts.isObjectLiteralExpression(right) ? right.properties.forEach((p) => exported.push([p.name?.text ?? "default", p])) : exported.push(["default", right]);
    }
  }
  const local = new Set([...names].filter((n) => n !== "default"));
  let mentions = false;
  const visit = (n) => {
    if (ts.isImportDeclaration(n) && n.moduleSpecifier.text === from) {
      const { name, namedBindings } = n.importClause ?? {};
      if (name && names.has("default")) local.add(name.text);
      if (namedBindings && ts.isNamedImports(namedBindings)) for (const e of namedBindings.elements) if (names.has((e.propertyName ?? e.name).text)) local.add(e.name.text);
    }
    if (ts.isIdentifier(n) && local.has(n.text)) mentions = true;
    ts.forEachChild(n, visit);
  };
  visit(file);
  // A call outside of a function has run by now, or never will.
  const uses = (n, inside, seen) => {
    if (ts.isExportDeclaration(n)) return n.moduleSpecifier.text === from;
    if (ts.isIdentifier(n)) {
      if (local.has(n.text)) return inside || !ts.isCallExpression(n.parent) || n.parent.expression !== n;
      const to = made.get(n.text);
      return !!to && !seen.has(to) && !!seen.add(to) && uses(to, inside, seen);
    }
    return !!ts.forEachChild(n, (c) => uses(c, inside || ts.isFunctionLike(n), seen));
  };
  const given = new Set(exported.filter(([, n]) => uses(n, false, new Set())).map(([name]) => name));
  return mentions || given.size ? given : undefined;
}

/** The file that a call came from. A function that makes the call for others belongs to the file that uses it. */
function testFile() {
  const all = getCallSites(200).map((s) => pathOf(s.scriptName));
  const others = all.slice(all.lastIndexOf(import.meta.filename) + 1);
  const end = others.findIndex((f) => !isAbsolute(f));
  return others.slice(0, end < 0 ? undefined : end).at(-1) ?? process.argv[1] ?? import.meta.filename;
}

// Node.js remembers what a name led to, so each question needs a new one.
let count = 0;

function session(file) {
  let asked;
  // `import.meta.resolve` only answers for this file. With this, it answers for any other, and goes through what the tests were started with.
  registerHooks({ resolve: (name, context, next) => (asked && name === `holdsup:${count}` ? next(asked.name, { ...context, parentURL: pathToFileURL(asked.from).href }) : next(name, context)) });
  const attempt = (f) => {
    try {
      return f();
    } catch {
      return undefined;
    }
  };
  const imported = (from, name) => {
    asked = { from, name };
    const url = attempt(() => import.meta.resolve(`holdsup:${++count}`));
    asked = undefined;
    return pathOf(url);
  };
  // `mock.module` gives a mock the address of the file that it stands for, and more.
  const mocked = (path) => /[?&]node-test-mock=/.test(attempt(() => import.meta.resolve(pathToFileURL(path).href)));
  return { file, mocked, loaded: scripts, complete: true, resolve: async (from, name) => [imported(from, name), attempt(() => createRequire(from).resolve(name))] };
}
