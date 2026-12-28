// Finds the contracts in proof files and writes a VIR module for them.

import ts from "typescript";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import { isBuiltin } from "node:module";
import { dirname, isAbsolute, relative, resolve, sep } from "node:path";
import { existsSync, realpathSync } from "node:fs";
import { bug, spotOf, GENERIC, Lowerer, ambient, isCommonJs } from "./lower.js";
import { isImport, isRequire, isWritten, Modules, WRITES } from "./modules.js";
import { nameOf } from "./names.js";
import { searcher } from "./search.js";
import { UTF16 } from "./texts.js";
import { BOOL, F64, INT, Refuse, TEXT, fromTs, isType, only, option, parts, sameType, show, toVir, union } from "./types.js";

const LIBRARY = fileURLToPath(new URL("../index.d.ts", import.meta.url));
const SAFE = Number.MAX_SAFE_INTEGER + 1;

/** A contract that is written wrongly. */
class Mistake extends Error {
  constructor(node, message) {
    super(message);
    this.node = node;
  }
}

const modern = { target: ts.ScriptTarget.ES2023, module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler };

/** The endings that tools try for `./a`, in their order. TypeScript has another one. */
const VITE = [".mjs", ".js", ".mts", ".ts", ".jsx", ".tsx"];
const TRIED = { Vite: VITE, Vitest: VITE, Jest: [".js", ".mjs", ".cjs", ".jsx", ".ts", ".mts", ".cts", ".tsx"], esbuild: [".tsx", ".ts", ".jsx", ".js"] };
/** What React Native puts before the ending of a file that is only for some devices. */
const PLATFORMS = ["native", "ios", "android", "web"];

/** What the tsconfig files of a project say. */
class Configs {
  constructor() {
    this.all = new Map();
  }

  /** The settings of one file, the files that it includes, and the configs that it refers to. */
  read(file) {
    if (!this.all.has(file)) {
      const read = ts.readConfigFile(file, ts.sys.readFile);
      const { options = {}, fileNames = [], projectReferences = [] } = read.error ? {} : ts.parseJsonConfigFileContent(read.config, ts.sys, dirname(file));
      this.all.set(file, { options, files: new Set(fileNames.map((f) => resolve(f))), others: projectReferences.map((r) => resolve(ts.resolveProjectReferencePath(r))) });
    }
    return this.all.get(file);
  }

  /** This config and those that it refers to, however indirectly. */
  tree(file) {
    const seen = new Set([file]);
    for (const f of seen) for (const g of this.read(f).others) if (existsSync(g)) seen.add(g);
    return [...seen];
  }

  /** The config for a run. One that has no files of its own, only `references`, leaves it to the one that has the proof files, or else their folders. */
  main(root, proofs) {
    const file = ts.findConfigFile(root, ts.sys.fileExists);
    if (!file || this.read(file).files.size) return file;
    const has = (test) => this.tree(file).find((c) => [...this.read(c).files].some(test));
    const folders = new Set(proofs.map((f) => dirname(f)));
    return has((f) => proofs.includes(f)) ?? has((f) => folders.has(dirname(f))) ?? file;
  }

  /** Every config that a tool may look at for a file. Some take the nearest `tsconfig.json`, whatever it includes. */
  about(file) {
    const near = ts.findConfigFile(dirname(file), ts.sys.fileExists);
    return near ? [near, ...this.of(file)] : [];
  }

  /** The config that makes tsc turn a loop over a text into one over its UTF-16 units, if there is one for this file. Before TypeScript 6, that is what it does without a `target`. */
  old(file) {
    return this.about(file).find((c) => {
      const { target, downlevelIteration } = this.read(c).options;
      const at = target === undefined && ts.findConfigFile(dirname(c), ts.sys.fileExists, "node_modules/typescript/package.json");
      return !downlevelIteration && (at ? parseInt(ts.readConfigFile(at, ts.sys.readFile).config?.version) < 6 : target < ts.ScriptTarget.ES2015);
    });
  }

  /** The configs that a file is built with: those that include it, starting from the nearest `tsconfig.json`. */
  of(file) {
    const near = ts.findConfigFile(dirname(file), ts.sys.fileExists);
    if (!near) return [];
    const by = this.tree(near).filter((c) => this.read(c).files.has(resolve(file)));
    return by.length ? by : [near];
  }
}

function options(file, configs) {
  const own = file ? configs.read(file).options : {};
  return {
    ...(file ? {} : modern),
    ...own,
    // The translation depends on exact types, whatever the project itself asks for.
    strict: true,
    strictNullChecks: true,
    noImplicitAny: true,
    allowJs: true,
    checkJs: true,
    allowImportingTsExtensions: true,
    noEmit: true,
    noCheck: false,
    skipLibCheck: true,
    composite: false,
    incremental: false,
    noUnusedLocals: false,
    noUnusedParameters: false,
    ignoreDeprecations: "6.0",
  };
}

/** The JavaScript file next to a `.d.ts` file. Only that one runs, and nothing makes the two agree, so the other is not read at all. */
function beside(module) {
  const [, name, m] = /^(.*)\.d\.([cm]?)ts$/.exec(module.resolvedFileName) ?? [];
  if (!name || module.isExternalLibraryImport || !existsSync(`${name}.${m}js`)) return module;
  return { ...module, resolvedFileName: `${name}.${m}js`, extension: `.${m}js`, resolvedUsingTsExtension: false };
}

/**
 * Reads the proof files. Where the stack runs out, all of it is read once more, with a new checker and without that place.
 * ponytail: this takes the whole time again for each such place. Reading one contract at a time would do, if there ever are many.
 */
export function translate(root, files, lost = new Map()) {
  try {
    return readAll(root, files, lost);
  } catch (e) {
    const [at, why] = e?.lost ?? [];
    if (!at || lost.has(at)) throw e;
    lost.set(at, why);
  }
  return translate(root, files, lost);
}

function readAll(root, files, lost) {
  const configs = new Configs();
  const config = configs.main(root, files);
  const opts = options(config, configs);
  const host = ts.createCompilerHost(opts);
  const cache = ts.createModuleResolutionCache(root, (f) => f, opts);
  host.getCurrentDirectory = () => root;
  const find = (n, from, o, redirect) => {
    const found = ts.resolveModuleName(n, from, o, host, cache, redirect);
    return { ...found, resolvedModule: found.resolvedModule && beside(found.resolvedModule) };
  };
  host.resolveModuleNameLiterals = (names, from, redirect, o) =>
    names.map((n) => {
      // The proof always means the library that belongs to this checker.
      if (n.text === "holdsup") return { resolvedModule: { resolvedFileName: LIBRARY, extension: ".d.ts", isExternalLibraryImport: true } };
      return find(n.text, from, o, redirect);
    });
  // Read once, so that both programs below see the same text.
  const load = host.getSourceFile.bind(host);
  const loaded = new Map();
  const how = new Map();
  host.getSourceFile = (f, ...o) => (loaded.has(f) || loaded.set(f, load(f, ...o)), how.set(f, o[0]), loaded.get(f));
  let program = ts.createProgram(files, opts, host);
  const name = (f) => relative(root, f).split(sep).join("/");
  const lowerer = () => {
    const lw = new Lowerer(program, root, name);
    lw.lost = lost;
    lw.modules = new Modules(program, (from, n) => find(n, from, opts).resolvedModule?.resolvedFileName, (f) => [opts, ...configs.about(f).map((c) => configs.read(c).options)]);
    return lw;
  };
  const first = new Reader(lowerer(), program, new Set());
  const edits = first.edits(files);
  if (edits.size) {
    for (const [f, changes] of edits) loaded.set(f, ts.createSourceFile(f, edited(program.getSourceFile(f).text, changes), how.get(f), true));
    program = ts.createProgram(files, opts, host, program);
  }
  const lw = lowerer();
  // Nobody builds the proof files.
  const old = new Map();
  lw.old = (f) => (old.has(f) || old.set(f, /\.proof\.[cm]?[jt]sx?$/.test(f) ? undefined : configs.old(f)), old.get(f) && name(old.get(f)));
  // A package can have a tsconfig of its own, by which the same import leads somewhere else when the package is built.
  lw.elsewhere = (from, specifier, to) => {
    for (const near of configs.of(from)) {
      if (near === config) continue;
      const other = plain(specifier, from, { ...modern, ...configs.read(near).options });
      if (other && other !== to) return `\`${specifier}\` leads to ${name(to)} by the settings of this run, but to ${name(other)} by ${name(near)}. Run holdsup in that folder`;
    }
  };
  const plain = (specifier, from, o) => {
    const found = ts.resolveModuleName(specifier, from, { ...o, allowJs: true }, host).resolvedModule;
    return found && beside(found).resolvedFileName;
  };
  /** The files that a name can mean by a package.json, for tools that ask for something else than TypeScript, and which tools. */
  const meant = (from, specifier, to) => {
    const out = new Map();
    const say = (file, who) => file && file !== to && !out.has(file) && out.set(file, who);
    const load = (n, at, conditions, mode) => ts.resolveModuleName(n, at, { ...opts, module: modern.module, moduleResolution: modern.moduleResolution, customConditions: conditions, noDtsResolution: true, allowJs: true, resolveJsonModule: true, paths: undefined, baseUrl: undefined, rootDir: undefined, outDir: undefined, declarationDir: undefined, moduleSuffixes: undefined }, host, undefined, undefined, mode).resolvedModule?.resolvedFileName;
    const packages = new Map();
    for (const f of [to, from]) {
      let at = f;
      do at = ts.findConfigFile(dirname(at === f ? at : dirname(at)), ts.sys.fileExists, "package.json");
      while (at && !read(at).name && dirname(at) !== dirname(dirname(at)) && packages.set(at, read(at)));
      if (at) packages.set(at, read(at));
    }
    const code = `\`${specifier}\``;
    if (!/^[./]/.test(specifier)) {
      // Every way through the conditions, so that no tool has to be known here.
      const ways = [[]];
      const walk = (v, way) => {
        if (v && typeof v === "object") for (const [k, w] of Object.entries(v)) /^[.#\d]/.test(k) || k === "default" || /^types(@|$)/.test(k) ? walk(w, way) : (ways.push([k], [...way, k]), walk(w, [...way, k]));
      };
      for (const json of packages.values()) walk([json.exports, json.imports], []);
      const modes = /\.m[jt]s$/.test(from) || (!/\.c[jt]s$/.test(from) && [...packages].find(([f]) => !relative(dirname(f), from).startsWith(".."))?.[1].type === "module") ? [ts.ModuleKind.ESNext] : [ts.ModuleKind.ESNext, ts.ModuleKind.CommonJS];
      for (const mode of modes) for (const way of new Map(ways.map((w) => [w.join(), w])).values()) {
        const said = way.filter((c) => c !== "import" && c !== "require").map((c) => `\`${c}\``);
        say(load(specifier, from, way.filter((c) => c !== "import" && c !== "require"), mode), said.length ? `tools with the condition${said.length > 1 ? "s" : ""} ${said.join(" and ")} load` : mode === modes[0] ? "everything but TypeScript loads" : `a tool loads that makes ${code} a \`require\``);
      }
    }
    // A folder or a package without `exports` says it in fields, and each tool has its own order for them.
    const own = resolve(dirname(from), specifier, "package.json");
    const [main] = /^[./]/.test(specifier) ? [existsSync(own) && own] : [...packages].filter(([, json]) => json.name === specifier && !json.exports).map(([f]) => f);
    for (const field of main ? ["main", "module", "browser", "react-native", "jsnext:main", "source"] : []) {
      const at = read(main)[field];
      if (typeof at === "string") say(load(at.replace(/^(?!\.)/, "./"), main), `tools that read \`${field}\` in ${name(main)} load`);
    }
    // `{ "./a.js": "./b.js" }`, which also changes what a relative path means. The names can be those of the compiled files.
    const bare = (f) => f.replace(/\.[cm]?[jt]sx?$/, "").replace(/[\\/]index$/, "");
    const below = (f) => bare(f).split(sep).slice(1).join("/");
    for (const [f, json] of packages) for (const field of ["browser", "react-native"]) for (const [key, value] of typeof json[field] === "object" ? Object.entries(json[field] ?? {}) : []) {
      const [is, was] = [relative(dirname(f), to), relative(dirname(f), resolve(dirname(f), key))];
      if (key !== specifier && bare(is) !== bare(was) && !(below(is) && below(is) === below(was))) continue;
      say(value === false ? "" : (load(value, f) ?? resolve(dirname(f), String(value))), `tools that follow \`${field}\` in ${name(f)} load`);
      if (value === false) out.set("", `tools that follow \`${field}\` in ${name(f)} load`);
    }
    return [...out].map(([f, who]) => `what runs is ${name(to)}, and not ${f ? name(f) : "an empty module"}, which ${who}`);
  };
  const jsons = new Map();
  const read = (f) => (jsons.has(f) || jsons.set(f, Object(ts.readConfigFile(f, ts.sys.readFile).config)), jsons.get(f));
  // Tools that don't agree with TypeScript about which file a name means. What they load is not what was read.
  lw.granted = (from, specifier, to) => {
    const out = [];
    const [, base, ext] = /^(.*)(\.[cm]?[jt]sx?)$/.exec(to) ?? [];
    const first = new Map();
    const written = /\.[cm]?[jt]sx?$/.exec(specifier)?.[0];
    const add = (file, tool) => file !== to && existsSync(file) && first.set(file, [...(first.get(file) ?? []), tool]);
    for (const [tool, all] of base && written !== ext ? Object.entries(TRIED) : []) {
      const before = all.includes(ext) ? all.slice(0, all.indexOf(ext)) : all;
      for (const e of written ? before.filter((e) => e === written) : before) add(base + e, tool);
      // A file with the name of the folder comes before what is in the folder.
      if (!written && /[\\/]index$/.test(base)) for (const e of all) add(dirname(base) + e, tool);
    }
    if (base && !written) {
      for (const b of /[\\/]index$/.test(base) ? [base, dirname(base)] : [base]) for (const p of PLATFORMS) for (const e of TRIED.Jest) add(`${b}.${p}${e}`, "React Native");
    }
    for (const [file, tools] of first) out.push(`what runs is ${name(to)}, and not ${name(file)}, which ${tools.length > 1 ? `${tools.slice(0, -1).join(", ")} and ${tools.at(-1)} load` : `${tools[0]} loads`} first`);
    out.push(...meant(from, specifier, to));
    if (/^[./]/.test(specifier)) return out;
    if (isBuiltin(specifier)) return [...out, `${specifier} in ${name(from)} means ${name(to)}. Plain Node.js would load its own module of that name`];
    const other = plain(specifier, from, { ...opts, paths: undefined, baseUrl: undefined });
    if (other && realpathSync(other) !== realpathSync(to)) out.push(`${specifier} in ${name(from)} means ${name(to)}, as ${name(config)} says. Plain Node.js would load ${name(other)}`);
    return out;
  };
  const reader = new Reader(lw, program, first.overloads);
  const manifest = {};
  for (const f of files) {
    const source = program.getSourceFile(f);
    if (!source) {
      reader.errors.push({ file: name(f), line: 1, message: "the file can't be read" });
      continue;
    }
    if (lost.has(spotOf(source))) {
      reader.error(source, lost.get(spotOf(source)));
      continue;
    }
    const before = reader.contracts.length;
    try {
      const ids = reader.file(source);
      if (ids) manifest[f] = ids;
    } catch (e) {
      reader.contracts.length = before;
      reader.error(source, bug(e, source));
    }
  }
  // A proof file can load others, and what they declare is in none of the results.
  const proofs = new Set(files.map((f) => program.getSourceFile(f)));
  for (const s of program.getSourceFiles()) if (lw.modules.project(s) && !proofs.has(s)) reader.hidden(s, new Set());
  reader.unread();
  reader.grant(root, name);
  return {
    module: { vir: 1, language: "typescript", frontend: "holdsup-typescript 0.1.0", functions: lw.functions, contracts: reader.contracts, refusals: lw.refusals },
    errors: reader.errors,
    // Every file whose text the result depends on.
    sources: [...program.getSourceFiles().filter((f) => !program.isSourceFileDefaultLibrary(f)).map((f) => f.fileName), ...reader.sources],
    setup: { op: "load", manifest: { config: config === ts.findConfigFile(root, ts.sys.fileExists) ? undefined : config, exact: first.exact, files: manifest, read: [...lw.files].map((f) => f.fileName), imports: [...lw.imports.values()], own: first.own, results: reader.results } },
  };
}

/** A type as JSDoc writes it. Nothing for one with names that could mean something else there. */
function typeText(t) {
  switch (t.k) {
    case "option": {
      const of = typeText(t.of);
      return of && `(${of} | ${t.absent})`;
    }
    case "array": {
      const of = typeText(t.of);
      return of && `Array<${of}>`;
    }
    case "union": {
      const all = t.variants.map((v) => typeText(v[1]));
      return all.every(Boolean) ? `(${all.join(" | ")})` : undefined;
    }
    case "enum":
      return t.values.every((v) => /^[\w -]*$/.test(v)) ? `(${show(t)})` : undefined;
    case "record": {
      const fields = t.fields.map(([n, f]) => (f.gone ? [`${n}?`, typeText(f.of)] : [n, typeText(f)]));
      if (fields.some(([n, f]) => !f || !/^\w+\??$/.test(n))) return undefined;
      return t.tuple ? `[${fields.map((f) => f[1]).join(", ")}]` : `{${fields.map((f) => f.join(": ")).join(", ")}}`;
    }
    default:
      return show(t);
  }
}

/** The text with some places changed, given as `[start, end, text]`. Every line keeps its number. */
function edited(text, changes) {
  for (const [start, end, by] of changes.sort((a, b) => b[0] - a[0])) text = text.slice(0, start) + by + text.slice(end);
  return text;
}

/** The pieces of some code, without its layout and comments, so that only a real change shows. */
function tokens(node) {
  const parts = node.getChildren().filter((n) => !ts.isJSDoc(n));
  const all = parts.length ? parts.flatMap(tokens) : [node.getText()].filter(Boolean);
  // The `;` that JavaScript adds itself. The parser knows where.
  const ends = ts.isVariableStatement(node) || ts.isExpressionStatement(node) || ts.isReturnStatement(node) || ts.isThrowStatement(node) || ts.isBreakStatement(node) || ts.isContinueStatement(node);
  return ends && all.at(-1) !== ";" ? [...all, ";"] : all;
}
const code = (node) => tokens(node).reduce((all, t, i, ts) => all + (/^[)\],;.]$/.test(t) || /^[[(.]$/.test(ts[i - 1]) || (t === "(" && /[\w$]$/.test(all)) ? "" : " ") + t);

/** A long text as its fingerprint. The gate only has to see whether it is the same. */
const brief = (text) => (text.length > 5000 ? `sha256 ${createHash("sha256").update(text.replace(/\r\n?/g, "\n")).digest("hex")}` : text);

/** Whether something changes the value that `n` names, or what is in it. */
function changes(n) {
  let e = n;
  while (ts.isPropertyAccessExpression(e.parent) || (ts.isElementAccessExpression(e.parent) && e.parent.expression === e) || ts.isParenthesizedExpression(e.parent) || ts.isAsExpression(e.parent) || ts.isNonNullExpression(e.parent)) e = e.parent;
  const p = e.parent;
  if (isWritten(e)) return true;
  if (!ts.isCallExpression(p)) return false;
  return p.expression === e ? /\.(push|pop|shift|unshift|splice|sort|reverse|fill|copyWithin|set|add|delete|clear)$/.test(e.getText()) : p.arguments[0] === e && WRITES.test(p.expression.getText());
}

const CUT = "nothing in the project replaces a built-in, but only a part of it was searched for that, because it is large";

class Reader {
  constructor(lw, program, overloads) {
    this.lw = lw;
    this.program = program;
    // The functions under contract that had overloads, as `proof file#name`.
    this.overloads = overloads;
    // The functions from CommonJS files, by contract. The runner checks that they are what the file exports.
    this.own = {};
    this.contracts = [];
    // Files that a result depends on although the program here doesn't have them.
    this.sources = new Set();
    // The type of what each function under contract returns, which says how the runner has to write it down.
    this.results = {};
    this.exact = !!program.getCompilerOptions().exactOptionalPropertyTypes;
    // Every rule with its code.
    this.rules = [];
    this.known = {};
    this.errors = [];
    this.ids = new Map();
  }

  error(node, message) {
    this.errors.push({ ...this.lw.place(node), message });
  }

  /** A mention of the library's `contract` that isn't a call or an import. */
  namesContract(id) {
    let p = id.parent;
    // `{ contract }`, and `const { contract: c } = all`
    if (ts.isShorthandPropertyAssignment(p)) return this.isLibrary(this.program.getTypeChecker().getShorthandAssignmentValueSymbol(p));
    if (ts.isBindingElement(p) && ts.isObjectBindingPattern(p.parent)) return id === (p.propertyName ?? p.name) && this.isLibrary(this.program.getTypeChecker().getTypeAtLocation(p.parent).getProperty(id.text));
    if (ts.isPropertyAccessExpression(p) && p.name === id) p = p.parent;
    return !ts.isCallExpression(p) && !ts.isImportSpecifier(p) && !ts.isExportSpecifier(p) && this.isLibraryContract(id);
  }

  isContract(call) {
    if (!ts.isCallExpression(call)) return false;
    let id = call.expression;
    if (ts.isPropertyAccessExpression(id)) id = id.name;
    return ts.isIdentifier(id) && this.isLibraryContract(id);
  }

  isLibrary(symbol) {
    if (symbol && symbol.flags & ts.SymbolFlags.Alias) symbol = this.program.getTypeChecker().getAliasedSymbol(symbol);
    const decl = symbol?.valueDeclaration;
    return !!decl && ts.isFunctionDeclaration(decl) && decl.name?.text === "contract" && decl.getSourceFile().fileName === LIBRARY;
  }

  isLibraryContract(id) {
    const { decl } = this.lw.declaration(id);
    return !!decl && ts.isFunctionDeclaration(decl) && decl.name?.text === "contract" && decl.getSourceFile().fileName === LIBRARY;
  }

  /** The calls of `contract` that count: those at the top level. */
  calls(source) {
    return source.statements.filter((s) => ts.isExpressionStatement(s) && this.isContract(s.expression)).map((s) => s.expression);
  }

  /**
   * Changes that make TypeScript check a function under contract as it runs. They only touch what JavaScript ignores.
   * Overloads go, because `contract` would get the types of one of them, whichever function runs. Parameters in JavaScript that have
   * no type get the one of their range, which TypeScript then checks the function with, like any other.
   */
  edits(files) {
    const out = new Map();
    const add = (node, start, end, text) => {
      const file = node.getSourceFile().fileName;
      const all = out.get(file) ?? out.set(file, new Map()).get(file);
      // Two contracts that give one parameter different types cancel each other out.
      const old = all.get(start);
      all.set(start, old && old[2] !== text ? [start, start, ""] : [start, end, text]);
    };
    for (const source of files.map((f) => this.program.getSourceFile(f)).filter(Boolean)) {
      for (const call of this.calls(source)) {
        const id = this.id(call);
        const fn = call.arguments[0];
        if (!fn || !ts.isIdentifier(fn)) continue;
        const { decl, decls } = this.lw.declaration(fn);
        if (!decl) continue;
        if (isCommonJs(decl.getSourceFile()) && decl.name && ts.isIdentifier(decl.name)) {
          this.own[id] = { file: decl.getSourceFile().fileName, name: decl.name.text, text: (ts.isVariableDeclaration(decl) && decl.initializer ? ts.skipParentheses(decl.initializer) : decl).getText() };
        }
        if (decls.length > 1) this.overloads.add(`${source.fileName}#${fn.text}`);
        for (const d of decls) if (d !== decl) add(d, d.getStart(), d.end, d.getText().replace(/\S/g, " "));
        const own = ts.isVariableDeclaration(decl) && decl.initializer ? ts.skipParentheses(decl.initializer) : decl;
        if (!ts.isSourceFileJS(own.getSourceFile()) || !ts.isFunctionLike(own)) continue;
        this.types(call).forEach((t, i) => {
          const p = own.parameters[i];
          const text = t && typeText(t);
          if (!text || !p || p.initializer || p.dotDotDotToken || ts.getJSDocType(p)) return;
          const typed = `/** @type {${text}} */ ${p.getText()}`;
          // In `x => x`, the comment would be about the function.
          add(p, p.getStart(), p.end, own.getStart() === p.getStart() ? `(${typed})` : typed);
        });
      }
    }
    return new Map([...out].map(([f, all]) => [f, [...all.values()]]));
  }

  /** The types of a contract's inputs, or nothing if it is written wrongly, which is reported later. */
  types(call) {
    if (this.lw.lost.has(spotOf(call))) return [];
    try {
      return [...this.fields(this.fields(call.arguments[1]).get("inputs")).values()].map((d) => this.domain(d).t);
    } catch (e) {
      bug(e, call);
      return [];
    }
  }

  /** Reports every way to a contract that would not be read, or only when the file runs. */
  hidden(source, top) {
    const visit = (n) => {
      if ((isRequire(n) || isImport(n)) && n.arguments[0]?.text === "holdsup") {
        this.error(n, `instead of \`${isRequire(n) ? "require" : "import"}("holdsup")\`, write \`import { contract } from "holdsup"\`. A proof file in JavaScript can have that too`);
      } else if (this.isContract(n) && !top.has(n)) this.error(n, `\`contract\` must be called at the top level of ${top.size ? "the" : "a proof"} file`);
      else if (ts.isIdentifier(n) && this.namesContract(n) && !/^require\(/.test(n.parent.parent.parent?.initializer?.getText())) this.error(n, "`contract` can only be called, not passed on or given another name");
      ts.forEachChild(n, visit);
    };
    visit(source);
  }

  /** The ids of the file's contracts, in the order in which they are declared when it runs. */
  file(source) {
    const syntax = this.program.getSyntacticDiagnostics(source);
    for (const d of syntax) this.errors.push(this.diagnostic(d));
    if (syntax.length) return [];
    const top = new Set(this.calls(source));
    if (!top.size) this.error(source, "this file has no contract at its top level, so there is nothing to check");
    this.hidden(source, top);
    const wrong = this.program.getSemanticDiagnostics(source).filter((d) => d.category === ts.DiagnosticCategory.Error);
    // With two imports of one name, no contract says for sure what it is about.
    const twice = wrong.filter((d) => d.code === 2300);
    if (twice.length) {
      this.errors.push(...twice.map((d) => this.diagnostic(d)));
      return undefined;
    }
    const ids = [];
    for (const call of top) {
      const inside = wrong.filter((d) => d.start >= call.getStart() && d.start < call.getEnd());
      const id = this.id(call);
      ids.push(id);
      if (inside.length) {
        const [first, ...rest] = inside.map((d) => this.diagnostic(d));
        const hint = this.hint(call.arguments[0]);
        this.errors.push(...(hint ? [{ ...first, message: `${first.message.replace(/\.$/, "")}. ${hint}` }] : [first, ...rest]));
        continue;
      }
      try {
        if (this.lw.lost.has(spotOf(call))) throw new Mistake(call, this.lw.lost.get(spotOf(call)));
        this.contracts.push(this.contract(call, id));
      } catch (e) {
        this.error(e.node ?? call, e instanceof Mistake || e instanceof Refuse ? e.message : bug(e, call));
      }
    }
    // An import that fails leaves every type in the file unknown.
    for (const d of wrong) if (![...top].some((c) => d.start >= c.getStart() && d.start < c.getEnd())) this.errors.push(this.diagnostic(d));
    return ids;
  }

  /** What to do when a contract doesn't fit a function with overloads, or a generic one. */
  hint(fn) {
    const decl = fn && ts.isIdentifier(fn) && this.lw.declaration(fn).decl;
    if (decl?.typeParameters || decl?.initializer?.typeParameters) return GENERIC;
    if (!this.hadOverloads(fn)) return "";
    const text = this.program.getTypeChecker().signatureToString(this.program.getTypeChecker().getSignatureFromDeclaration(decl));
    return `\`${fn.text}\` has overloads, and a contract is about the function that runs, which is \`${fn.text}${text}\`. To use one of the overloads, write a small function that calls it, such as \`const mine = (a: number): number => ${fn.text}(a)\`, and a contract for that`;
  }

  hadOverloads(fn) {
    return !!fn && ts.isIdentifier(fn) && this.overloads.has(`${fn.getSourceFile().fileName}#${fn.text}`);
  }

  diagnostic(d) {
    const line = d.file.getLineAndCharacterOfPosition(d.start).line + 1;
    return { file: this.lw.relative(d.file.fileName), line, message: ts.flattenDiagnosticMessageText(d.messageText, " ") };
  }

  id(call) {
    const { file } = this.lw.place(call);
    const fn = call.arguments[0];
    const base = `${file}#${fn && ts.isIdentifier(fn) ? fn.text : "function"}`;
    const n = (this.ids.get(base) ?? 0) + 1;
    this.ids.set(base, n);
    return n === 1 ? base : `${base}.${n}`;
  }

  contract(call, id) {
    const [fn, spec] = call.arguments;
    if (!fn || !ts.isIdentifier(fn)) throw new Mistake(fn ?? call, "the first argument must be the name of a function, so import it by its name: `import { f } from \"./file\"`");
    if (!spec || !ts.isObjectLiteralExpression(spec)) throw new Mistake(spec ?? call, "write the contract in place, as `{ inputs, ensures }`");
    const parts = this.fields(spec);
    for (const k of parts.keys()) {
      if (!["inputs", "requires", "ensures", "mayThrow", "unroll", "timeout"].includes(k)) throw new Mistake(parts.get(k), `\`${k}\` is not part of a contract`);
    }
    if (!parts.has("inputs") || !parts.has("ensures")) throw new Mistake(spec, "a contract needs `inputs` and `ensures`");
    const inputs = [...this.fields(parts.get("inputs"))].map(([n, d]) => [n, this.domain(d)]);
    const rules = [];
    const types = inputs.map(([n, d]) => [n, d.t]);
    const { name, result } = this.target(id, fn, types, parts.get("inputs"));
    this.results[id] = result;
    const rule = (label, n, node, withResult) => {
      const f = `${id}$${label}$${n}`;
      if (withResult && !result) this.lw.refusals.push({ function: f, ...this.lw.place(node), reason: "the function itself can't be checked" });
      else this.lw.rule(f, node, types, withResult ? result : undefined);
      const text = (ts.isArrowFunction(node) && !ts.isBlock(node.body) ? node.body : node).getText().replace(/\s+/g, " ");
      rules.push(f);
      const out = { name: n, function: f, text };
      this.rules.push([out, node]);
      return out;
    };
    const group = (label, withResult) => (parts.has(label) ? [...this.fields(parts.get(label))].map(([n, node]) => rule(label, n, node, withResult)) : []);
    const longest = Math.max(0, ...inputs.map(([, d]) => d.longest ?? 0));
    const whole = (key, by, otherwise) => {
      if (!parts.has(key)) return otherwise;
      const x = this.constant(parts.get(key));
      if (typeof x !== "number" || !(x > 0)) throw new Mistake(parts.get(key), `\`${key}\` must be a positive number`);
      return Math.ceil(x * by);
    };
    const at = this.lw.place(call);
    const ensures = group("ensures", true);
    if (!ensures.length && !parts.has("mayThrow")) throw new Mistake(parts.get("ensures"), "`ensures` is empty, so there is nothing to promise");
    return {
      id,
      function: name,
      label: fn.text,
      target: this.declared(fn),
      ...at,
      inputs: inputs.map(([n, d]) => [n, d.vir]),
      ...this.borrowed(parts.get("inputs")),
      requires: group("requires", false),
      ensures,
      may_fail: parts.has("mayThrow") ? rule("mayThrow", "mayThrow", parts.get("mayThrow"), false) : null,
      unroll: whole("unroll", 1, Math.max(16, longest)),
      timeout_ms: whole("timeout", 1000, 10000),
    };
  }

  /** The function by its own name and file. The proof may have imported something else under a familiar name. */
  declared(fn) {
    let symbol = this.lw.checker.getSymbolAtLocation(fn);
    if (symbol && symbol.flags & ts.SymbolFlags.Alias) symbol = this.lw.checker.getAliasedSymbol(symbol);
    const d = symbol?.getDeclarations()?.[0];
    return d ? `${this.lw.place(d).file}#${symbol.name}` : fn.text;
  }

  /** The VIR function to check. It takes the contract's inputs, which can have narrower types than the real parameters. */
  target(id, fn, types, inputsNode) {
    const lw = this.lw;
    try {
      const decl = lw.about(id, () => lw.target(fn, true));
      const entry = lw.function(decl, fn.text, types.map((t) => t[1]));
      const params = entry.params;
      const names = decl.parameters.map((p) => (ts.isIdentifier(p.name) ? p.name.text : undefined));
      const wrong = types.findIndex(([n], i) => i >= names.length || (names[i] !== undefined && names[i] !== n));
      if (wrong >= 0) {
        const overloaded = this.hadOverloads(fn) && ` \`${fn.text}\` has overloads, and these are the names in the function that runs.`;
        const instead = wrong < names.length ? ` Write \`${names[wrong]}\` instead of \`${types[wrong][0]}\`` : ` There is no parameter for \`${types[wrong][0]}\``;
        throw new Mistake(inputsNode, `\`inputs\` must follow the function's parameters: ${names.map((n) => n ?? "(any name)").join(", ")}.${overloaded || ""}${instead}`);
      }
      if (entry.captures.length) throw new Refuse(fn, "this function depends on another one that has not ended yet");
      const missing = decl.parameters.slice(types.length).findIndex((p, i) => !lw.checker.isOptionalParameter(p) && !parts(params[types.length + i].t).undefined);
      if (missing >= 0) throw new Mistake(inputsNode, `there is no range for \`${names[types.length + missing] ?? "a parameter"}\``);
      if (params.length === types.length && params.every((p, i) => sameType(p.t, types[i][1]))) return { name: entry.name, result: entry.result };
      const name = `${id}$call`;
      const args = lw.coerceAll(types, params, inputsNode);
      lw.functions.push({ name, ...lw.place(decl), params: types.map(([n, t]) => [n, toVir(t)]), result: toVir(entry.result), body: [{ return: { call: entry.name, args }, line: lw.place(decl).line }] });
      return { name, result: entry.result };
    } catch (e) {
      const name = `${id}$call`;
      lw.refuse(name, e, fn);
      return { name, result: this.promised(fn) };
    }
  }

  /** Lists what a contract takes for granted about the project: what was noted for any function that it reaches, and the built-ins that something else can replace. */
  grant(root, name) {
    const functions = new Map(this.lw.functions.map((f) => [f.name, f.body]));
    const files = new Map(this.lw.functions.map((f) => [f.name, f.file]));
    const texts = new Map(this.program.getSourceFiles().map((f) => [name(f.fileName), f.text]));
    const folder = (c) => dirname(resolve(root, c.file));
    const search = searcher([...new Set(this.contracts.map(folder))], this.program.getSourceFiles().map((f) => f.fileName), [...this.lw.notes.values()].flatMap((n) => [...n.builtins]));
    const calls = (e) => (typeof e !== "object" || e === null ? [] : [...(typeof e.call === "string" ? [e.call] : []), ...Object.values(e).flatMap(calls)]);
    const about = (c) => {
      const reached = new Set([c.id, c.function, ...[...c.requires, ...c.ensures, c.may_fail].filter(Boolean).map((r) => r.function)]);
      for (const f of reached) for (const g of calls(functions.get(f))) reached.add(g);
      const noted = (kind) => new Set([...reached].flatMap((f) => [...(this.lw.notes.get(f)?.[kind] ?? [])]).sort());
      const all = noted("said");
      const builtins = [...noted("builtins")];
      // A file can work out a value with such a loop while it loads.
      for (const by of new Set([...reached].flatMap((f) => (files.has(f) ? [this.lw.old(resolve(root, files.get(f)))] : [])))) if (by) all.add(`the code does what it says, although ${by} makes tsc turn it into ES5`);
      const looked = noted("looked");
      /** Whether the proof uses this built-in, or can find it in the prototype where something is missing. */
      const uses = (full) => {
        const [, of, n] = /^(Array|Object|String)\.prototype\.(.*)$/.exec(full) ?? [];
        if (/^\d+$/.test(n)) return looked.has("#") || looked.has("*");
        if (of === "Object") return looked.has(n) || looked.has("*");
        // Methods that make an array ask it for this.
        if (full === "Array.prototype.constructor" || full === "Array[Symbol.species]") return builtins.some((b) => /^Array\.prototype\.(concat|filter|map|slice|splice)$/.test(b));
        if (/\.prototype\[Symbol\.isConcatSpreadable\]$/.test(full)) return builtins.includes("Array.prototype.concat");
        // A text has no such method of its own, so the one of all objects would count.
        full = full.replace(/^Object(?=\.prototype\[Symbol\.(replace|split)\]$)/, "String");
        return builtins.some((b) => b === full || (b.startsWith(`${full}.`) && !b.startsWith(`${full}.prototype`)));
      };
      const read = [c.file, ...[...reached].map((f) => files.get(f))].map((f) => texts.get(f) ?? "");
      // From the file with the contract, because the command can run anywhere.
      const { found, cut } = search(folder(c));
      const parts = new Set(builtins.flatMap((b) => b.split(/[.[\]]+/)));
      for (const { what, full, sure, file, line } of found.values()) {
        const at = `${name(file)}:${line}`;
        if (sure && uses(full)) {
          this.sources.add(file);
          if (this.lw.refusals.some((r) => r.function === c.function)) continue;
          c.function = `${c.id}$replaced`;
          const code = full.replace(/\.(\d+)$/, "[$1]");
          this.lw.refusals.push({ function: c.function, file: name(file), line, reason: `this replaces the built-in \`${code}\`, which the proof uses, so in the real program it may do something else. Remove the replacement if Node.js has it anyway, or only make it where it is missing, as in \`if (!${code}) ...\`` });
        } else if (what === undefined) all.add(`the built-ins are those of Node.js, although ${at} can replace some`);
        else if (parts.has(what) || read.some((t) => new RegExp(`(?<![\\w$])${what.replace(/[^\w]/g, "\\$&")}(?![\\w$])`).test(t))) all.add(`the built-in \`${what}\` is the one of Node.js, although ${at} can replace it`);
      }
      if (builtins.length) all.add(`nobody replaces the built-ins of JavaScript: ${builtins.map((b) => (b.endsWith("[Symbol.iterator]") ? `${b} and the \`next\` of what it makes` : b)).join(", ")}`);
      const by = new Map();
      for (const [file, n] of [...noted("kept")].map((k) => k.split("\0"))) by.set(file, [...(by.get(file) ?? []), n]);
      if (by.size) all.add(`nobody changes these while the program runs: ${[...by].map(([file, names]) => `${names.join(", ")} (${file})`).join(", ")}`);
      if (cut) all.add(CUT);
      // All of this is about the code and not about the contract, so a person doesn't have to approve it again when a helper changes.
      if (all.size) c.here = [...all].sort();
    };
    for (const c of this.contracts) {
      try {
        about(c);
      } catch (e) {
        this.errors.push({ file: c.file, line: c.line, message: bug(e) });
      }
    }
  }

  /** Adds the code of the rules that can't be read, or not all of it, for the gate to compare. */
  unread() {
    const functions = new Map(this.lw.functions.map((f) => [f.name, f.body]));
    for (const r of this.lw.refusals) functions.delete(r.function);
    // The values that a function takes from the code are in its logic as they are now.
    for (const f of this.lw.functions) {
      const fn = this.lw.codes.get(f.name);
      if (!fn) continue;
      try {
        const reads = this.once("reads", fn, () => this.borrowed(fn, false).own);
        if (reads !== undefined) f.reads = reads;
      } catch (e) {
        this.error(fn, bug(e));
      }
    }
    const names = new Set();
    const open = (e) => typeof e === "object" && e !== null && ("gap" in e || (typeof e.call === "string" && missing(e.call)) || Object.values(e).some(open));
    const missing = (name) => !names.has(name) && (names.add(name), !functions.has(name) || open(functions.get(name)));
    for (const [rule, node] of this.rules) {
      names.clear();
      try {
        Object.assign(rule, this.borrowed(node));
        if (missing(rule.function)) rule.source = this.source(node);
      } catch (e) {
        this.error(node, bug(e));
      }
    }
    // For the gate: where it can't read a rule, it compares the proof file, and comments are no part of that.
    for (const c of this.contracts) {
      const found = this.rules.find(([r]) => r.source !== undefined && (c.may_fail === r || c.ensures.includes(r) || c.requires.includes(r)));
      if (found) c.proof = code(found[1].getSourceFile());
    }
  }

  /**
   * What a rule takes from other files of the project, apart from calls of functions, and the code in its own file that does so. The logic of the
   * rule has those values as they are now, so the gate has to know that they can change. Without `follow`, values in the same file count as well.
   */
  borrowed(rule, follow = true) {
    const { checker } = this.lw;
    const here = rule.getSourceFile();
    const uses = new Set();
    const seen = new Set([rule]);
    const own = [];
    for (const node of seen) {
      own.push(code(node));
      for (const n of this.leads(node)) {
        if (!ts.isIdentifier(n)) continue;
        let symbol = this.named(n);
        const by = symbol && symbol.flags & ts.SymbolFlags.Alias && symbol.declarations?.[0];
        if (by) symbol = checker.getAliasedSymbol(symbol);
        // Nobody knows what this is. It can come from a file without types.
        if (by && !symbol.declarations?.length) uses.add(n.text);
        for (const d of symbol?.declarations ?? []) {
          const file = d.getSourceFile();
          if (this.program.isSourceFileDefaultLibrary(file) || file.fileName === LIBRARY || /[\\/]node_modules[\\/]/.test(file.fileName)) continue;
          const name = `${this.lw.relative(file.fileName)}#${ts.isSourceFile(d) ? "*" : symbol.name}`;
          if (ts.isSourceFile(d)) {
            // `rates.vip` leads to `vip`, but not in JSON.
            if (!ts.isPropertyAccessExpression(n.parent) || symbol.exports?.has("export=") || file.fileName.endsWith(".json")) uses.add(name);
            continue;
          }
          let top = d;
          while (!ts.isSourceFile(top.parent)) top = top.parent;
          const value = ts.isVariableDeclaration(d) && d.initializer && ts.skipOuterExpressions(d.initializer);
          // Something inside of a function or an object is reached through that. A part of a pattern is a value, too.
          const outer = ts.findAncestor(d.parent, (p) => ts.isFunctionLike(p) || ts.isClassLike(p) || ts.isObjectLiteralExpression(p) || ts.isInterfaceDeclaration(p) || ts.isTypeLiteralNode(p));
          if (outer && (!ts.isBindingElement(d) || (!follow && ts.findAncestor(d, (p) => p === rule)))) continue;
          if (file === here && follow) seen.has(top) || ts.findAncestor(rule, (p) => p === top) || seen.add(top);
          else if (!ts.isFunctionLike(d) && !(value && ts.isFunctionLike(value)) && !isType(d)) uses.add(name);
        }
      }
    }
    return uses.size ? { uses: [...uses].sort(), own: own.join("\n").replace(/\r\n?/g, "\n") } : {};
  }

  /** The code of a rule and of everything in the project that it reaches by name. */
  source(rule) {
    const { checker, modules } = this.lw;
    const out = [code(rule)];
    const seen = new Set([rule]);
    const say = (text) => seen.has(text) || (seen.add(text), out.push(text));
    const add = (node, name) => {
      if (seen.has(node)) return false;
      seen.add(node);
      out.push(`${this.lw.relative(node.getSourceFile().fileName)} ${name}: ${this.once("code", node, () => brief(code(node)))}`);
      return true;
    };
    // What is in a file can depend on everything that it names, and on what it loads.
    const whole = (node) => {
      const file = node.getSourceFile();
      if (add(file, "(all of it)")) this.once("leads", file, () => this.leads(file, new Map())).forEach(follow);
    };
    // Packages are not part of the project, but which one it is matters. Those of a workspace are part of it, and TypeScript gives them by their real path.
    const packaged = (path) => /[\\/]node_modules[\\/]/.test(path);
    const load = (specifier) => {
      const path = modules.resolve(specifier.getSourceFile().fileName, specifier.text);
      if (!path || packaged(path)) return;
      const file = this.program.getSourceFile(path);
      if (file) whole(file);
      else raw(path);
    };
    // A file that TypeScript doesn't read.
    const raw = (path) => {
      const text = ts.sys.readFile(path);
      if (text === undefined) return;
      this.sources.add(path);
      say(`${this.lw.relative(path)} (all of it): ${brief(text)}`);
    };
    // `by` is the place that brings the name into its file, if it is from another one.
    const reach = (d, id, symbol, by) => {
      const file = d.getSourceFile();
      if (this.program.isSourceFileDefaultLibrary(file) || file.fileName === LIBRARY) return;
      const from = () => `${id.text} is ${packaged(file.fileName) ? file.fileName.replace(/^.*[\\/]node_modules[\\/]/, "") : this.lw.relative(file.fileName)}${ts.isSourceFile(d) ? "" : ` ${symbol.name}`}`;
      if (packaged(file.fileName)) return void (by && say(from()));
      const inside = ts.findAncestor(d, (n) => seen.has(n) && !ts.isSourceFile(n));
      // Under another name, or if it is here already, nothing else would show which one it is.
      if (by && !ts.isSourceFile(d) && (inside || symbol.name !== id.text)) say(from());
      if (inside || ts.findAncestor(d, isType)) return;
      if (ts.isSourceFile(d)) {
        // The name of a module leads nowhere by itself, but its parts do. JSON, and `module.exports = ...`, are a value.
        if (!ts.isPropertyAccessExpression(id.parent) || symbol.exports?.has("export=") || file.fileName.endsWith(".json")) whole(d);
        return;
      }
      // A field of what some function returns, which can be the one under test, or of an object that is reached by its own name.
      if (ts.isObjectLiteralExpression(d.parent ?? d) || ts.findAncestor(d.parent, ts.isFunctionLike)) return void (by && whole(d));
      const all = seen.has(file);
      let top = d;
      while (!ts.isSourceFile(top.parent)) top = top.parent;
      const fixed = !ts.isVariableDeclaration(d) || (d.parent.flags & ts.NodeFlags.Const && d.initializer && (ts.isFunctionLike(ts.skipParentheses(d.initializer)) || !(checker.getTypeAtLocation(d).flags & (ts.TypeFlags.Object | ts.TypeFlags.Any | ts.TypeFlags.Unknown))));
      // Other code in its file can change it.
      if (!fixed || ambient(d) || this.lw.replaced(file).has(d)) whole(d);
      // The code that such types are about.
      if (file.isDeclarationFile) raw(file.fileName.replace(/\.d\.([cm]?)ts$/, ".$1js"));
      if (d.name && ts.isIdentifier(d.name)) this.once("changes", d, () => modules.names(d).filter(changes)).forEach(whole);
      if (all) seen.add(d);
      else if (add(top, id.text)) this.leads(top).forEach(follow);
    };
    const follow = (n) => {
      if (!ts.isIdentifier(n)) return load(ts.isCallExpression(n) ? n.arguments[0] : n.moduleSpecifier);
      let symbol = this.named(n);
      const by = symbol && symbol.flags & ts.SymbolFlags.Alias && symbol.declarations?.[0];
      if (by) symbol = checker.getAliasedSymbol(symbol);
      if (symbol?.declarations?.length) symbol.declarations.forEach((d) => reach(d, n, symbol, by));
      else if (n.text !== "undefined") {
        whole(n);
        const from = by && ts.findAncestor(by, (p) => ts.isImportDeclaration(p) || ts.isExportDeclaration(p))?.moduleSpecifier;
        if (from) load(from);
      }
    };
    this.leads(rule).forEach(follow);
    // Git can give a file other ends of lines on Windows.
    return out.join("\n").replace(/\r\n?/g, "\n");
  }

  /** Works something out once, because many rules can reach the same code. */
  once(what, node, make) {
    const all = (this.known[what] ??= new Map());
    if (!all.has(node)) all.set(node, make());
    return all.get(node);
  }

  named(id) {
    const { checker } = this.lw;
    return (ts.isShorthandPropertyAssignment(id.parent) && checker.getShorthandAssignmentValueSymbol(id.parent)) || checker.getSymbolAtLocation(id);
  }

  /** The names in some code, and the places that load a file without one. With `seen`, every name comes only once. */
  leads(node, seen) {
    const out = [];
    const visit = (n) => {
      if (isType(n)) return;
      // What an import names counts where it is used.
      if (ts.isImportDeclaration(n)) return void (n.importClause || out.push(n));
      if (ts.isExportDeclaration(n) && !n.exportClause && !n.isTypeOnly) out.push(n);
      if ((isRequire(n) || isImport(n)) && ts.isStringLiteralLike(n.arguments[0]) && !((ts.isVariableDeclaration(n.parent) || ts.isPropertyAccessExpression(n.parent)) && this.lw.checker.getSymbolAtLocation(n.arguments[0]))) out.push(n);
      if (ts.isIdentifier(n) && !(ts.isPropertyAssignment(n.parent) && n.parent.name === n)) {
        // The name of a module can also stand for all of it.
        const how = ts.isPropertyAccessExpression(n.parent);
        const symbol = seen && this.named(n);
        if (!symbol || !seen.get(symbol)?.has(how)) out.push(n);
        if (symbol) seen.set(symbol, (seen.get(symbol) ?? new Set()).add(how));
      }
      ts.forEachChild(n, visit);
    };
    visit(node);
    return out;
  }

  /** The type of what a function returns, if TypeScript knows it. A rule can be read with that, even where the function can't. */
  promised(fn) {
    try {
      const all = this.lw.checker.getTypeAtLocation(fn).getCallSignatures();
      return all.length === 1 ? fromTs(this.lw.checker, all[0].getReturnType(), fn) : undefined;
    } catch (e) {
      if (!(e instanceof Refuse)) throw e;
      return undefined;
    }
  }

  fields(node) {
    // `{ max: 3 } as any` is the same object.
    node = ts.skipOuterExpressions(node);
    if (!ts.isObjectLiteralExpression(node)) throw new Mistake(node, "write this in place, as `{ name: value }`");
    const out = new Map();
    for (const p of node.properties) {
      const key = p.name && (ts.isIdentifier(p.name) || ts.isStringLiteralLike(p.name)) ? p.name.text : undefined;
      if (key === undefined || !(ts.isPropertyAssignment(p) || ts.isShorthandPropertyAssignment(p) || ts.isMethodDeclaration(p))) throw new Mistake(p, "only plain `name: value` entries are allowed here");
      if (ts.isMethodDeclaration(p)) throw new Mistake(p, `write \`${key}\` as an arrow function`);
      if (out.has(key)) throw new Mistake(p, `\`${key}\` is given twice`);
      // JavaScript would run these first, whatever order they are written in.
      if (/^\d+$/.test(key)) throw new Mistake(p, "a name can't be a number");
      if (key in {} || !key.isWellFormed()) throw new Mistake(p, `\`${key}\` can't be used as a name here`);
      out.set(key, ts.isShorthandPropertyAssignment(p) ? p.name : p.initializer);
    }
    return out;
  }

  /** What `Kind.A` is, for a member of an `enum`. */
  member(node) {
    const decl = ts.isPropertyAccessExpression(node) && ts.isIdentifier(node.expression) && this.lw.checker.getSymbolAtLocation(node)?.valueDeclaration;
    if (!decl || !ts.isEnumMember(decl)) return undefined;
    try {
      return this.lw.member(node, decl);
    } catch (e) {
      if (!(e instanceof Refuse)) throw e;
      throw new Mistake(node, e.message);
    }
  }

  /** Follows a name to the value it was declared with. */
  origin(node) {
    let n = node;
    for (let i = 0; i < 20; i++) {
      while (ts.isParenthesizedExpression(n) || ts.isSatisfiesExpression(n) || ts.isAsExpression(n)) n = n.expression;
      if (!ts.isIdentifier(n)) return n;
      const parent = n.parent;
      const symbolHere = ts.isShorthandPropertyAssignment(parent) ? this.lw.checker.getShorthandAssignmentValueSymbol(parent) : this.lw.checker.getSymbolAtLocation(n);
      let symbol = symbolHere;
      if (symbol && symbol.flags & ts.SymbolFlags.Alias) symbol = this.lw.checker.getAliasedSymbol(symbol);
      const d = symbol?.valueDeclaration;
      if (!d || !ts.isVariableDeclaration(d) || !(d.parent.flags & ts.NodeFlags.Const) || !d.initializer || ambient(d)) return n;
      try {
        this.lw.follow(n, symbolHere);
      } catch (e) {
        if (!(e instanceof Refuse)) throw e;
        throw new Mistake(n, e.message);
      }
      n = d.initializer;
    }
    return n;
  }

  /** A number or bigint that can be worked out from the text. */
  constant(node) {
    const n = this.origin(node);
    const fail = () => {
      throw new Mistake(node, "this must be a constant that can be read from the text, such as `100` or `MAX_PRICE`");
    };
    if (ts.isNumericLiteral(n)) return Number(n.text);
    if (ts.isBigIntLiteral(n)) return BigInt(n.text.slice(0, -1));
    if (ts.isPrefixUnaryExpression(n) && n.operator === ts.SyntaxKind.MinusToken) return -this.constant(n.operand);
    if (ts.isPropertyAccessExpression(n) && this.lw.isGlobal(n.expression, "Number") && typeof Number[n.name.text] === "number") return Number[n.name.text];
    if (ts.isIdentifier(n) && this.lw.isGlobal(n, "Infinity")) return Infinity;
    if (ts.isBinaryExpression(n)) {
      const [a, b] = [this.constant(n.left), this.constant(n.right)];
      if (typeof a !== typeof b) return fail();
      switch (n.operatorToken.kind) {
        case ts.SyntaxKind.PlusToken:
          return a + b;
        case ts.SyntaxKind.MinusToken:
          return a - b;
        case ts.SyntaxKind.AsteriskToken:
          return a * b;
        case ts.SyntaxKind.AsteriskAsteriskToken:
          return a ** b;
        case ts.SyntaxKind.SlashToken:
          if (typeof a === "number") return a / b;
      }
    }
    return fail();
  }

  domain(node) {
    const call = this.origin(node);
    // `int`, or `h.int`
    const named = ts.isCallExpression(call) ? (ts.isPropertyAccessExpression(call.expression) ? call.expression.name : call.expression) : undefined;
    const known = named && ts.isIdentifier(named) ? (this.lw.declaration(named).decl ?? this.lw.declaration(named).decls[0]) : undefined;
    if (!known || known.getSourceFile().fileName !== LIBRARY) throw new Mistake(node, "use a range from holdsup here, such as `int(0, 100)`");
    const args = call.arguments;
    const bits = (x) => {
      const v = new DataView(new ArrayBuffer(8));
      v.setFloat64(0, x);
      return "0x" + v.getBigUint64(0).toString(16).padStart(16, "0");
    };
    const kind = known.name.text;
    switch (kind) {
      case "int": {
        const [lo, hi] = [this.constant(args[0]), this.constant(args[1])];
        if (!Number.isInteger(lo) || !Number.isInteger(hi) || Math.abs(lo) > SAFE || Math.abs(hi) > SAFE) throw new Mistake(node, "`int` needs two whole numbers no larger than 2^53. Use `number` for wider ranges");
        return { t: F64, vir: { f64_whole: [String(BigInt(lo)), String(BigInt(hi))] } };
      }
      case "number": {
        if (!args.length) return { t: F64, vir: { f64_any: true } };
        const [lo, hi] = [this.constant(args[0]), this.constant(args[1])];
        if (!Number.isFinite(lo) || !Number.isFinite(hi)) throw new Mistake(node, "the bounds must be finite. For every number, write `number()`");
        return { t: F64, vir: { f64_range: [bits(lo), bits(hi)] } };
      }
      case "bigint": {
        const end = (a) => (!a || (ts.isIdentifier(a) && a.text === "undefined") ? null : String(this.constant(a)));
        return { t: INT, vir: { int_range: [end(args[0]), end(args[1])] } };
      }
      case "boolean":
        return { t: BOOL, vir: { bool_any: true } };
      case "oneOf": {
        const values = args.map((a) => this.origin(a));
        const texts = values.map((v) => (ts.isStringLiteralLike(v) ? v.text : this.member(v)));
        // A single number or boolean says which kind of object it is in.
        const fixed = { [ts.SyntaxKind.TrueKeyword]: () => true, [ts.SyntaxKind.FalseKeyword]: () => false, [ts.SyntaxKind.NumericLiteral]: () => this.constant(args[0]), [ts.SyntaxKind.PrefixUnaryExpression]: () => this.constant(args[0]) };
        const one = values.length === 1 ? fixed[values[0].kind]?.() : undefined;
        if (typeof one === "boolean" || Number.isFinite(one)) {
          return { t: only(one), vir: { union_of: [[nameOf(one), { unit_any: true }]] } };
        }
        const bad = texts.findIndex((v) => typeof v !== "string" || !v.isWellFormed());
        if (bad >= 0 || !values.length) throw new Mistake(args[bad] ?? node, "`oneOf` takes one or more strings, or one number or boolean, written out");
        const names = [...new Set(texts)].sort();
        return { t: { k: "enum", values: names }, vir: { union_of: names.map((n) => [nameOf(n), { unit_any: true }]) } };
      }
      case "texts": {
        const parts = args[0] ? this.fields(args[0]) : new Map();
        const other = [...parts.keys()].find((k) => !["min", "max", "first", "last"].includes(k));
        if (!parts.has("max") || other) throw new Mistake(node, `\`texts\` takes the greatest length, and if you want also the smallest one and which characters, as in \`texts({ max: 20, min: 1, first: " ", last: "~" })\`${other ? `. It doesn't know \`${other}\`` : ""}`);
        const size = (k, other) => (parts.has(k) ? this.constant(parts.get(k)) : other);
        const [min, max] = [size("min", 0), size("max")];
        if (![min, max].every((x) => Number.isInteger(x) && x >= 0 && x <= 1000)) throw new Mistake(node, "the length of texts must be a whole number from 0 to 1000");
        const end = (k, other) => {
          const v = parts.has(k) && this.origin(parts.get(k));
          if (!v) return other;
          if (!ts.isStringLiteralLike(v) || v.text.length !== 1) throw new Mistake(parts.get(k), `\`${k}\` must be a string with one UTF-16 unit, written out, such as \`"~"\` or \`"\\uffff"\`. A character above U+FFFF has two`);
          return String(v.text.charCodeAt(0));
        };
        const ends = [end("first", "0"), end("last", "65535")];
        if (Number(ends[0]) > Number(ends[1])) throw new Mistake(node, "`first` comes after `last`, so no character would be allowed");
        return { t: TEXT, vir: { array_of: { int_range: ends }, min, max, text: UTF16 }, longest: max };
      }
      case "array": {
        const item = this.domain(args[0]);
        const size = this.fields(args[1]);
        const [min, max] = [size.has("min") ? this.constant(size.get("min")) : 0, this.constant(size.get("max"))];
        if (![min, max].every((x) => Number.isInteger(x) && x >= 0 && x <= 1000)) throw new Mistake(args[1], "array sizes must be whole numbers from 0 to 1000");
        return { t: { k: "array", of: item.t }, vir: { array_of: item.vir, min, max }, longest: Math.max(max, item.longest ?? 0) };
      }
      case "tuple": {
        const items = args.map((a) => this.domain(a));
        if (!items.length) throw new Mistake(node, "`tuple` needs an item");
        return { t: { k: "record", tuple: true, fields: items.map((d, i) => [String(i), d.t]) }, vir: { record_of: items.map((d, i) => [String(i), d.vir]) }, longest: Math.max(...items.map((d) => d.longest ?? 0)) };
      }
      case "object": {
        const fields = [...this.fields(args[0])].map(([n, d]) => [n, this.domain(d)]).sort(([a], [b]) => (a < b ? -1 : 1));
        if (!fields.length) throw new Mistake(node, "`object` needs a field");
        // With this setting, an optional field that is missing is not there, and the runner leaves it out too.
        const gone = (t) => (this.exact && t.absent === "undefined" ? option(t.of, "undefined", true) : t);
        return { t: { k: "record", tuple: false, fields: fields.map(([n, d]) => [n, gone(d.t)]) }, vir: { record_of: fields.map(([n, d]) => [n, gone(d.t).gone ? { ...d.vir, absent: "missing" } : d.vir]) }, longest: Math.max(...fields.map(([, d]) => d.longest ?? 0)) };
      }
      case "union": {
        const items = args.map((a) => this.domain(a));
        if (items.length < 2 || !items.every((d) => d.t.k === "record" && !d.t.tuple)) throw new Mistake(node, "`union` takes two or more ranges for objects, as in `union(object({ ... }), object({ ... }))`");
        let t;
        try {
          t = union(items.map((d) => d.t), node);
        } catch (e) {
          if (!(e instanceof Refuse)) throw e;
          throw new Mistake(node, e.message);
        }
        if (t.variants?.length !== items.length) throw new Mistake(node, "two of the objects in this `union` have the same type. Make one of them, or give each a field that tells them apart, such as `kind: oneOf(\"a\")`");
        return { t, vir: { union_of: t.variants.map(([n, r]) => [n, items.find((d) => sameType(d.t, r)).vir]) }, longest: Math.max(...items.map((d) => d.longest ?? 0)) };
      }
      case "optional":
      case "nullable": {
        const item = this.domain(args[0]);
        if (item.t.k === "option") throw new Mistake(node, "a value can't be absent in two ways");
        const absent = kind === "optional" ? "undefined" : "null";
        return { t: option(item.t, absent), vir: { option_of: item.vir, absent }, longest: item.longest };
      }
    }
    throw new Mistake(node, `\`${kind}\` is not a range`);
  }
}

/** Proof files under `paths`, skipping what no one wrote by hand. */
export function find(root, paths) {
  const out = new Set();
  const proof = /\.proof\.[cm]?[jt]sx?$/;
  for (const p of paths.length ? paths : ["."]) {
    const full = isAbsolute(p) ? p : resolve(root, p);
    if (proof.test(full) && existsSync(full)) out.add(full);
    else if (ts.sys.directoryExists(full)) {
      for (const f of ts.sys.readDirectory(full, [".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs"], ["**/node_modules", "**/dist", "**/.*"])) if (proof.test(f)) out.add(f);
    }
  }
  return [...out].sort();
}
