// Looks at what a test file loads, for another version of the code that the contracts are about: compiled some time ago, or behind an alias.
"use strict";
const { existsSync, readFileSync, realpathSync } = require("node:fs");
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

/** What a file has outside of its functions: each name with what it stands for, and what has no name by itself. All of it without types, spaces and other things that compilers change. */
function parts(ts, text, name) {
  const file = ts.createSourceFile(name, text, ts.ScriptTarget.Latest, true);
  const K = ts.SyntaxKind;
  const out = new Map();
  // With `require`, what comes from other files has the name of that file before it.
  const others = new Set(["exports"]);
  const variables = file.statements.filter(ts.isVariableStatement).flatMap((s) => [...s.declarationList.declarations]);
  const required = (e) => !!e && ((ts.isCallExpression(e) && ts.isIdentifier(e.expression) && (e.expression.text === "require" || (/^_/.test(e.expression.text) && e.arguments.some(required)))) || (ts.isParenthesizedExpression(e) && required(e.expression)));
  const of = (d) => d.name.getText().replace(/\s+/g, "");
  for (const d of variables) if (required(d.initializer)) others.add(of(d));
  // `import { a as b }` is `a_1.a` with `require`.
  const names = new Map();
  for (const s of file.statements) for (const e of s.importClause?.namedBindings?.elements ?? []) names.set(e.name.text, (e.propertyName ?? e.name).text);
  const shape = (n) => {
    if (ts.isIdentifier(n) && names.has(n.text)) return [K.Identifier, null, names.get(n.text)];
    if (ts.isParenthesizedExpression(n)) return shape(n.expression);
    if (ts.isPropertyAccessExpression(n) && ts.isIdentifier(n.expression) && others.has(n.expression.text)) return [K.Identifier, null, n.name.text];
    // `(0, a_1.f)(x)` calls `f`.
    if (ts.isBinaryExpression(n) && n.operatorToken.kind === K.CommaToken && ts.isNumericLiteral(n.left)) return shape(n.right);
    const kids = [];
    ts.forEachChild(n, (c) => {
      if (![K.ExportKeyword, K.DefaultKeyword, K.EmptyStatement].includes(c.kind)) kids.push(shape(c));
    });
    const which = ts.isVariableDeclarationList(n) ? n.flags & ts.NodeFlags.BlockScoped : ts.isForStatement(n) ? [!!n.initializer, !!n.condition, !!n.incrementor] : (n.operator ?? n.keywordToken);
    return [n.kind, which, kids.length ? undefined : n.text, ...kids];
  };
  const put = (key, n) => out.set(key, JSON.stringify(shape(n)));
  const from = (name) => out.set(`[${path.posix.basename(bare(name))}`, "");
  for (const s of file.statements) {
    if (s.moduleSpecifier) from(s.moduleSpecifier.text);
    for (const [, , name] of ts.isVariableStatement(s) || ts.isExpressionStatement(s) ? s.getText().matchAll(/\brequire\((["'])([^"']+)\1\)/g) : []) from(name);
    // Under which name others get what, in each of the ways to say it.
    const gives = (name, own) => out.set(`[${name} is`, own);
    if (ts.isExportDeclaration(s)) for (const e of s.exportClause?.elements ?? []) gives(e.name.text, (e.propertyName ?? e.name).text);
    if (s.modifiers?.some((m) => m.kind === K.ExportKeyword)) for (const d of s.declarationList?.declarations ?? [s]) if (d.name?.text) gives(s.modifiers.some((m) => m.kind === K.DefaultKeyword) ? "default" : d.name.text, d.name.text);
    for (const [, name, own] of ts.isExpressionStatement(s) ? [...s.getText().matchAll(/\bexports, "(\w+)", \{ enumerable: true, get: function \(\) \{ return (?:\w+\.)?(\w+); \} \}/g), ...s.getText().matchAll(/(?<=^__export\([^]*)(\w+): \(\) => (?:\w+\.)?(\w+)/g)] : []) gives(name, own);
    if (ts.isImportDeclaration(s) || ts.isExportDeclaration(s) || ts.isEmptyStatement(s) || (ts.isExpressionStatement(s) && ts.isStringLiteral(s.expression))) continue;
    if (ts.isVariableStatement(s)) {
      for (const d of s.declarationList.declarations) if (!required(d.initializer) && !/^__/.test(of(d))) d.initializer ? put(of(d), d.initializer) : out.set(of(d), "");
    } else if (ts.isFunctionDeclaration(s) || ts.isClassDeclaration(s)) put(s.name?.text ?? "default", s);
    else if (ts.isExportAssignment(s)) put("default", s.expression);
    else {
      let e = ts.isExpressionStatement(s) && s.expression;
      // What compilers write around the code.
      if (e && /^(Object\.defineProperty\(exports, "(__esModule"|\w+", \{ enumerable: true, get)|__export(Star)?\(|module\.exports = __toCommonJS\(|0 && )/.test(e.getText())) continue;
      const names = [];
      while (e && ts.isBinaryExpression(e) && e.operatorToken.kind === K.EqualsToken && /^exports\.\w+$/.test(e.left.getText())) names.push(e.left.name.text), (e = e.right);
      const text = JSON.stringify(shape(s));
      if (!names.length) out.set(text, text);
      // `exports.f = f` says nothing about what `f` is, and neither does `exports.f = void 0`.
      else if (!ts.isIdentifier(e) && !ts.isVoidExpression(e)) for (const n of names) put(n, e), gives(n, n);
      else if (ts.isIdentifier(e)) for (const n of names) gives(n, e.text);
    }
  }
  return out;
}

/** The same for the text of a source file, once for each way in which a compiler can write new syntax for an old runtime. */
function compiled(ts, file, text) {
  const config = ts.findConfigFile(path.dirname(file), ts.sys.fileExists);
  const own = config ? ts.convertCompilerOptionsFromJson(ts.readConfigFile(config, ts.sys.readFile).config?.compilerOptions, path.dirname(config)).options : {};
  const T = ts.ScriptTarget;
  // Not the real name: TypeScript 6 stops with an error of its own if a file imports one with its own name.
  const fileName = `holdsup code${CODE.exec(file)[0]}`;
  const base = { ...own, moduleResolution: undefined, sourceMap: false, inlineSourceMap: false, declaration: false, declarationMap: false, composite: false, isolatedDeclarations: false, noEmitHelpers: true };
  const by = [own.target, T.ESNext, T.ES2022, T.ES2020, T.ES2019, T.ES2017, T.ES2015].flatMap((target) => [ts.ModuleKind.ESNext, ts.ModuleKind.CommonJS].map((module) => ts.transpileModule(text, { fileName, compilerOptions: { ...base, module, target } }).outputText));
  // Many tools use esbuild, which writes some things in another way. It came with tsx.
  const esbuild = attempt(() => createRequire(require.resolve("tsx"))("esbuild"));
  for (const target of ["esnext", "es2022", "es2020", "es2019", "es2017"]) {
    for (const minifySyntax of [false, true]) by.push(attempt(() => esbuild.transformSync(text, { loader: CODE.exec(file)[0].replace(/^\.[cm]?/, ""), format: "esm", target, minifySyntax, tsconfigRaw: { compilerOptions: { useDefineForClassFields: own.useDefineForClassFields } } }).code));
  }
  return [...new Set(by)].filter((t) => t !== undefined).map((t) => parts(ts, t, "a.js"));
}

/** The names by which a file gives something of its own to others. */
function exported(ts, file, text) {
  const out = new Set();
  for (const s of ts.createSourceFile(file, text, ts.ScriptTarget.Latest).statements) {
    if (ts.isExportDeclaration(s) && !s.moduleSpecifier && s.exportClause) s.exportClause.elements.forEach((e) => out.add((e.propertyName ?? e.name).text));
    if (!s.modifiers?.some((m) => m.kind === ts.SyntaxKind.ExportKeyword)) continue;
    for (const d of s.declarationList?.declarations ?? [s]) if (d.name?.text) out.add(d.name.text);
  }
  return out;
}

/** The first name in `is` that is something else in `has`, `null` if there is none, and nothing if they have no name in common. Without `some`, all of it has to be there. */
function different(is, has, some) {
  let shared = is.every((m) => [...m.keys()].every((k) => k.startsWith("[")));
  let wrong = null;
  for (const name of new Set(is.flatMap((m) => [...m.keys()]))) {
    if (some && !some.has(name)) continue;
    const said = has.map((m) => m.get(name)).filter((x) => x !== undefined);
    if (said.length && !name.startsWith("[")) shared = true;
    if (said.length ? !is.some((m) => said.includes(m.get(name))) : !some && is.every((m) => m.has(name))) wrong ??= name;
  }
  return shared ? wrong : undefined;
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
      let some;
      if (!one) {
        // More than one file is in there. What the file of the same name has is from that one.
        some = exported(ts, s.file, current);
        const top = path.join(s.dir ?? "/", inside.split("/")[0]);
        for (const e of [".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs"]) {
          const other = path.join(top, stem(at).split("/").slice(1).join("/") + e);
          if (existsSync(other) && real(other) !== s.file) compiled(ts, other, textOf(other)).forEach((m) => m.forEach((_, name) => some.delete(name)));
        }
      }
      const has = typeof before === "string" ? compiled(ts, s.file, before) : [parts(ts, text, f), ...(/\.[cm]?tsx?$/.test(f) ? compiled(ts, f, text) : [])];
      const name = different(compiled(ts, s.file, current), has, some);
      const again = "or let the tests import the file itself";
      if (name) throw `The contracts are about ${seen(s.file)}, but the tests also load another version of it: ${name.startsWith("[") ? "what runs outside of its functions" : `\`${name}\``} isn't the same in ${seen(f)}. Build it again, ${again}`;
      if (name === undefined && (from || (alike && build))) throw `The contracts are about ${seen(s.file)}, and holdsup can't tell whether ${seen(f)} is made from ${seen(s.file)} as it is now. Build it with source maps that have the code in them (\`inlineSources\` in tsconfig.json), ${again}`;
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
