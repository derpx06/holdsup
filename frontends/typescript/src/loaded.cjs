// Looks at what a test file loads, for another version of the code that the contracts are about: compiled some time ago, or behind an alias.
"use strict";
const { existsSync, readdirSync, readFileSync, realpathSync } = require("node:fs");
const { createRequire } = require("node:module");
const path = require("node:path");

const CODE = /\.[cm]?[jt]sx?$/;
const stem = (f) => f.replace(CODE, "");
const bare = (f) => stem(f).replace(/(^|[\\/])index$/, "");
const slashed = (f) => f.replaceAll("\\", "/");
const attempt = (f) => {
  try {
    return f();
  } catch {
    return undefined;
  }
};
const textOf = (f) => attempt(() => readFileSync(f, "utf8")) ?? "";
const json = (text) => Object(attempt(() => JSON.parse(text)));

/** The folder and the text of the `package.json` with a name that a file belongs to. */
function packageOf(file) {
  for (let dir = path.dirname(file); ; dir = path.dirname(dir)) {
    const own = json(textOf(path.join(dir, "package.json")));
    if (own.name) return { dir, own };
    if (dir === path.dirname(dir)) return { dir: undefined, own: {} };
  }
}

/** The names in every `import`, `export … from` and `require`. One in a comment counts too, which only means to look at a file more. */
const asked = (text) => [...text.replace(/\b(?:import|export)\s+type\b[^;"'`]*["'][^"'\n]*["']/g, "").matchAll(/\b(?:from|import|require)\s*\(?\s*(["'`])([^"'`\n$]+)\1/g)].map((m) => m[2]);

/** The files that a compiled file was made from by its source map, each with its text at that time, if the map has it. */
function sourcesOf(file, text) {
  const at = [...text.matchAll(/\/[/*][#@] sourceMappingURL=([^\s*]+)/g)].at(-1)?.[1];
  if (!at) return new Map();
  const data = /^data:[^,]*?(;base64)?,(.*)$/s.exec(at);
  const inside = () => (data[1] ? Buffer.from(data[2], "base64").toString() : decodeURIComponent(data[2]));
  const found = data ? json(inside()) : json(textOf(path.resolve(path.dirname(file), at)));
  return new Map([found, ...(found.sections ?? []).map((s) => s.map)].flatMap((m) => (m?.sources ?? []).map((s, i) => [path.resolve(path.dirname(file), m.sourceRoot ?? "", String(s).replace(/^file:\/\//, "")), m.sourcesContent?.[i]])));
}

/** Code that changes a built-in, or that a tool wrote around the rest. */
const BUILTIN = /^(Math|Number|Array|String|Object|Boolean|BigInt|JSON|Reflect|Symbol|globalThis|global|window|self|isNaN|isFinite|parseInt|parseFloat|NaN|Infinity|undefined)$/;
const MUTATES = /^(push|pop|shift|unshift|splice|sort|reverse|fill|copyWithin|set|add|delete|clear)$/;
const DEFINES = /^(Object\.(assign|definePropert(y|ies)|setPrototypeOf)|Reflect\.(set|defineProperty|deleteProperty|setPrototypeOf))$/;
const AROUND = /^(Object\.defineProperty\(exports, Symbol\.toStringTag,|Object\.defineProperty\(exports, "(__esModule"|\w+", \{ enumerable: true, get)|_?_?export(Star)?\((exports|\w+_exports),|__exportStar\(|module\.exports = __toCommonJS\(|0 && )/;

/**
 * What a file has outside of its functions, without types, spaces and other things that compilers change: `names` says what each name stands for,
 * `rest` is what has no name, `gives` says under which name others get what, `from` are the files that it loads, and `imports` the names from there.
 * `writes` has the names that each part changes something in, also in its functions.
 */
function parts(ts, text, name) {
  const file = ts.createSourceFile(name, text, ts.ScriptTarget.Latest, true);
  const K = ts.SyntaxKind;
  const out = { names: new Map(), rest: [], gives: new Map(), from: new Set(), imports: new Set(), writes: new Map(), order: [] };
  // What comes from other files has the name of that file before it, with `require` and with `import * as`.
  const others = new Set(["exports"]);
  const variables = file.statements.filter(ts.isVariableStatement).flatMap((s) => [...s.declarationList.declarations]);
  const required = (e) => !!e && ((ts.isCallExpression(e) && ts.isIdentifier(e.expression) && (e.expression.text === "require" || (/^_/.test(e.expression.text) && e.arguments.some(required)))) || (ts.isParenthesizedExpression(e) && required(e.expression)));
  const of = (d) => d.name.getText().replace(/\s+/g, "");
  for (const d of variables) if (required(d.initializer)) others.add(of(d));
  // `import { a as b }` is `a_1.a` with `require`.
  const renamed = new Map();
  for (const s of file.statements) {
    const { name, namedBindings } = s.importClause ?? {};
    for (const e of namedBindings?.elements ?? []) renamed.set(e.name.text, (e.propertyName ?? e.name).text), out.imports.add((e.propertyName ?? e.name).text);
    if (name) out.imports.add(name.text);
    if (namedBindings?.name) others.add(namedBindings.name.text);
  }
  /** The name of a part of something, and not of a variable. */
  const label = (n) => {
    const p = n.parent;
    return p.propertyName === n || (p.name === n && (ts.isPropertyAccessExpression(p) || ts.isPropertyAssignment(p) || ts.isClassElement(p) || ts.isMethodDeclaration(p) || ts.isAccessor(p) || ts.isMetaProperty(p))) || p.label === n;
  };
  // The part that each child is, because `{ a: b }` and `{ a = b }` have the same children.
  const roles = (n) => new Map(Object.entries(n).flatMap(([k, v]) => (k === "parent" || !v || typeof v !== "object" ? [] : Array.isArray(v) ? v.map((x) => [x, k]) : [[v, k]])));
  const shape = (n) => {
    if (ts.isIdentifier(n)) return label(n) ? [n.kind, n.text] : ["name", renamed.get(n.text) ?? n.text];
    if (ts.isParenthesizedExpression(n)) return shape(n.expression);
    if (ts.isPropertyAccessExpression(n) && ts.isIdentifier(n.expression) && others.has(n.expression.text)) return out.imports.add(n.name.text), ["name", n.name.text];
    // `(0, a_1.f)(x)` calls `f`.
    if (ts.isBinaryExpression(n) && n.operatorToken.kind === K.CommaToken && ts.isNumericLiteral(n.left)) return shape(n.right);
    // `{ a }` can become `{ a: a2 }`.
    if (ts.isShorthandPropertyAssignment(n) && !n.objectAssignmentInitializer) return [K.PropertyAssignment, null, undefined, "name", [K.Identifier, n.name.text], "initializer", ["name", renamed.get(n.name.text) ?? n.name.text]];
    const kids = [];
    const role = roles(n);
    ts.forEachChild(n, (c) => {
      const as = role.get(c);
      if (![K.ExportKeyword, K.DefaultKeyword].includes(c.kind) && !(ts.isEmptyStatement(c) && as === "statements")) kids.push(as, shape(c));
    });
    const which = ts.isVariableDeclarationList(n) ? n.flags & ts.NodeFlags.BlockScoped : (n.operator ?? n.keywordToken ?? (ts.isHeritageClause(n) ? n.token : null));
    return [n.kind, which, kids.length ? undefined : n.text, ...kids];
  };
  const written = (n, all = new Set()) => {
    const root = (e) => {
      let field;
      for (; ts.isPropertyAccessExpression(e) || ts.isElementAccessExpression(e) || ts.isParenthesizedExpression(e); e = e.expression) if (!ts.isParenthesizedExpression(e)) field = e.name;
      // `globalThis.Math = …` changes `Math`, and `globalThis.counter = …` nothing that matters.
      if (ts.isIdentifier(e)) all.add(field && /^(globalThis|global|window|self)$/.test(e.text) ? field.text : e.text);
    };
    if (ts.isBinaryExpression(n) && n.operatorToken.kind >= K.FirstAssignment && n.operatorToken.kind <= K.LastAssignment) root(n.left);
    if (((ts.isPrefixUnaryExpression(n) || ts.isPostfixUnaryExpression(n)) && [K.PlusPlusToken, K.MinusMinusToken].includes(n.operator)) || ts.isDeleteExpression(n)) root(n.operand ?? n.expression);
    if (ts.isCallExpression(n) && ts.isPropertyAccessExpression(n.expression)) DEFINES.test(n.expression.getText()) ? n.arguments[0] && root(n.arguments[0]) : MUTATES.test(n.expression.name.text) && root(n.expression.expression);
    ts.forEachChild(n, (c) => void written(c, all));
    return all;
  };
  const put = (key, n) => {
    out.names.set(key, shape(n));
    out.writes.set(key, written(n));
    if (!ts.isFunctionLike(n)) out.order.push(key);
  };
  const from = (name) => out.from.add(path.posix.basename(bare(name)));
  for (const s of file.statements) {
    if (s.moduleSpecifier) from(s.moduleSpecifier.text);
    for (const [, , name] of ts.isVariableStatement(s) || ts.isExpressionStatement(s) ? s.getText().matchAll(/\brequire\((["'])([^"']+)\1\)/g) : []) from(name);
    const gives = (name, own) => out.gives.set(name, own);
    if (ts.isExportDeclaration(s)) for (const e of s.exportClause?.elements ?? []) gives(e.name.text, (e.propertyName ?? e.name).text);
    if (s.modifiers?.some((m) => m.kind === K.ExportKeyword)) for (const d of s.declarationList?.declarations ?? [s]) if (d.name?.text) gives(s.modifiers.some((m) => m.kind === K.DefaultKeyword) ? "default" : d.name.text, d.name.text);
    for (const [, name, own] of ts.isExpressionStatement(s) ? [...s.getText().matchAll(/\bexports, "(\w+)", \{ enumerable: true, get: function \(\) \{ return (?:\w+\.)?(\w+); \} \}/g), ...s.getText().matchAll(/(?<=^__export\([^]*)(\w+): \(\) => (?:\w+\.)?(\w+)/g)] : []) gives(name, own);
    if (ts.isImportDeclaration(s) || ts.isExportDeclaration(s) || ts.isEmptyStatement(s) || (ts.isExpressionStatement(s) && ts.isStringLiteral(s.expression))) continue;
    if (ts.isVariableStatement(s)) {
      for (const d of s.declarationList.declarations) if (!required(d.initializer) && !/^__|_exports$/.test(of(d))) d.initializer ? put(of(d), d.initializer) : out.names.set(of(d), [""]);
    } else if (ts.isFunctionDeclaration(s) || ts.isClassDeclaration(s)) put(s.name?.text ?? "default", s);
    else if (ts.isExportAssignment(s)) put("default", s.expression);
    else {
      let e = ts.isExpressionStatement(s) && s.expression;
      // What compilers write around the code.
      if (e && AROUND.test(e.getText())) continue;
      const names = [];
      while (e && ts.isBinaryExpression(e) && e.operatorToken.kind === K.EqualsToken && /^exports\.\w+$/.test(e.left.getText())) names.push(e.left.name.text), (e = e.right);
      if (!names.length) out.rest.push({ shape: shape(s), writes: written(s) }), out.order.push("");
      // `exports.f = f` says nothing about what `f` is, and neither does `exports.f = void 0`.
      else if (!ts.isIdentifier(e) && !ts.isVoidExpression(e)) for (const n of names) put(n, e), gives(n, n);
      else if (ts.isIdentifier(e)) for (const n of names) gives(n, e.text);
    }
  }
  return out;
}

/** The same for the text of a source file, once for each way in which a compiler can write new syntax for an old runtime. */
function compiled(ts, file, text) {
  const own = settings(ts, file);
  const T = ts.ScriptTarget;
  const ending = CODE.exec(file)[0];
  // Not the real name: TypeScript 6 stops with an error of its own if a file imports one with its own name.
  const fileName = `holdsup code${ending}`;
  const base = { ...own, moduleResolution: undefined, sourceMap: false, inlineSourceMap: false, declaration: false, declarationMap: false, composite: false, isolatedDeclarations: false, noEmitHelpers: true };
  const by = [own.target, T.ESNext, T.ES2022, T.ES2020, T.ES2019, T.ES2017, T.ES2015].flatMap((target) => [ts.ModuleKind.ESNext, ts.ModuleKind.CommonJS].map((module) => ts.transpileModule(text, { fileName, compilerOptions: { ...base, module, target } }).outputText));
  // Many tools use esbuild, which writes some things in another way, and once more in another way in a bundle. It came with tsx.
  const esbuild = attempt(() => createRequire(require.resolve("tsx"))("esbuild"));
  const more = { loader: ending.replace(/^\.[cm]?/, ""), tsconfigRaw: { compilerOptions: { useDefineForClassFields: own.useDefineForClassFields } } };
  for (const target of ["esnext", "es2022", "es2020", "es2019", "es2017"]) {
    for (const minifySyntax of [false, true]) {
      by.push(attempt(() => esbuild.transformSync(text, { ...more, format: "esm", target, minifySyntax }).code));
      const { loader, tsconfigRaw } = more;
      by.push(attempt(() => esbuild.buildSync({ stdin: { contents: text, loader, sourcefile: path.basename(file) }, tsconfigRaw, bundle: true, external: ["*"], write: false, logLevel: "silent", format: "esm", target, minifySyntax }).outputFiles[0].text));
    }
  }
  return [...new Set(by)].filter((t) => t !== undefined).map((t) => parts(ts, t, "a.js"));
}

/** What the tsconfig.json of a file sets. */
function settings(ts, file) {
  const config = ts.findConfigFile(path.dirname(file), ts.sys.fileExists);
  return config ? ts.convertCompilerOptionsFromJson(ts.readConfigFile(config, ts.sys.readFile).config?.compilerOptions, path.dirname(config)).options : {};
}

/** The same as `tsc` makes it, which knows the other files too, and so what is in a `const enum`. This takes longer. */
function emitted(ts, file) {
  const options = { ...settings(ts, file), noLib: true, types: [], noEmit: false, emitDeclarationOnly: false, noEmitOnError: false, declaration: false, declarationMap: false, composite: false, incremental: false, tsBuildInfoFile: undefined, sourceMap: false, inlineSourceMap: false, noEmitHelpers: true, allowJs: true, outDir: undefined, outFile: undefined, rootDir: undefined, allowImportingTsExtensions: false };
  const all = [];
  attempt(() => {
    const program = ts.createProgram([file], options);
    program.emit(program.getSourceFile(file), (_, text) => all.push(text));
  });
  return all.map((t) => parts(ts, t, "a.js"));
}

/** Whether a source file in a folder has this name in it. */
function mentioned(dir, name) {
  return (attempt(() => readdirSync(dir, { withFileTypes: true })) ?? []).some((e) => {
    const at = path.join(dir, e.name);
    return e.isDirectory() ? !/^(node_modules|dist|build|out|lib|es|esm|cjs|\..*)$/.test(e.name) && mentioned(at, name) : CODE.test(e.name) && new RegExp(`(?<![\\w$])${name.replace(/\$/g, "\\$")}(?![\\w$])`).test(textOf(at));
  });
}

/** The names by which a file gives something of its own to others. */
function exported(ts, file, text) {
  const out = new Set();
  for (const s of ts.createSourceFile(file, text, ts.ScriptTarget.Latest).statements) {
    if (ts.isExportDeclaration(s) && !s.moduleSpecifier && s.exportClause) s.exportClause.elements?.forEach((e) => out.add((e.propertyName ?? e.name).text));
    // So esbuild calls what has no name.
    const unnamed = ts.isExportAssignment(s) || (s.modifiers?.some((m) => m.kind === ts.SyntaxKind.DefaultKeyword) && !s.name);
    if (unnamed) out.add(`${path.basename(stem(file)).replace(/\W/g, "_")}_default`);
    if (!s.modifiers?.some((m) => m.kind === ts.SyntaxKind.ExportKeyword)) continue;
    for (const d of s.declarationList?.declarations ?? [s]) if (d.name?.text) out.add(d.name.text);
  }
  return out;
}

const OUTSIDE = "what runs outside of its functions";
const UNSURE = "";
/** Bundles put a number behind a name that they already have. */
const plainName = (name) => name.replace(/(\$?\d+)$/, "");

/**
 * What in `has`, a loaded file, isn't the same as in `is`, the ways to compile a source file: `null` if there is nothing, `UNSURE` if that can't be told,
 * and `undefined` if nothing of the source file is in there. If it isn't made from `one` file alone, this is about the names in `some`, and all that they use.
 * `elsewhere` says whether the project itself has a name.
 */
function different(is, has, { one, some, elsewhere }) {
  const names = (key) => new Set(is.flatMap((m) => [...m[key].keys()]));
  const known = new Map();
  let wrong;
  const agree = (a, b, m) => (!Array.isArray(a) ? a === b : Array.isArray(b) && a.length === b.length && (a[0] === "name" && b[0] === "name" ? link(a[1], b[1], m) : a.every((x, i) => agree(x, b[i], m))));
  const link = (x, y, m) => {
    if (m.names.has(x) && (has.names.has(y) || x !== y)) return has.names.has(y) && pair(x, y);
    // Something else checks the file that it is from.
    if (m.imports.has(x)) return plainName(x) === plainName(y) || (has.names.has(y) && /_default\d*$/.test(y));
    return x === y;
  };
  /** Whether `x` in the source is `y` in the loaded file, with everything that they use. */
  const pair = (x, y) => {
    const key = `${x} ${y}`;
    if (known.has(key)) return known.get(key);
    known.set(key, true);
    const same = is.some((m) => m.names.has(x) && agree(m.names.get(x), has.names.get(y), m));
    if (!same) {
      wrong ??= x;
      // What was the same only if this is.
      for (const k of [...known.keys()].slice([...known.keys()].indexOf(key))) if (known.get(k)) known.delete(k);
    }
    known.set(key, same);
    return same;
  };
  const bundle = !one || is.every((m) => [...m.from].some((f) => !has.from.has(f)));
  const all = [...(bundle ? some : names("names"))].filter((n) => is.some((m) => m.names.has(n)));
  const own = is.some((m) => m.names.size || m.rest.length);
  let shared = false;
  for (const x of all) {
    if (!bundle && !has.names.has(x) && !is.every((m) => m.names.has(x))) continue;
    const there = [...has.names.keys()].filter((y) => y === x || (bundle && plainName(y) === x && y !== x && !is.some((m) => m.names.has(y))));
    // It can also have another name inside, and then only be known by the one that others see.
    const inside = !there.length && [...names("gives")].filter((n) => is.some((m) => m.gives.get(n) === x)).map((n) => has.gives.get(n)).find((y) => has.names.has(y));
    if (inside) {
      if (!pair(x, inside)) return UNSURE;
      there.push(inside);
    }
    if (!there.length) {
      if (bundle) continue;
      return x;
    }
    shared = true;
    const fine = there.filter((y) => pair(x, y));
    if (!fine.length) return wrong ?? x;
    // Two with this name, and one of them is something else. That could be this one, before a change.
    if (there.some((y) => !fine.includes(y) && !(y !== x && elsewhere(y)))) return UNSURE;
  }
  if (own && !shared && !(is.some((m) => m.rest.length) && !all.length)) return undefined;
  // What has no name runs in its order.
  const runs = (m) => {
    let at = 0;
    const left = [];
    for (const r of has.rest) at < m.rest.length && agree(m.rest[at].shape, r.shape, m) ? at++ : left.push(r);
    return at === m.rest.length && left;
  };
  const left = is.map(runs).filter(Boolean);
  if (!left.length) return OUTSIDE;
  const used = new Set([...known].filter(([, same]) => same).map(([key]) => key.split(" ")[1]));
  const touches = (writes) => [...writes].some((n) => used.has(n) || (BUILTIN.test(n) && !has.names.has(n)));
  const extra = [...has.names.keys()].filter((y) => !used.has(y) && !is.some((m) => m.names.has(y)));
  if (bundle) return left.some((rest) => !rest.some((r) => touches(r.writes))) && !extra.some((y) => touches(has.writes.get(y) ?? [])) ? null : OUTSIDE;
  if (left.every((rest) => rest.length)) return OUTSIDE;
  for (const y of extra) if (!/^_/.test(y) || touches(has.writes.get(y) ?? [])) return y;
  if ([...has.from].some((f) => !/^(tslib|jsx-(dev-)?runtime)$|[@/]helpers|@babel/.test(f) && !is.some((m) => m.from.has(f)))) return OUTSIDE;
  for (const n of names("gives")) if (has.gives.has(n) && !is.some((m) => m.gives.get(n) === has.gives.get(n))) return n;
  // Whether something is changed before or after it is read only matters if something is changed.
  const order = (m) => JSON.stringify(m.order.filter((n) => !/^_/.test(n)));
  return has.rest.length && !is.some((m) => order(m) === order(has)) ? OUTSIDE : null;
}

/**
 * Fails if one of the files that the tests load is an old version of a file in `read`. `file` is the test file, `loaded` gives what is known to be
 * loaded, and `resolve` says where a name in a file leads. With `complete`, there is nothing else, so that only the names matter that could mean a file in `read`.
 */
async function others(read, { file, resolve, loaded, complete }) {
  const seen = (f) => slashed(path.relative(process.cwd(), f));
  const real = (f) => attempt(() => realpathSync(f)) ?? f;
  const about = read.filter((f) => CODE.test(f) && !/\.proof\.\w+$/.test(f) && !/\.d\.\w+$/.test(f)).map((f) => ({ file: real(f), ...packageOf(real(f)) }));
  const under = new Set(about.map((s) => s.file));
  const last = (name) => path.posix.basename(bare(name));
  const matters = new Set(about.flatMap((s) => [last(slashed(s.file)), last(path.dirname(slashed(s.file)))]));
  const owners = new Set(about.map((s) => s.own.name));
  const ours = (f) => path.isAbsolute(f) && CODE.test(f) && !/[\\/]node_modules[\\/]/.test(f) && existsSync(f);
  // Each file with the names by which others ask for it.
  const by = new Map();
  for (const f of [file, ...(loaded?.() ?? [])]) if (ours(f)) by.set(real(f), new Set());
  const packageName = (name) => /^(@[^/]+\/)?[^/]+/.exec(name)?.[0];
  for (const [f] of by) {
    for (const name of new Set(asked(textOf(f)))) {
      if (complete && !(!/^\./.test(name) && (matters.has(last(name)) || owners.has(packageName(name))))) continue;
      for (const to of await resolve(f, name)) {
        if (!to || !ours(to)) continue;
        if (!by.has(real(to))) by.set(real(to), new Set());
        by.get(real(to)).add(name);
      }
    }
  }
  for (const [f, names] of by) {
    if (under.has(f) || f === real(file)) continue;
    const text = textOf(f);
    const mapped = new Map([...sourcesOf(f, text)].map(([from, before]) => [real(from), before]));
    const { dir, own } = packageOf(f);
    const at = slashed(path.relative(dir ?? "/", f));
    for (const s of about) {
      const inside = slashed(path.relative(s.dir ?? "/", s.file));
      const below = stem(inside).split("/").slice(1).join("/") || stem(inside);
      const [from, before] = [mapped.has(s.file), mapped.get(s.file)];
      const current = textOf(s.file);
      // Compiled from this text, whatever the tool made of it.
      if (typeof before === "string" && before.replaceAll("\r\n", "\n") === current.replaceAll("\r\n", "\n")) continue;
      const away = dir === s.dir && !/\.[cm]?tsx?$/.test(f) && at.split("/")[0] !== inside.split("/")[0];
      const build = away && isBuild(own, at, dir);
      const alias = [...names].some((n) => !/^\./.test(n) && (bare(n).split("/").slice(1).join("/") === bare(below) || (packageName(n) === s.own.name && (away || dir !== s.dir))));
      const alike = away && `/${stem(at)}`.endsWith(`/${below}`) && (/\.[cm]?tsx?$/.test(s.file) || alias || build);
      // A source map says what is in the file, so a name that is only the same by chance doesn't matter.
      if (!from && (mapped.size || !(alike || build)) && !alias) continue;
      const ts = require("typescript");
      const one = typeof before === "string" || (from && mapped.size === 1) || (!from && alike);
      const some = exported(ts, s.file, current);
      if (!one) {
        // More than one file is in there. What the file of the same name has is from that one.
        const top = path.join(s.dir ?? "/", inside.split("/")[0]);
        for (const e of [".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs"]) {
          const other = path.join(top, stem(at).split("/").slice(1).join("/") + e);
          if (existsSync(other) && real(other) !== s.file) compiled(ts, other, textOf(other)).forEach((m) => m.names.forEach((_, name) => some.delete(name)));
        }
      }
      const has = typeof before === "string" ? compiled(ts, s.file, before) : [parts(ts, text, f), ...(/\.[cm]?tsx?$/.test(f) ? compiled(ts, f, text) : [])];
      const look = (is) => {
        const all = has.map((h) => different(is, h, { one, some, elsewhere: (name) => mentioned(path.join(s.dir ?? path.dirname(s.file), inside.split("/").length > 1 ? inside.split("/")[0] : ""), name) }));
        return all.includes(null) ? null : (all.find(Boolean) ?? (all.includes(UNSURE) ? UNSURE : undefined));
      };
      const is = compiled(ts, s.file, current);
      let name = look(is);
      if (name !== null && (name !== undefined || from || (alike && build)) && typeof before !== "string") {
        const again = look([...is, ...emitted(ts, s.file)]);
        if (again !== undefined) name = again;
      }
      const maps = "Build it with source maps that have the code in them (`inlineSources` in tsconfig.json)";
      if (name) throw `The contracts are about ${seen(s.file)}, but the tests also load another version of it: ${name === OUTSIDE ? name : `\`${name}\``} isn't the same in ${seen(f)}. Build it again, or let the tests import the file itself. If it was built just now, holdsup can't follow what the build does: ${maps[0].toLowerCase()}${maps.slice(1)}`;
      if (name === UNSURE || (name === undefined && (from || (alike && build)))) throw `The contracts are about ${seen(s.file)}, and holdsup can't tell whether ${seen(f)} is made from ${seen(s.file)} as it is now. ${maps}, or let the tests import the file itself`;
    }
  }
}

/** Whether a file is in a folder that the package is built into: one that `package.json` or tsconfig.json names. */
function isBuild(own, at, dir) {
  const top = (f) => slashed(path.normalize(f)).split("/")[0];
  const all = [];
  const walk = (v) => (typeof v === "string" ? all.push(v) : v && typeof v === "object" && Object.values(v).forEach(walk));
  walk([own.main, own.module, own.browser, own.exports, own.bin]);
  const to = /"outDir"\s*:\s*"([^"]+)"/.exec(textOf(path.join(dir ?? "/", "tsconfig.json")))?.[1];
  return [...all, ...(to ? [`${to}/x`] : [])].map(top).includes(top(at)) || (/^(dist|build|out|lib|es|esm|cjs)$/.test(top(at)) && at.includes("/"));
}

module.exports = { asked, others, textOf };
