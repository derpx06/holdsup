// Translates TypeScript functions to VIR (docs/VIR.md). Whatever it can't translate exactly, it refuses.

import ts from "typescript";
import { nameOf } from "./names.js";
import { DIGITS, FUNCTIONS, TEXT_SIZE, above, append, below, character, endsWith, find as findIn, inCase, isText, pair, parseWhole, replaceAll, split, startsWith, trim, units, written as spelled } from "./texts.js";
import { BOOL, CAPACITY, F64, INT, NEVER, NULL, Refuse, TEXT, UNDEFINED, checkName, fromTs, hasFunction, isReference, isType, only, option, parts, readType, records, sameType, show, toVir, union, wellFormed, whole } from "./types.js";

const K = ts.SyntaxKind;

// VIR expressions.
const op = (name, ...args) => ({ op: name, args });
const num = (x) => {
  const v = new DataView(new ArrayBuffer(8));
  v.setFloat64(0, x);
  return { f64: "0x" + v.getBigUint64(0).toString(16).padStart(16, "0") };
};
const int = (i) => ({ int: String(i) });
const yes = { bool: true };
const no = { bool: false };
const not = (e) => (e === yes ? no : e === no ? yes : op("bool.not", e));
const and = (a, b) => (a === yes ? b : b === yes ? a : { and: [a, b] });
const cond = (c, a, b) => (c === yes ? a : c === no ? b : { cond: [c, a, b] });
const NAN = num(NaN);
const depth = (e) => (typeof e !== "object" || e === null ? 0 : 1 + Math.max(0, ...Object.values(e).map(depth)));
/** These statements never get past the last one. */
const ends = (body) => {
  const s = body.at(-1);
  return !!s && ("return" in s || "fail" in s || ("if" in s && ends(s.then) && ends(s.else)));
};
/** Working it out can't fail, run forever or reach a gap. Reads of an index or an option are always guarded, so they can't fail. */
const pure = (e) => typeof e !== "object" || e === null || (!("call" in e) && !("gap" in e) && !/^int\.trunc/.test(e.op) && Object.values(e).every(pure));

/** A translated expression: VIR code `e` of type `t`. */
const val = (e, t) => ({ e, t });
const MISSING = val({ unit: true }, UNDEFINED);
/** `loose` names the ways to be absent that TypeScript doesn't know of, so that its narrowing says nothing about them. */
const ANY_WAY = { undefined: true, null: true };

export class Lowerer {
  constructor(program, root, relative) {
    this.program = program;
    this.checker = program.getTypeChecker();
    this.relative = relative;
    this.functions = [];
    // The code of each of them that is a function of the project.
    this.codes = new Map();
    this.refusals = [];
    this.done = new Map();
    this.files = new Set();
    // Every import that was followed, as `[file, name, file that TypeScript took it for]`. The runner checks what the program gets there.
    this.imports = new Map();
    this.count = 0;
    // The functions that are used as values, by the id in their type. What they need from around them is in `home`.
    this.values = new Map();
    this.active = new Map();
    // The functions of texts.js that something needs, by what they do.
    this.texts = new Map();
    /** What the stack was too small for, by its place, with what to say about it. */
    this.lost = new Map();
    // What depends on the project around the code, set by who knows it: why an import may lead to another file than the one that TypeScript
    // found, what is taken for granted about it, and how the files are put together.
    this.elsewhere = () => undefined;
    /** The name of the tsconfig that turns the loops of a file into those of ES5. */
    this.old = () => undefined;
    this.granted = () => [];
    this.modules = undefined;
    // What each function that was translated takes for granted. `current` is the one at work.
    this.notes = new Map();
    this.current = "";
  }

  /** Does `work`, which is about the function or contract `name`. */
  about(name, work) {
    const before = this.current;
    this.current = name;
    try {
      return work();
    } finally {
      this.current = before;
    }
  }

  /** Something that the function or contract at work takes for granted, or the name of a built-in or of a thing in the project that nobody may replace. */
  note(text, kind = "said") {
    if (!this.notes.has(this.current)) this.notes.set(this.current, { said: new Set(), builtins: new Set(), kept: new Set(), looked: new Set() });
    this.notes.get(this.current)[kind].add(text);
  }

  /** Notes the method that a value of type `t` really has, which can be another one than its type in the code says. */
  method(name, t) {
    const of = isString(t) ? "String" : { array: "Array", f64: "Number", int: "BigInt", bool: "Boolean" }[t.k];
    if (of) this.note(`${of}.prototype.${name}`, "builtins");
    // They ask what they look for, a text here, whether it does this in its own way.
    if (of === "String" && /^(replace|replaceAll|split)$/.test(name)) this.note(`String.prototype[Symbol.${name.replace("All", "")}]`, "builtins");
  }

  /** Notes something in the project that other code could change. */
  keep(decl, name = decl.name?.text ?? "default") {
    this.note(`${this.relative(decl.getSourceFile().fileName)}\0${name}`, "kept");
  }

  /** Notes what `use` gets by way of an object that has all exports of its file. An ES module has none that can change, but one that is compiled to CommonJS does. */
  keepExport(use, decl) {
    const file = decl.getSourceFile();
    const own = file === use.getSourceFile();
    if ((!own || (ts.isVariableDeclaration(decl) && ts.getCombinedModifierFlags(decl) & ts.ModifierFlags.Export)) && !this.modules.isEs(file)) this.keep(decl);
  }

  /** Notes the built-ins that a part of the code uses, by name or not. This goes by the code alone, so that nothing which translates it can forget one. */
  assume(n) {
    if (isType(n)) return;
    const uses = (name) => this.note(name, "builtins");
    const p = n.parent;
    const library = ({ decls }) => decls.length > 0 && decls.every((d) => this.program.isSourceFileDefaultLibrary(d.getSourceFile()));
    const maybe = (e) => (this.checker.getTypeAtLocation(e).flags & (ts.TypeFlags.Any | ts.TypeFlags.Unknown | ts.TypeFlags.Undefined)) !== 0 || (this.checker.getTypeAtLocation(e).types ?? []).some((t) => t.flags & ts.TypeFlags.Undefined);
    if (ts.isIdentifier(n) && !/^(undefined|NaN|Infinity)$/.test(n.text)) {
      const shorthand = ts.isShorthandPropertyAssignment(p);
      if (shorthand ? library({ decls: this.checker.getShorthandAssignmentValueSymbol(p)?.declarations ?? [] }) : !isErased(n) && library(this.declaration(n))) uses(ts.isPropertyAccessExpression(p) ? `${n.text}.${p.name.text}` : n.text);
    }
    if (ts.isPropertyAccessExpression(n) && n.name.text !== "length" && !(ts.isIdentifier(n.expression) && library(this.declaration(n.expression)))) {
      const of = this.declaration(n.name);
      // Without types, a method is one of an array.
      if (library(of) || (!of.decls.length && ts.isCallExpression(p) && p.expression === n)) {
        uses(`${of.decls[0]?.parent.name?.text.replace("Readonly", "") ?? "Array"}.prototype.${n.name.text}`);
      }
    }
    if (ts.isForOfStatement(n) || ts.isSpreadElement(n) || ts.isArrayBindingPattern(n) || n.getText() === "Array.from" || (ts.isBinaryExpression(n) && n.operatorToken.kind === K.EqualsToken && ts.isArrayLiteralExpression(ts.skipParentheses(n.left)))) uses("Array.prototype[Symbol.iterator]");
    const over = ts.isForOfStatement(n) || ts.isSpreadElement(n) ? n.expression : n.getText() === "Array.from" && ts.isCallExpression(p) ? p.arguments[0] : undefined;
    // Whatever isn't an array for sure can be a text: a `T extends string`, or a text that is called an `Iterable<string>`.
    const type = over && this.checker.getTypeAtLocation(over);
    if (over && (type.flags & ts.TypeFlags.Any || !this.checker.isArrayLikeType(type))) uses("String.prototype[Symbol.iterator]");
    const old = over && n.getText() !== "Array.from" && (type.flags & ts.TypeFlags.Any || !this.checker.isArrayLikeType(type)) && this.old(n.getSourceFile().fileName);
    if (old) throw new Refuse(over, `${old} makes tsc turn this into ES5, where it goes through the UTF-16 units of a text and not its characters. Set \`target\` to ES2015 or later there, or \`downlevelIteration\``);
    // What isn't there is looked up in the prototype.
    const looks = (name) => (uses("Object.prototype"), this.note(name, "looked"));
    const text = (e) => (ts.isStringLiteralLike(e) ? e.text : ts.isNumericLiteral(e) || this.checker.isArrayLikeType(this.checker.getTypeAtLocation(n.expression ?? n)) ? "#" : "*");
    if (ts.isElementAccessExpression(n)) looks(text(n.argumentExpression));
    if (ts.isBinaryExpression(n) && n.operatorToken.kind === K.InKeyword) looks(text(n.left));
    if (ts.isPropertyAccessExpression(n) && maybe(n)) looks(n.name.text);
    if (ts.isBindingElement(n) && (n.initializer || maybe(n))) looks(ts.isArrayBindingPattern(p) ? "#" : (n.propertyName ?? n.name).text ?? "*");
    if (ts.isThrowStatement(n)) uses("Error");
    ts.forEachChild(n, (c) => this.assume(c));
  }

  /** The one value that a known function is. */
  value(fn, home) {
    const id = `${fn.getSourceFile().fileName}:${fn.getStart()}:${home?.id ?? ""}`;
    this.values.set(id, { fn, home });
    return val({ unit: true }, { k: "function", id });
  }

  native(name) {
    this.values.set(name, { native: name });
    return val({ unit: true }, { k: "function", id: name });
  }

  /** Calls a function of texts.js, which all of the code shares. `make` gives it, if it is made for one text. */
  text(what, node, ...args) {
    return this.shared(what, node, FUNCTIONS[what], args);
  }

  shared(what, node, make, args) {
    if (!this.texts.has(what)) {
      const { file, line } = this.place(node);
      // Marked, so that `holdsup strength` plants no mistakes in it.
      const name = `(built in) ${file}#${what}@${line}:${node.getStart()}$${this.count++}`;
      const { params, result, body } = make((what, ...args) => this.text(what, node, ...args));
      placed(body, line);
      this.functions.push({ name, file, line, params, result, body });
      this.texts.set(what, name);
    }
    return { call: this.texts.get(what), args };
  }

  /** The translator's type for a parameter. Nothing if it can't say, and then the parameter takes the type of what it is given. */
  parameterType(p, given) {
    try {
      return fromTs(this.checker, this.checker.getTypeAtLocation(p), p, given);
    } catch (e) {
      if (e instanceof Refuse) return undefined;
      throw e;
    }
  }

  /** What the type parameters of a function stand for, going by the types of its arguments. Any answer is safe, since every value is still fitted to its type. */
  infer(fn, types) {
    const F = ts.TypeFlags;
    const found = new Map();
    const look = (type, t) => {
      const { core } = parts(t);
      if (type.isUnion()) {
        const rest = type.types.filter((x) => !(x.flags & (F.Undefined | F.Null)));
        if (rest.length === 1 && core) look(rest[0], core);
      } else if (type.flags & F.TypeParameter) {
        if (!found.has(type.symbol)) found.set(type.symbol, t);
      } else if (this.checker.isArrayType(type) && core?.k === "array") look(this.checker.getTypeArguments(type)[0], core.of);
    };
    fn.parameters.forEach((p, i) => types[i] && look(this.checker.getTypeAtLocation(p), types[i]));
    return found;
  }

  /** Notes a file that the proof is about. Refuses one that JavaScript reads in another way than TypeScript, or not at all. */
  reads(file) {
    this.files.add(file);
    const at = (pos, reason) => new Refuse({ getSourceFile: () => file, getStart: () => pos }, reason);
    // An old rule of the web. The `-->` that ends such a comment is an error for TypeScript, at the start of a line.
    const comment = [...file.text.matchAll(/<!--/g)].find((m) => ts.forEachChild(file, function less(n) {
      return n.kind === K.LessThanToken && n.getStart() === m.index || (n.pos <= m.index && n.end > m.index && ts.forEachChild(n, less)) || undefined;
    }));
    if (comment) throw at(comment.index, "outside of modules, JavaScript takes `<!--` for the start of a comment. Put a space after the `<`");
    const [wrong] = this.program.getSyntacticDiagnostics(file);
    const line = wrong && file.text.slice(file.getLineStarts()[file.getLineAndCharacterOfPosition(wrong.start).line]);
    if (wrong) throw at(wrong.start, /^\s*(\/\*.*\*\/\s*)?-->/.test(line) ? "outside of modules, JavaScript takes `-->` at the start of a line for a comment. TypeScript can't read it" : `TypeScript can't read this file: ${ts.flattenDiagnosticMessageText(wrong.messageText, " ")}`);
  }

  place(node) {
    const file = node.getSourceFile();
    return { file: this.relative(file.fileName), line: file.getLineAndCharacterOfPosition(node.getStart()).line + 1 };
  }

  refuse(name, error, fallback) {
    if (!(error instanceof Refuse)) error = new Refuse(fallback, bug(error, fallback));
    this.refusals.push({ function: name, ...this.place(error.node ?? fallback), reason: error.message });
  }

  /** The declaration behind an identifier, through imports. For a function with overloads, that is the one that runs. */
  declaration(id) {
    let symbol = this.checker.getSymbolAtLocation(id);
    if (symbol && symbol.flags & ts.SymbolFlags.Alias) symbol = this.checker.getAliasedSymbol(symbol);
    // `f.signature = "number"` counts as a declaration of `f`, but changes nothing about a call. What reads `f.signature` is refused.
    const decls = (symbol?.getDeclarations() ?? []).filter((d) => !ts.isIdentifier(d) || !(ts.isPropertyAccessExpression(d.parent) || ts.isElementAccessExpression(d.parent) || ts.isCallExpression(d.parent)));
    const runs = decls.filter((d) => d.body);
    const overloaded = runs.length === 1 && decls.every((d) => ts.isFunctionDeclaration(d) && !ambient(d) && d.parent === runs[0].parent);
    return { symbol, decl: decls.length === 1 || overloaded ? (runs[0] ?? decls[0]) : undefined, decls };
  }

  /** Notes every import between a name and the place that gives it its value. */
  follow(id, symbol = this.checker.getSymbolAtLocation(id)) {
    if (symbol.getDeclarations()?.every(ambient)) throw new Refuse(id, `\`${id.text}\` is not supported yet`);
    if (symbol.flags & ts.SymbolFlags.Alias ? !this.leads(symbol, this.checker.getAliasedSymbol(symbol)) : symbol.getDeclarations()?.some((d) => d.getSourceFile() !== id.getSourceFile())) {
      throw new Refuse(id, `\`${id.text}\` comes from another file in a way that is not supported yet. Use \`import\` and \`export\` with its name`);
    }
  }

  /** Whether the name leads to `end` through imports and exports that are all understood. */
  leads(symbol, end, seen = new Set()) {
    if (symbol === end) return true;
    const d = symbol.declarations?.[0];
    if (!(symbol.flags & ts.SymbolFlags.Alias) || seen.has(symbol) || !d) return false;
    seen.add(symbol);
    if (ts.isExportAssignment(d)) return ts.isIdentifier(d.expression) && this.leads(this.checker.getSymbolAtLocation(d.expression), end, seen);
    const from = ts.findAncestor(d, (n) => ts.isImportDeclaration(n) || ts.isExportDeclaration(n) || (ts.isVariableDeclaration(n) && ts.isCallExpression(n.initializer ?? n)));
    if (ts.isExportSpecifier(d) && !from.moduleSpecifier) return this.leads(this.checker.getExportSpecifierLocalTargetSymbol(d), end, seen);
    const name = ts.isImportClause(d) ? "default" : ts.isImportSpecifier(d) || ts.isExportSpecifier(d) || ts.isBindingElement(d) ? (d.propertyName ?? d.name).text : undefined;
    const module = from && name !== undefined && this.module(from.moduleSpecifier ?? from.initializer.arguments[0]);
    return !!module && this.exports(module, name, end, seen);
  }

  /** The module that a file imports under some name. */
  module(specifier) {
    const symbol = specifier && this.checker.getSymbolAtLocation(specifier);
    const file = symbol?.declarations?.find(ts.isSourceFile);
    if (!file) return undefined;
    const other = this.elsewhere(specifier.getSourceFile().fileName, specifier.text, file.fileName);
    if (other) throw new Refuse(specifier, other);
    this.checkUnchanged(specifier, file);
    this.granted(specifier.getSourceFile().fileName, specifier.text, file.fileName).forEach((text) => this.note(text));
    const edge = [specifier.getSourceFile().fileName, specifier.text, file.fileName];
    this.imports.set(edge.join("\0"), edge);
    return { symbol, file };
  }

  /** Compiled to CommonJS, what a file exports is an ordinary object. */
  checkUnchanged(node, file) {
    const by = this.modules.changed(file);
    if (by) throw new Refuse(node, `${this.relative(file.fileName)} can export something else here, because ${this.at(by)} can change what it exports`);
    // These are known to only read what they get, or to only say that this is a module.
    for (const f of this.modules.isEs(file) ? [] : this.modules.relied(file)) this.note(f, "builtins");
    const on = this.modules.handed(file);
    if (on) this.note(`nothing replaces what ${this.relative(file.fileName)} exports, although ${this.at(on)} hands all of it on`);
  }

  at(node) {
    const { file, line } = this.place(node);
    return `${file}:${line}`;
  }

  /** A `const` has no value before its file has run. If files import each other, another one can read it too early, depending on where the program starts. */
  checkEarly(use, decl) {
    const early = this.modules.early(decl);
    if (!early) return;
    const file = this.relative(decl.getSourceFile().fileName);
    if (early.blind) throw new Refuse(use, `\`${use.text}\` may be read before it has a value, because ${this.at(early.blind)} loads a file that can't be told from the text`);
    const by = this.relative(early.by.fileName);
    throw new Refuse(use, `${by} and ${file} import each other, and ${by} uses \`${use.text}\` while it loads. Which of them runs first depends on where the program starts, and before ${file} has run, \`${use.text}\` has no value. Move it to a file that imports neither`);
  }

  exports({ symbol, file }, name, end, seen, star) {
    // `module.exports = { f }`, which the runner compares by its text too.
    if (isCommonJs(file)) return end.declarations?.some((d) => d.getSourceFile() === file) ?? false;
    const own = symbol.exports?.get(ts.escapeLeadingUnderscores(name));
    if (own) return this.leads(own, end, seen);
    if (seen.has(symbol)) return false;
    seen.add(symbol);
    // In CommonJS the first `export *` that has the name wins, so each of them matters.
    const all = (symbol.exports?.get(ts.InternalSymbolName.ExportStar)?.declarations ?? []).map((d) => this.module(d.moduleSpecifier));
    if (all.some((m) => !m || m.file.isDeclarationFile)) return false;
    const found = all.map((m) => this.exports(m, name, end, seen, file)).some(Boolean);
    // `export *` copies the names that are there at that moment. Compiled files have their own from the start, but not those of others.
    if (found && star && this.modules.circle(star).files.has(file)) {
      throw new Refuse(undefined, `${this.relative(star.fileName)} and ${this.relative(file.fileName)} import each other, and both use \`export *\`. Depending on which of them runs first, \`${name}\` can be missing. Import it from the file that defines it`);
    }
    return found;
  }

  isGlobal(id, name) {
    if (!ts.isIdentifier(id) || id.text !== name) return false;
    const { decls } = this.declaration(id);
    if (name === "undefined") return decls.length === 0;
    return decls.length > 0 && decls.every((d) => this.program.isSourceFileDefaultLibrary(d.getSourceFile()));
  }

  /** `Math.max` or `Number.isInteger`, by itself or under a name of its own, as in `const { max } = Math`. */
  builtin(e) {
    const direct = (e) => {
      const of = ts.isPropertyAccessExpression(e) && ["Math", "Number"].find((of) => this.isGlobal(e.expression, of));
      return of && { of, name: e.name.text };
    };
    if (!ts.isIdentifier(e)) return direct(e);
    const { decl } = this.declaration(e);
    const taken = decl && ts.isBindingElement(decl) && ts.isObjectBindingPattern(decl.parent) && !decl.initializer && !decl.dotDotDotToken && ts.isIdentifier(decl.propertyName ?? decl.name);
    const made = taken ? decl.parent.parent : decl;
    if (!made || !ts.isVariableDeclaration(made) || !made.initializer || !(made.parent.flags & ts.NodeFlags.Const) || (!taken && !ts.isIdentifier(made.name))) return undefined;
    const of = taken && ["Math", "Number"].find((of) => this.isGlobal(made.initializer, of));
    const found = taken ? of && { of, name: (decl.propertyName ?? decl.name).text } : direct(made.initializer);
    if (!found) return undefined;
    if (this.replaced(decl.getSourceFile()).has(decl)) throw new Refuse(e, `\`${e.text}\` is replaced by something else while the program runs`);
    this.checkExported(e, decl);
    this.checkUnchanged(e, decl.getSourceFile());
    this.follow(e);
    if (!ts.findAncestor(made, ts.isFunctionLike)) this.checkEarly(e, decl);
    this.reads(decl.getSourceFile());
    // It could be replaced and put back later. The runner notices an assignment, but not this.
    const by = this.program.getSourceFiles().find((f) => !f.isDeclarationFile && new RegExp(`\\b(defineProperty|defineProperties|assign|Reflect\\.\\w+)\\(\\s*(\\w+\\.)?${found.of}\\b`).test(f.text));
    this.note(`${found.of}.${found.name}`, "builtins");
    this.keepExport(e, decl);
    if (by) throw new Refuse(e, `${this.relative(by.fileName)} changes \`${found.of}\`, so \`${e.text}\` can be something else. Write \`${found.of}.${found.name}\` instead`);
    return found;
  }

  /** The function that an expression names. Refuses what isn't a plain function. For the one under contract, the runner checks that it is the real one. */
  target(id, underContract = false) {
    if (!ts.isIdentifier(id)) throw new Refuse(id, "only a function referred to by its name is supported here");
    const { decl } = this.declaration(id);
    let fn = decl;
    if (decl && ts.isVariableDeclaration(decl) && decl.initializer && decl.parent.flags & ts.NodeFlags.Const) fn = decl.initializer;
    if (decl && ts.isExportAssignment(decl) && !decl.isExportEquals) fn = decl.expression;
    if (!fn || !(ts.isFunctionDeclaration(fn) || ts.isArrowFunction(fn) || ts.isFunctionExpression(fn))) {
      const made = (decl && ts.isBindingElement(decl) ? ts.findAncestor(decl, ts.isVariableDeclaration) : decl)?.initializer;
      const how = made ? `. It is the value of \`${made.getText().replace(/\s+/g, " ").slice(0, 60)}\`, which only the running program knows. If a proof file can import the function behind it, write a contract for that one` : "";
      throw new Refuse(id, `\`${id.text}\` is not a plain function that can be read${how}`);
    }
    if (this.replaced(decl.getSourceFile()).has(decl)) throw new Refuse(id, `\`${id.text}\` is replaced by something else while the program runs`);
    if (!underContract) this.checkExported(id, decl);
    this.checkUnchanged(id, decl.getSourceFile());
    this.follow(id);
    if (!underContract && !ts.isFunctionDeclaration(fn)) this.checkEarly(id, decl);
    if (!underContract) this.keepExport(id, decl);
    return fn;
  }

  /** The exports of a CommonJS file are an ordinary object, which any code can change. */
  checkExported(id, decl) {
    if (decl.getSourceFile() !== id.getSourceFile() && isCommonJs(decl.getSourceFile())) {
      throw new Refuse(id, `\`${id.text}\` comes from a CommonJS file, and other code can change what that exports. Use \`import\` and \`export\``);
    }
  }

  /** The functions of a file whose name is given another value somewhere. TypeScript objects to that, but the program still runs. */
  replaced(file) {
    this.replacedIn ??= new Map();
    let found = this.replacedIn.get(file);
    if (found) return found;
    found = new Set();
    this.replacedIn.set(file, found);
    const all = { has: () => true };
    const target = (n) => {
      if (ts.isPropertyAccessExpression(n) || ts.isElementAccessExpression(n)) return;
      if (ts.isIdentifier(n)) {
        const shorthand = ts.isShorthandPropertyAssignment(n.parent) && this.checker.getShorthandAssignmentValueSymbol(n.parent);
        for (const d of shorthand ? shorthand.getDeclarations() ?? [] : this.declaration(n).decls) found.add(d);
      } else ts.forEachChild(n, target);
    };
    const visit = (n) => {
      if (written(n)) target(written(n));
      else if ((ts.isForOfStatement(n) || ts.isForInStatement(n)) && !ts.isVariableDeclarationList(n.initializer)) target(n.initializer);
      else if (ts.isCallExpression(n) && ts.isIdentifier(n.expression) && n.expression.text === "eval") this.replacedIn.set(file, all);
      // Outside strict mode, a function in a block also takes the place of one with the same name around it.
      else if (inBlock(n)) file.statements.filter((s) => ts.isFunctionDeclaration(s) && s.name?.text === n.name?.text).forEach((s) => found.add(s));
      // TypeScript doesn't follow what an ES module does with these.
      else if (ts.isIdentifier(n) && ["module", "exports"].includes(n.text) && ts.isExpressionNode(n) && !isCommonJs(file) && !this.declaration(n).decls.some((d) => d.getSourceFile() === file && !ambient(d))) this.replacedIn.set(file, all);
      ts.forEachChild(n, visit);
    };
    visit(file);
    return this.replacedIn.get(file);
  }

  /** The translation relies on what TypeScript checks, so refuses code where its errors are switched off. */
  checkQuiet(fn) {
    const all = fn.getSourceFile().text;
    let top = fn;
    while (top.parent && !ts.isSourceFile(top.parent)) top = top.parent;
    const word = /@ts-nocheck/.exec(all) ?? /@ts-(ignore|expect-error)/.exec(top.getFullText());
    if (word) throw new Refuse(fn, `\`${word[0]}\` can hide a wrong type, so it is not supported`);
  }

  /**
   * Translates a function once for every set of types that it is called with. Returns its VIR name and types. `outer` is the body
   * around a function inside another one, and `captures` are the values that it reads from there, or that a function which it is
   * given does: they become parameters in front of its own.
   */
  function(fn, label, types, outer, own = this.infer(fn, types)) {
    const given = new Map([...(outer?.given ?? []), ...own]);
    const kinds = (fn.typeParameters ?? []).map((p) => given.get(this.checker.getSymbolAtLocation(p.name)));
    const open = fn.parameters.map((p, i) => (this.parameterType(p, given) ? undefined : (types[i] ?? UNDEFINED)));
    const key = `${fn.getSourceFile().fileName}:${fn.getStart()} ${outer?.id ?? ""} ${JSON.stringify([kinds, open])}`;
    if (this.done.has(key)) return this.done.get(key);
    const { file, line } = this.place(fn);
    const special = !!outer || kinds.length > 0 || open.some(Boolean);
    const name = `${file}#${label}@${line}:${fn.getStart()}${special ? `$${this.count++}` : ""}`;
    const entry = { name, params: undefined, result: undefined, captures: special ? undefined : [] };
    this.done.set(key, entry);
    this.files.add(fn.getSourceFile());
    // With a new function for every call, recursion would go on forever here.
    const depth = this.active.get(fn) ?? 0;
    if (depth > 5) throw this.failed(entry, new Refuse(fn, "recursion is not supported yet"));
    this.active.set(fn, depth + 1);
    try {
      return this.about(name, () => this.translate(fn, label, entry, open, outer, given, special));
    } finally {
      this.active.set(fn, depth);
    }
  }

  translate(fn, label, entry, open, outer, given, special) {
    const { name } = entry;
    const { file, line } = this.place(fn);
    // A caller needs the types even when the body is refused later, for example because of recursion.
    const flags = ts.getCombinedModifierFlags(fn);
    if (flags & ts.ModifierFlags.Async) throw this.failed(entry, new Refuse(fn, "async functions are not supported"));
    if (fn.asteriskToken) throw this.failed(entry, new Refuse(fn, "generator functions are not supported"));
    if (!fn.body) throw this.failed(entry, new Refuse(fn, `\`${label}\` has no body to read${fn.getSourceFile().isDeclarationFile ? ". A `.d.ts` file only describes a function, and there is no JavaScript file next to this one" : ""}`));
    try {
      this.reads(fn.getSourceFile());
    } catch (e) {
      throw this.failed(entry, e, fn);
    }
    const lost = this.lost.get(spotOf(fn));
    if (lost) throw this.failed(entry, new Refuse(fn, lost));
    const wrong = this.program.getSemanticDiagnostics(fn.getSourceFile()).find((d) => d.category === ts.DiagnosticCategory.Error && d.start >= fn.getStart() && d.start < fn.getEnd() && !UNTYPED.has(d.code));
    try {
      this.checkQuiet(fn);
    } catch (e) {
      throw this.failed(entry, e, fn);
    }
    if (wrong) throw this.failed(entry, new Refuse(fn, `this does not pass TypeScript's strict checks: ${ts.flattenDiagnosticMessageText(wrong.messageText, " ")}`));
    const hidden = (n) => (inBlock(n) ? n : ts.forEachChild(n, hidden));
    const inner = hidden(fn.body);
    if (inner) throw this.failed(entry, new Refuse(inner, "a function inside a block is not supported. Declare it with `const`, or outside the block"));
    try {
      const body = new Body(this, this.returned(fn, given), outer, given);
      entry.result = body.result;
      entry.params = fn.parameters.map((p, i) => body.parameter(p, open[i]));
      const statements = [...body.prologue, ...body.whole(fn.body)];
      body.checkRead(...fn.parameters, fn.body);
      entry.result = body.result;
      if (special) entry.captures = body.captures;
      const params = [...entry.captures, ...entry.params].map((p) => [p.name, toVir(p.t)]);
      checkDepth(statements, fn);
      placed(statements, line);
      this.functions.push({ name, file, line, params, result: toVir(entry.result), body: statements });
      this.codes.set(name, fn);
    } catch (e) {
      if (!entry.params || !entry.result || special) throw this.failed(entry, e, fn);
      this.refuse(name, e, fn);
    }
    return entry;
  }

  /** The type of what a function returns. Nothing if TypeScript can't say, and then its body does. A function declared `void` can return anything. */
  returned(fn, given) {
    const type = this.checker.getReturnTypeOfSignature(this.checker.getSignatureFromDeclaration(fn));
    if (type.flags & ts.TypeFlags.Void) return undefined;
    try {
      return fromTs(this.checker, type, fn.type ?? fn, given);
    } catch (e) {
      if (e instanceof Refuse) return undefined;
      throw e;
    }
  }

  /** Records why a function can't even be called, for this caller and later ones. */
  failed(entry, error, fallback) {
    if (!(error instanceof Refuse)) error = new Refuse(fallback, bug(error, fallback));
    error.node ??= fallback;
    Object.defineProperty(entry, "params", {
      get() {
        throw error;
      },
    });
    return error;
  }

  /** The contract's inputs as arguments for the real parameters. */
  coerceAll(types, params, node) {
    const body = new Body(this, UNDEFINED);
    return params.map((p, i) => body.coerce(i < types.length ? val({ var: types[i][0] }, types[i][1]) : MISSING, p.t, node));
  }

  /** A rule such as `(result, { price }) => result <= price`. */
  rule(name, ...rest) {
    this.about(name, () => this.ruleOf(name, ...rest));
  }

  ruleOf(name, fn, inputs, result) {
    const file = this.place(fn);
    this.reads(fn.getSourceFile());
    const vir = { name, ...file, result: "bool" };
    try {
      if (!ts.isArrowFunction(fn) && !ts.isFunctionExpression(fn)) throw new Refuse(fn, "a rule must be written in place, as an arrow function");
      if (ts.getCombinedModifierFlags(fn) & ts.ModifierFlags.Async || fn.asteriskToken) throw new Refuse(fn, "a rule must be a plain function");
      const odd = fn.parameters.find((p) => p.initializer || p.dotDotDotToken);
      if (odd) throw new Refuse(odd, "a default or rest parameter is not supported in a rule");
      this.checkQuiet(fn);
      const body = new Body(this, BOOL);
      const params = fn.parameters.map((p) => body.look(p));
      vir.params = [];
      if (result) {
        vir.params.push(["result$", toVir(result)]);
        const p = params.shift();
        if (p) body.bind(p.name, val({ var: "result$" }, result));
      }
      for (const [n, t] of inputs) vir.params.push([`in$${n}`, toVir(t)]);
      const p = params.shift();
      if (p) {
        // The inputs object only exists as separate values.
        const fields = inputs.map(([n, t]) => [n, t]);
        const record = { k: "record", tuple: false, fields };
        const e = { record: inputs.map(([n]) => [n, { var: `in$${n}` }]) };
        body.bind(p.name, val(e, record), new Map(inputs.map(([n, t]) => [n, val({ var: `in$${n}` }, t)])));
      }
      if (params.length) throw new Refuse(params[0], "a rule takes the result and the inputs, nothing more");
      vir.body = [...body.prologue, ...body.whole(fn.body)];
      body.checkRead(...fn.parameters, fn.body);
      checkDepth(vir.body, fn);
      placed(vir.body, file.line);
      this.functions.push(vir);
    } catch (e) {
      this.refuse(name, e, fn);
    }
  }

  /** Whether working out `e` always ends, with a value. `inside` is what is being called, so a function that calls itself isn't quiet, nor one that isn't done yet. */
  quiet(e, inside = []) {
    if (typeof e !== "object" || e === null) return true;
    if ("fail" in e || "gap" in e || "while" in e || /^int\.trunc/.test(e.op)) return false;
    if (typeof e.call === "string") {
      // Those of texts.js go through a text once, so their loops always end.
      if ([...this.texts.values()].includes(e.call)) return Object.values(e).every((x) => this.quiet(x, inside));
      const f = this.functions.find((f) => f.name === e.call);
      if (!f?.body || inside.includes(e.call) || !this.quiet(f.body, [...inside, e.call])) return false;
    }
    return Object.values(e).every((x) => this.quiet(x, inside));
  }

  /** An array or object that is written out, and of which the project only ever reads plain values, is the same at every call. */
  checkSteady(use, decl, made, t, frozen) {
    const refuse = (why) => new Refuse(use, `\`${use.text}\` is a shared object, which could change between calls: ${why}`);
    const plain = (t) => (t.k === "option" ? plain(t.of) : !isReference(t) && t.k !== "function");
    // What isn't plain is an array or a record from here on.
    const open = (t) => (plain(t) ? [t] : t.k === "option" ? open(t.of) : t.k === "union" ? records(t) : [t]);
    const inner = (types) => types.flatMap((t) => (t.k === "array" ? [t.of] : t.fields.map((f) => f[1]))).flatMap(open);
    const named = (types, name) => types.flatMap((t) => (t.fields ?? []).filter((f) => f[0] === name).map((f) => f[1])).flatMap(open);
    // Nothing in it has another name.
    const written = (e, types) => {
      e = ts.skipOuterExpressions(e);
      if (types.every(plain)) return true;
      types = types.filter((t) => !plain(t));
      const flat = inner(types).every(plain);
      if (ts.isArrayLiteralExpression(e)) return e.elements.every((x) => (ts.isSpreadElement(x) ? flat : written(x, inner(types))));
      return ts.isObjectLiteralExpression(e) && e.properties.every((p) => (ts.isPropertyAssignment(p) ? written(p.initializer, named(types, p.name.text)) : flat));
    };
    if (ts.isExportAssignment(decl) || hasFunction(t) || !written(made, open(t))) throw refuse("not all of it is written out in one place");
    // `types` is what `n` can be.
    const reads = (n, types) => {
      let e = n;
      while (ts.isParenthesizedExpression(e.parent) || ts.isAsExpression(e.parent) || ts.isSatisfiesExpression(e.parent) || ts.isNonNullExpression(e.parent) || ts.isTypeAssertionExpression(e.parent)) e = e.parent;
      const p = e.parent;
      if (this.modules.isWritten(e)) return false;
      // `STEPS[name](5)` can be `STEPS.push(5)`.
      if (types.every(plain)) return !((ts.isCallExpression(p) && p.expression === e) || (ts.isTaggedTemplateExpression(p) && p.tag === e));
      types = types.filter((t) => !plain(t));
      const flat = inner(types).every(plain);
      const name = ts.isPropertyAccessExpression(p) ? p.name.text : ts.isElementAccessExpression(p) && p.expression === e && ts.isStringLiteralLike(p.argumentExpression) ? p.argumentExpression.text : undefined;
      if (name !== undefined) {
        if (named(types, name).length) return reads(p, named(types, name));
        if (types.every((t) => t.k === "record" && !t.tuple) && !(name in Object.prototype)) return reads(p, [UNDEFINED]);
        if (name === "length" && !this.modules.isWritten(p)) return true;
        const call = p.parent;
        const least = { every: 3, some: 3, find: 3, findIndex: 3, filter: 3, map: 3, reduce: 4 }[name];
        if (!flat || !types.every((t) => t.k === "array") || !ts.isCallExpression(call) || call.expression !== p) return false;
        // With that many parameters, a callback gets the array itself.
        const f = least && ts.skipParentheses(call.arguments[0] ?? p);
        // Another method by this name could change the array.
        this.note(`Array.prototype.${name}`, "builtins");
        return least ? ts.isArrowFunction(f) && f.parameters.length < least && !f.parameters.some((x) => x.dotDotDotToken) : ["at", "includes", "indexOf", "slice", "concat"].includes(name);
      }
      if (ts.isElementAccessExpression(p) && p.expression === e) return reads(p, inner(types));
      // `const { max } = LIMITS[kind]`
      if (ts.isVariableDeclaration(p) && p.initializer === e && ts.isObjectBindingPattern(p.name)) {
        return p.name.elements.every((x) => !x.dotDotDotToken && !x.initializer && ts.isIdentifier(x.name) && named(types, (x.propertyName ?? x.name).text).every(plain));
      }
      if (ts.isForOfStatement(p) || ts.isSpreadElement(p)) this.note("Array.prototype[Symbol.iterator]", "builtins");
      if (ts.isForOfStatement(p) || ts.isSpreadElement(p) || ts.isSpreadAssignment(p)) return flat && p.expression === e;
      if (ts.isCallExpression(p) && ts.isPropertyAccessExpression(p.expression) && this.isGlobal(p.expression.expression, "Object")) this.note(p.expression.getText(), "builtins");
      if (ts.isCallExpression(p) && ts.isPropertyAccessExpression(p.expression) && this.isGlobal(p.expression.expression, "Object")) return p.arguments[0] === e && (p.expression.name.text === "keys" || (flat && ["values", "entries"].includes(p.expression.name.text)));
      return ts.isBinaryExpression(p) && p.operatorToken.kind === K.InKeyword && p.right === e;
    };
    const other = this.modules.names(decl).find((n) => !reads(n.parent.name === n && ts.isPropertyAccessExpression(n.parent) ? n.parent : n, open(t)));
    if (other) throw refuse(`${this.at(other)} does more than read a plain value from it`);
    // `config.rate = 2` in a file that the proof doesn't load is ordinary code, unless TypeScript or `Object.freeze` stops it.
    const fixed = frozen && inner(open(t)).every(plain);
    if (this.modules.around(decl).exported && !fixed) {
      let e = decl.initializer;
      while (ts.isParenthesizedExpression(e) || ts.isSatisfiesExpression(e)) e = e.expression;
      if (decl.type || !ts.isAsExpression(e) || !ts.isConstTypeReference(e.type)) throw refuse("it is exported, so files that this proof does not load could write to it. Add `as const`, or don't export it");
    }
    if (!fixed) this.keep(decl);
    this.checkHeld(use, decl);
  }

  /** A table or an `enum` that other code can get at without its name. */
  checkHeld(use, decl) {
    const { written: by, handed } = this.modules.around(decl);
    if (by) throw new Refuse(use, `\`${use.text}\` is a shared object, which could change between calls: ${this.at(by)} may take it from its file without an import`);
    if (handed) this.note(`nothing changes what is in \`${decl.name.text}\`, although ${this.at(handed)} hands on all that ${this.relative(decl.getSourceFile().fileName)} exports`);
  }

  /** What a member of an `enum` is: a number or a text that TypeScript knows. */
  member(node, decl) {
    const of = decl.parent;
    const use = node.expression;
    const value = this.checker.getConstantValue(decl);
    if (value === undefined) throw new Refuse(node, `\`${node.getText()}\` is only worked out when the program runs, which is not supported`);
    // `tsc` writes 0 for -0, and other tools don't. They also have their own `**`, and their own way to write a number into a text.
    const sure = (n) =>
      ts.isNumericLiteral(n) || ts.isStringLiteralLike(n) || (ts.isIdentifier(n) && this.checker.getSymbolAtLocation(n)?.valueDeclaration?.parent === of) || (ts.isParenthesizedExpression(n) && sure(n.expression)) || (ts.isPrefixUnaryExpression(n) && sure(n.operand)) ||
      (ts.isBinaryExpression(n) && n.operatorToken.kind !== ts.SyntaxKind.AsteriskAsteriskToken && sure(n.left) && sure(n.right));
    if (Object.is(value, -0) || !of.members.every((m) => !m.initializer || (sure(m.initializer) && !(ts.isBinaryExpression(m.initializer) && typeof this.checker.getConstantValue(m) === "string")))) {
      throw new Refuse(node, `the tools that compile TypeScript may not agree on what \`${node.getText()}\` is. Write its value down as a plain number or text`);
    }
    if (ambient(of)) throw new Refuse(use, `\`${use.text}\` is only declared here, so its real value is unknown`);
    if (this.checker.getSymbolAtLocation(of.name).declarations.length > 1) throw new Refuse(use, `\`${use.text}\` is declared in more than one place, which is not supported`);
    this.checkExported(use, of);
    this.checkUnchanged(use, of.getSourceFile());
    this.follow(use);
    this.checkEarly(use, of);
    this.reads(of.getSourceFile());
    const other = this.modules.names(of).find((n) => !ts.isPartOfTypeNode(n) && (!(ts.isPropertyAccessExpression(n.parent) && n.parent.expression === n) || this.modules.isWritten(n.parent)));
    if (other) throw new Refuse(use, `\`${use.text}\` is a shared object, which could change between calls: ${this.at(other)} does more than read a plain value from it`);
    this.keep(of);
    this.checkHeld(use, of);
    return value;
  }

  /** The value of a `const` that holds something plain, or a table that never changes. */
  constant(decl, use) {
    const made = ts.isExportAssignment(decl) && !decl.isExportEquals ? decl.expression : decl.initializer;
    if (!made || !(ts.isExportAssignment(decl) || (ts.isVariableDeclaration(decl) && decl.parent.flags & ts.NodeFlags.Const && ts.isIdentifier(decl.name)))) {
      throw new Refuse(use, `\`${use.text}\` is defined outside this function and is not a simple constant`);
    }
    if (ambient(decl)) throw new Refuse(use, `\`${use.text}\` is only declared here, so its real value is unknown`);
    if (this.replaced(decl.getSourceFile()).has(decl)) throw new Refuse(use, `\`${use.text}\` is replaced by something else while the program runs`);
    this.checkExported(use, decl);
    this.checkUnchanged(use, decl.getSourceFile());
    this.follow(use);
    this.checkEarly(use, decl);
    this.reads(decl.getSourceFile());
    this.resolving ??= new Set();
    if (this.resolving.has(decl)) throw new Refuse(use, `\`${use.text}\` is defined in terms of itself`);
    this.resolving.add(decl);
    try {
      const body = new Body(this, UNDEFINED);
      const frozen = ts.isCallExpression(made) && made.arguments.length === 1 && ts.isPropertyAccessExpression(made.expression) && made.expression.name.text === "freeze" && this.isGlobal(made.expression.expression, "Object");
      if (frozen) this.note("Object.freeze", "builtins");
      const text = frozen ? made.arguments[0] : made;
      const v = body.expr(text);
      body.checkRead(text);
      if (isReference(v.t)) this.checkSteady(use, decl, text, v.t, frozen);
      this.keepExport(use, decl);
      return v;
    } finally {
      this.resolving.delete(decl);
    }
  }
}

/** The core reads JSON that is nested up to 2,000 levels deep, and the function is not the outermost one. */
function checkDepth(body, fn) {
  if (depth(body) > 1900) throw new Refuse(fn, "this is nested too deeply to translate. Split it into smaller functions");
}

/** Gives every statement a line: its own, or the one of what it is in. */
function placed(body, line) {
  for (const s of body) {
    s.line ??= line;
    for (const k of ["then", "else", "body", "step"]) placed(s[k] ?? [], s.line);
  }
}

class Body {
  constructor(lowerer, result, outer, given) {
    this.lw = lowerer;
    this.id = lowerer.count++;
    // What the type parameters of the function stand for.
    this.given = given;
    this.outer = outer;
    this.captures = [];
    this.checker = lowerer.checker;
    // Nothing if it is up to the `return`s, which are kept here until all of them are known.
    this.result = result;
    this.returns = [];
    // What an assignment inside an expression does, for the front of the statement.
    this.pre = undefined;
    this.names = new Map();
    this.roots = new Map();
    // What `?.` found to be there.
    this.links = new Map();
    this.prologue = [];
    this.changed = new Set(outer?.changed);
    // Variables that a function inside this one assigns. TypeScript doesn't look there when it narrows them.
    this.outside = new Set(outer?.outside);
    this.breakable = [];
    // The parts of the code that were looked at, and whether that settles everything in them too.
    this.looked = new Map();
  }

  /** Notes that a part of the code was looked at. With `whole`, so was all that is in it, or it was left out on purpose. */
  look(node, whole = false) {
    this.looked.set(node, whole || (this.looked.get(node) ?? false));
    return node;
  }

  /**
   * Refuses the code if there is a part of it that nothing here looked at. It would be missing from the translation without a word, and no
   * test would aim at it.
   */
  checkRead(...roots) {
    const visit = (n) => {
      if (this.looked.get(n) || isErased(n)) return;
      if (!this.looked.has(n) && !HOLDS.has(n.kind)) throw new Refuse(n, `holdsup didn't read \`${n.getText().replace(/\s+/g, " ").slice(0, 60)}\`, which is a bug in holdsup`);
      ts.forEachChild(n, visit);
    };
    roots.forEach(visit);
    roots.forEach((n) => this.lw.assume(n));
  }

  fresh(name) {
    return `${name}$${this.lw.count++}`;
  }

  /** What a name stands for. A value that belongs to a function around this one comes in as one more argument. */
  find(symbol) {
    const own = this.names.get(symbol);
    if (own || !this.outer) return own;
    const far = this.outer.find(symbol);
    if (!far) return undefined;
    // The cases of a `switch` share their names, so another case could use one that never got its value.
    const around = ts.findAncestor(symbol.valueDeclaration, ts.isVariableStatement)?.parent;
    if (around && ts.isCaseOrDefaultClause(around)) {
      throw new Refuse(symbol.valueDeclaration, `\`${symbol.name}\` is used in a function, so declare it outside the \`switch\` or put the case in \`{ }\``);
    }
    if (far.t.k === "function") return far;
    const near = this.reach(far.root ?? far, symbol);
    this.names.set(symbol, near);
    return near;
  }

  /** The value that a name stands for in another body, which is not the only one with that name if a function is at work twice. */
  reach(root, symbol) {
    if (this.names.get(symbol) === root) return root;
    if (!this.roots.has(root)) {
      const near = { ...val({ var: this.fresh(symbol.name) }, root.t), unset: root.unset, captured: true, root };
      this.roots.set(root, near);
      this.captures.push({ root, symbol, name: near.e.var, t: root.t });
    }
    return this.roots.get(root);
  }

  /** Uses the value of `e` more than once without working it out more than once. */
  share(e, use) {
    if ("var" in e || "f64" in e || "int" in e || "unit" in e) return use(e);
    const name = this.fresh("tmp");
    return { let_in: name, value: e, in: use({ var: name }) };
  }

  /** Works out `e` for what it may do, throwing for example, and then gives `then`. */
  after(e, then) {
    return pure(e) ? then : { let_in: this.fresh("done"), value: e, in: then };
  }

  /** Works out values from left to right, exactly once each, for a use that may skip or reorder them. */
  settle([v, ...rest], use, done = []) {
    if (!v) return use(...done);
    if (pure(v.e)) return this.settle(rest, use, [...done, v]);
    const name = this.fresh("tmp");
    return { let_in: name, value: v.e, in: this.settle(rest, use, [...done, val({ var: name }, v.t)]) };
  }

  /** What to do with an optional value: `some` gets what is in it. */
  cases(v, some, none) {
    if (v.split) return v.split(some, none);
    return this.share(v.e, (o) => cond({ is_some: o }, some({ unwrap: o }), none));
  }

  /** What `use` makes of a text that is one of a few known ones, for each of them. */
  among(v, use) {
    if (v.t.values.length === 1) return this.after(v.e, use(v.t.values[0]));
    return this.share(v.e, (e) => v.t.values.reduceRight((rest, s) => (rest === undefined ? use(s) : cond({ is: nameOf(s), of: e }, use(s), rest)), undefined));
  }

  /** What `use` makes of an object, as the kind of object that it is. */
  either(v, use) {
    if (v.t.k !== "union") return use(v);
    return this.share(v.e, (o) => {
      const all = v.t.variants.map(([n, r]) => [n, use(val({ as: n, of: o }, r))]);
      return all.reduceRight((rest, [n, e]) => (rest === undefined || rest === e ? e : cond({ is: n, of: o }, e, rest)), undefined);
    });
  }

  /** A part that can only have one value, as that value. */
  plainly(v) {
    return v.t.k !== "only" ? v : typeof v.t.value === "boolean" ? val(this.after(v.e, v.t.value ? yes : no), BOOL) : val(this.after(v.e, num(v.t.value)), F64);
  }

  /** The same for a value that can be absent in two ways. `none` is for both of them. */
  deep(v, some, none) {
    const { core } = parts(v.t);
    if (!core) return this.after(v.e, none);
    if (v.t.k !== "option") return some(v);
    const either = v.t.of.k === "option" ? { e: this.cases(v, (e) => e, { none: toVir(core) }) } : v;
    return this.cases(either, (e) => some(val(e, core)), none);
  }

  /** Whether `v` is this kind of absent. */
  isAbsent(v, kind) {
    if (v.t.k !== "option") return v.t.k === kind ? yes : no;
    return v.t.absent === kind ? not({ is_some: v.e }) : this.cases(v, (e) => this.isAbsent(val(e, v.t.of), kind), no);
  }

  /** `v` for a read that fails if it is absent, as JavaScript does with a TypeError. */
  present(v, node) {
    const { core } = parts(v.t);
    if (v.t.k !== "option" || !core) return v;
    const none = `TypeError: ${node.getText().replace(/\s+/g, " ").slice(0, 40)} is ${v.t.absent}`;
    const x = val({ var: "x" }, v.t);
    const of = v.t.of.k === "option" ? { e: this.cases(x, (e) => e, { none: toVir(core) }) } : x;
    return this.helper("present", node, [["x", v]], core, [{ let: "of", type: { option: toVir(core) }, value: of.e }, { if: { is_some: { var: "of" } }, then: [{ return: { unwrap: { var: "of" } } }], else: [{ fail: "throw", msg: none }] }]);
  }

  tsType(node) {
    return fromTs(this.checker, this.checker.getTypeAtLocation(node), node, this.given);
  }

  /** `open` is the type of what the parameter is given, for one whose own type doesn't say enough. */
  parameter(p, open) {
    this.look(p);
    if (p.dotDotDotToken) throw new Refuse(p, "rest parameters are not supported yet");
    if (p.name.kind === K.Identifier && p.name.text === "this") throw new Refuse(p, "`this` is not supported");
    let t = open ?? fromTs(this.checker, this.checker.getTypeAtLocation(p), p, this.given);
    const name = this.fresh(ts.isIdentifier(p.name) ? p.name.text : "arg");
    let v = val({ var: name }, t);
    if (p.initializer && !(open && !parts(open).undefined)) {
      // Callers may leave it out, and then the default is worked out on every call.
      const given = val({ var: name }, this.join(t, UNDEFINED, p));
      const inner = given.t.k === "option" ? given.t.of : undefined;
      const other = this.expr(p.initializer, inner);
      // The default can be missing too.
      t = inner && !parts(other.t).undefined ? inner : inner ? given.t : other.t;
      // Its own type says no more than that it is a string.
      if (open && t === inner && isString(inner) && isString(other.t)) t = this.join(inner, other.t, p);
      v = val(inner ? this.cases(given, (e) => this.coerce(val(e, inner), t, p), this.coerce(other, t, p)) : other.e, t);
      this.bind(p.name, v);
      t = given.t;
    } else {
      // A default that every caller replaces never runs.
      if (p.initializer) this.look(p.initializer, true);
      if (p.questionToken && !open) t = this.join(t, UNDEFINED, p);
      this.bind(p.name, val({ var: name }, t), undefined, true);
    }
    return { name, t };
  }

  /** Gives the names in a pattern their values. `parts` holds the fields when the whole is not a single value. */
  bind(pattern, v, parts, direct = false) {
    if (ts.isIdentifier(pattern)) {
      const symbol = this.checker.getSymbolAtLocation(pattern);
      if (v.t.k === "function") {
        this.names.set(symbol, val({ unit: true }, v.t));
        return;
      }
      if (parts || direct) {
        this.names.set(symbol, { ...v, parts, param: true });
        return;
      }
      const name = this.fresh(pattern.text);
      this.prologue.push({ let: name, type: toVir(v.t), value: v.e });
      this.names.set(symbol, { ...val({ var: name }, v.t), param: true });
      return;
    }
    if (!ts.isObjectBindingPattern(pattern) && !ts.isArrayBindingPattern(pattern)) throw new Refuse(pattern, "this pattern is not supported");
    // Nothing would read what is taken apart, or fail if it is missing.
    if (pattern.elements.every(ts.isOmittedExpression)) throw new Refuse(pattern, "an empty pattern is not supported");
    // Each name reads from it, but it is only worked out once.
    const place = (e) => "var" in e || ("field" in e && place(e.of));
    if (!parts && ["record", "union", "array"].includes(v.t.k) && !place(v.e)) {
      const name = this.fresh("part");
      this.prologue.push({ let: name, type: toVir(v.t), value: v.e });
      v = val({ var: name }, v.t);
    }
    pattern.elements.forEach((el, i) => {
      this.look(el);
      if (ts.isOmittedExpression(el)) return;
      if (el.dotDotDotToken && !parts && ts.isIdentifier(el.name) && (ts.isArrayBindingPattern(pattern) ? v.t.k === "array" : v.t.k === "record" && !v.t.tuple)) {
        const taken = pattern.elements.map((x) => (x.propertyName ?? x.name)?.text);
        const left = v.t.k === "array" ? v.t : { ...v.t, fields: v.t.fields.filter((f) => !taken.slice(0, i).includes(f[0])) };
        if (left.fields?.length === 0) throw new Refuse(el, "an empty object is not supported yet");
        const copy = () => this.helper("rest", el, [["xs", v]], left, [list(left), ...walk(left.of, int(i), { push: "out", value: { var: "item" } }), { return: { var: "out" } }]).e;
        const name = this.fresh(el.name.text);
        // It is always a new array or object, so this function can change it.
        this.prologue.push({ let: name, type: toVir(left), value: left.fields ? { record: left.fields.map(([n]) => [n, { field: n, of: v.e }]) } : i ? copy() : v.e });
        this.names.set(this.checker.getSymbolAtLocation(el.name), { ...val({ var: name }, left), owned: true });
        return;
      }
      if (el.dotDotDotToken) throw new Refuse(el, `\`${el.getText()}\` in a pattern is not supported yet. Read what you need of it by its name or its place`);
      if (el.propertyName && ts.isComputedPropertyName(el.propertyName)) throw new Refuse(el, "a computed name in a pattern is not supported yet");
      if (v.t.k === "union" && ts.isObjectBindingPattern(pattern)) {
        this.bind(el.name, this.otherwise(el, this.field(v, (el.propertyName ?? el.name).text, el)));
        return;
      }
      if (v.t.k === "array" && ts.isArrayBindingPattern(pattern)) {
        this.bind(el.name, this.otherwise(el, this.item(v.t, v.e, num(i))));
        return;
      }
      if (v.t.k !== "record" || v.t.tuple !== ts.isArrayBindingPattern(pattern)) throw new Refuse(el, `\`${show(v.t)}\` can't be taken apart this way yet`);
      const key = v.t.tuple ? String(i) : (el.propertyName ?? el.name).text;
      const field = v.t.fields.find((f) => f[0] === key);
      if (!field) throw new Refuse(el, `there is no \`${key}\` here`);
      this.bind(el.name, this.otherwise(el, parts?.get(key) ?? val({ field: key, of: v.e }, readType(field[1]))));
    });
  }

  /** `v`, or the default value in a pattern if it is `undefined`. */
  otherwise(el, v) {
    if (!el.initializer) return v;
    const { core, ...absent } = parts(v.t);
    if (!absent.undefined) {
      this.look(el.initializer, true);
      return v;
    }
    // `null` is a value of its own here.
    const there = core || absent.null ? whole({ core, null: absent.null }) : undefined;
    const other = this.expr(el.initializer, there);
    if (!there) return val(this.after(v.e, other.e), other.t);
    const t = this.join(there, other.t, el);
    return val(this.cases(v, (e) => this.coerce(val(e, there), t, el), this.coerce(other, t, el)), t);
  }

  /** A function body: a block, or an arrow function's single expression. */
  whole(body) {
    const line = this.line(body);
    this.findChanged(body);
    let out;
    if (!ts.isBlock(body)) {
      const [pre, each] = this.apart(() => this.forEach(body) ?? this.expr(body, this.result));
      const last = Array.isArray(each) ? this.give(MISSING, body) : this.give(each, body);
      last.line = line;
      out = [...pre, ...(Array.isArray(each) ? each : []), last];
    } else {
      this.hoist(body);
      out = this.block(body.statements);
      if (!ends(out)) out.push(!this.result || parts(this.result).undefined ? this.give(MISSING, body) : { gap: "the function can end without returning a value", line });
    }
    if (!this.result) {
      const t = this.returns.map((r) => r[1].t).reduce((a, b) => this.join(a, b, body), this.returns[0]?.[1].t ?? UNDEFINED);
      if (hasFunction(t)) throw new Refuse(body, "a function that returns a function is not supported yet");
      this.result = t;
      for (const [r, v, node] of this.returns) r.return = this.coerce(v, t, node);
    }
    return out;
  }

  /** Functions can be called before the line that they are on. */
  hoist(body) {
    for (const s of body.statements) if (ts.isFunctionDeclaration(s) && s.body && this.lw.declaration(s.name).decl === s) this.names.set(this.checker.getSymbolAtLocation(s.name), this.lw.value(s, this));
  }

  /** A `return` with this value. */
  give(v, node) {
    if (this.result) return { return: this.coerce(v, this.result, node) };
    const r = { return: undefined };
    this.returns.push([r, v, node]);
    return r;
  }

  line(node) {
    return this.lw.place(node).line;
  }

  /** Finds locals whose contents change, so that sharing them can be refused. A change that this doesn't find is refused by `assign` and `owned`. */
  findChanged(root) {
    const visit = (n, inside) => {
      const place = written(n) ?? (ts.isCallExpression(n) && ts.isPropertyAccessExpression(n.expression) && MUTATORS.has(n.expression.name.text) ? n.expression : undefined);
      const root = place && rootIdentifier(place);
      if (root && root !== place) this.changed.add(this.checker.getSymbolAtLocation(root));
      else if (root && inside) this.outside.add(this.checker.getSymbolAtLocation(root));
      ts.forEachChild(n, (c) => visit(c, inside || ts.isFunctionLike(n)));
    };
    visit(root, false);
  }

  // Statements

  block(statements) {
    const out = [];
    for (const s of statements) {
      const line = this.line(s);
      const made = this.statement(s);
      for (const m of made) m.line ??= line;
      out.push(...made);
      // What follows can't run, and may not even make sense to the type checker.
      if (made.some((m) => "return" in m || "fail" in m || "gap" in m || "break" in m || "continue" in m)) {
        statements.slice(statements.indexOf(s) + 1).forEach((s) => this.look(s, true));
        break;
      }
    }
    return out;
  }

  body(s) {
    return this.block(ts.isBlock(s) ? s.statements : [s]);
  }

  /** What `make` gives, and what has to happen before that. */
  apart(make) {
    const outer = this.pre;
    this.pre = [];
    try {
      const made = make();
      return [this.pre, made];
    } finally {
      this.pre = outer;
    }
  }

  statement(s) {
    const [pre, made] = this.apart(() => this.plain(s));
    return [...pre, ...made];
  }

  /** A loop that works out its condition each time around. */
  loop(condition, body, step) {
    const [pre, c] = this.apart(() => (condition ? this.condition(condition) : yes));
    const out = pre.length ? { while: yes, body: [...pre, { if: c, then: [], else: [{ break: true }] }, ...body()] } : { while: c, body: body() };
    return step ? { ...out, step: step() } : out;
  }

  plain(s) {
    // A function is read where it is called.
    this.look(s, ts.isFunctionDeclaration(s));
    switch (s.kind) {
      case K.Block:
        return this.block(s.statements);
      case K.EmptyStatement:
      case K.FunctionDeclaration:
      case K.InterfaceDeclaration:
      case K.TypeAliasDeclaration:
        return [];
      case K.VariableStatement:
        return this.declarations(s.declarationList);
      case K.ExpressionStatement:
        return this.effect(s.expression);
      case K.IfStatement: {
        const c = this.condition(s.expression);
        // A branch that never runs may make no sense for the values that there are.
        if (c === yes) {
          if (s.elseStatement) this.look(s.elseStatement, true);
          return this.body(s.thenStatement);
        }
        const other = () => (s.elseStatement ? this.body(s.elseStatement) : []);
        if (c === no) this.look(s.thenStatement, true);
        return c === no ? other() : [{ if: c, then: this.body(s.thenStatement), else: other() }];
      }
      case K.ReturnStatement: {
        if (!this.inline) return [this.give(s.expression ? this.expr(s.expression, this.result) : MISSING, s.expression ?? s)];
        if (this.breakable.slice(this.inline.depth).includes("loop")) throw new Refuse(s, "`return` from a loop inside `.forEach()` is not supported yet");
        // `.forEach()` drops the value, but not what working it out changes.
        return [...(s.expression ? this.effect(s.expression) : []), { continue: true }];
      }
      case K.ThrowStatement:
        this.checkThrown(this.look(s.expression, true));
        return [{ fail: "throw", msg: throwMessage(s.expression) }];
      case K.WhileStatement:
        return [this.loop(s.expression, () => this.loopBody(s.statement))];
      case K.DoStatement: {
        const first = this.fresh("first");
        const [pre, c] = this.apart(() => this.condition(s.expression));
        if (pre.length) throw new Refuse(s.expression, "an assignment in the condition of `do ... while` is not supported yet");
        const again = { or: [{ var: first }, c] };
        return [
          { let: first, type: "bool", value: yes },
          { while: again, body: [{ set: first, value: no }, ...this.loopBody(s.statement)] },
        ];
      }
      case K.ForStatement: {
        if (s.initializer) this.checkRounds(s.initializer);
        const init = !s.initializer ? [] : ts.isVariableDeclarationList(s.initializer) ? this.declarations(s.initializer) : this.effect(s.initializer);
        return [...init, this.loop(s.condition, () => this.loopBody(s.statement), () => (s.incrementor ? this.apart(() => this.effect(s.incrementor)).flat() : []))];
      }
      case K.ForOfStatement:
        return this.forOf(s);
      case K.ForInStatement:
        throw new Refuse(s, ORDER);
      case K.BreakStatement:
      case K.ContinueStatement: {
        if (s.label) throw new Refuse(s, "labels are not supported yet");
        if (s.kind === K.BreakStatement && this.breakable.at(-1) === "switch") throw new Refuse(s, "`break` from the middle of a `switch` case is not supported yet");
        return [s.kind === K.BreakStatement ? { break: true } : { continue: true }];
      }
      case K.SwitchStatement:
        return this.switch(s);
      default:
        throw new Refuse(s, `${NAMES[s.kind] ?? `\`${K[s.kind]}\``} is not supported yet`);
    }
  }

  /** Every round of `for (let i = ...)` gets an `i` of its own, but a function that is made up there keeps the first one. Its type can't show that, as in `f: any = () => i`. */
  checkRounds(list) {
    if (!ts.isVariableDeclarationList(list) || list.flags & ts.NodeFlags.Const) return;
    const ofLoop = (id) => {
      const symbol = ts.isShorthandPropertyAssignment(id.parent) ? this.checker.getShorthandAssignmentValueSymbol(id.parent) : this.checker.getSymbolAtLocation(id);
      return symbol?.declarations?.some((d) => ts.findAncestor(d, (n) => ts.isVariableDeclarationList(n) || ts.isFunctionLike(n) || ts.isClassLike(n)) === list);
    };
    const visit = (n, inside) => {
      if (inside && ts.isIdentifier(n) && ofLoop(n)) throw new Refuse(n, `every round of this loop has a new \`${n.text}\`, but a function that is made here keeps the first one, which is not supported. Make the function in the loop`);
      ts.forEachChild(n, (c) => visit(c, inside || ts.isFunctionLike(n) || ts.isClassLike(n)));
    };
    visit(list, false);
  }

  /** What is thrown isn't followed, so nothing in it may run forever. */
  checkThrown(e, seen = new Set()) {
    const complex = (n) => new Refuse(n, "working out what to throw is too complex to follow");
    const library = (decls) => decls.length > 0 && decls.every((d) => this.lw.program.isSourceFileDefaultLibrary(d.getSourceFile()));
    const visit = (n) => {
      if (ts.isPartOfTypeNode(n)) return;
      if (ts.isIdentifier(n) && ts.isExpressionNode(n) && (this.checker.getSymbolAtLocation(n)?.flags ?? 0) & ts.SymbolFlags.Alias) this.lw.follow(n);
      if (ts.isIterationStatement(n, false) || ts.isTaggedTemplateExpression(n) || ts.isAwaitExpression(n) || ts.isYieldExpression(n) || ts.isSpreadElement(n)) throw complex(e);
      if (ts.isCallExpression(n) || ts.isNewExpression(n)) {
        const id = ts.isPropertyAccessExpression(n.expression) ? n.expression.name : n.expression;
        const { decls } = id.kind === K.SuperKeyword ? { decls: [] } : this.lw.declaration(id);
        const known = library(decls) && (ts.isNewExpression(n) ? /Error$/ : HARMLESS).test(id.text);
        const own = ts.isNewExpression(n) && decls.length === 1 && ts.isClassDeclaration(decls[0]) && !seen.has(decls[0]) ? decls[0] : undefined;
        if (own) this.lw.assume(own);
        if (own) this.checkThrown(own, seen.add(own));
        else if (!known && id.kind !== K.SuperKeyword) throw new Refuse(n, "calling a function to work out what to throw is not supported yet");
      }
      // A function or an object with its own `toString` could be called by whatever it is given to.
      if (ts.isFunctionLike(n) && !ts.isConstructorDeclaration(n) && !ts.isClassDeclaration(n.parent)) throw complex(e);
      if ((ts.isIdentifier(n) || ts.isPropertyAccessExpression(n) || ts.isElementAccessExpression(n)) && ts.isExpressionNode(n)) {
        const { decl, decls } = this.lw.declaration(ts.isPropertyAccessExpression(n) ? n.name : n);
        const made = ([K.CallExpression, K.NewExpression].includes(n.parent.kind) && n.parent.expression === n) || ts.isHeritageClause(n.parent.parent);
        if (decl && ts.isAccessor(decl)) throw new Refuse(e, "calling a function to work out what to throw is not supported yet");
        if (!made && !library(decls) && !this.find(this.checker.getSymbolAtLocation(n))?.t && !plainData(this.checker, this.checker.getTypeAtLocation(n))) throw complex(e);
        if (!made && library(decls) && this.checker.getTypeAtLocation(n).getCallSignatures().length && !ts.isPropertyAccessExpression(n.parent)) throw complex(e);
      }
      if (ts.isHeritageClause(n) && ts.isClassDeclaration(n.parent)) {
        for (const { expression } of n.types) {
          const { decl, decls } = this.lw.declaration(expression);
          if (decl && ts.isClassDeclaration(decl)) this.lw.assume(decl);
          if (decl && ts.isClassDeclaration(decl) && !seen.has(decl)) this.checkThrown(decl, seen.add(decl));
          else if (!library(decls)) throw complex(e);
        }
      }
      ts.forEachChild(n, visit);
    };
    visit(e);
  }

  loopBody(s) {
    this.breakable.push("loop");
    const out = this.body(s);
    this.breakable.pop();
    return out;
  }

  /**
   * Refuses a `var` that could differ from a `let`: one that is used before its line, outside of its block or by a function that is there from
   * the start, that is declared twice, or that keeps its value from one round of a loop to the next.
   */
  checkVar(list) {
    const refuse = (n, why) => new Refuse(n, `\`var\` is only supported where it does the same as \`let\`, and ${why}. Use \`let\` or \`const\``);
    const home = list.parent.parent;
    const loop = (ts.isForStatement(list.parent) || ts.isForOfStatement(list.parent)) && list.parent;
    if (!loop && !(ts.isVariableStatement(list.parent) && ts.isBlock(home))) throw refuse(list, "this one is in a place where that is hard to tell");
    const fn = ts.findAncestor(list, ts.isFunctionLike);
    const names = (n) => (ts.isIdentifier(n) ? [n] : n.elements.flatMap((e) => (e.name ? names(e.name) : [])));
    for (const d of list.declarations) {
      if (!d.initializer && home !== fn?.body && !ts.isForOfStatement(list.parent)) throw refuse(d, `\`${d.name.getText()}\` has no value here, so in a loop it would keep the last one`);
      for (const id of names(d.name)) {
        const symbol = this.checker.getSymbolAtLocation(id);
        if (symbol.declarations.length > 1) throw refuse(id, `\`${id.text}\` is declared more than once`);
        const visit = (n, inner) => {
          if (ts.isIdentifier(n) && n !== id && this.lw.modules.symbol(n) === symbol) {
            if (n.pos < d.end) throw refuse(n, `\`${n.text}\` is used before its value is there`);
            if (n.end > (loop || home).end) throw refuse(n, `\`${n.text}\` is used outside of the block that it is declared in`);
            if (inner) throw refuse(n, `\`${n.text}\` is used by a function inside this one`);
          }
          ts.forEachChild(n, (c) => visit(c, inner || (n !== fn && ts.isFunctionLike(n) && (loop || home !== fn.body || ts.isFunctionDeclaration(n)))));
        };
        visit(fn, false);
      }
    }
  }

  declarations(list) {
    if (!(list.flags & ts.NodeFlags.BlockScoped)) this.checkVar(list);
    if ((list.flags & ts.NodeFlags.Using) === ts.NodeFlags.Using) throw new Refuse(list, "`using` is not supported");
    const out = [];
    for (const d of list.declarations) {
      const line = this.line(d);
      // Another name for `Math.max` is looked up where it is used.
      if (ts.isIdentifier(d.name) ? this.lw.builtin(d.name) : ts.isObjectBindingPattern(d.name) && d.name.elements.length > 0 && d.name.elements.every((e) => ts.isIdentifier(e.name) && this.lw.builtin(e.name))) {
        this.look(d, true);
        continue;
      }
      this.look(d);
      if (!ts.isIdentifier(d.name)) {
        const [pre, v] = this.apart(() => this.expr(d.initializer));
        const whole = this.fresh("whole");
        out.push(...pre, { let: whole, type: toVir(v.t), value: v.e, line });
        const outer = this.prologue;
        this.prologue = out;
        this.bind(d.name, val({ var: whole }, v.t));
        this.prologue = outer;
        continue;
      }
      const symbol = this.checker.getSymbolAtLocation(d.name);
      const name = this.fresh(d.name.text);
      const init = d.initializer && (list.flags & ts.NodeFlags.Const) !== 0 && ts.skipParentheses(d.initializer);
      if (init && (ts.isArrowFunction(init) || ts.isFunctionExpression(init))) {
        if (ts.isCaseOrDefaultClause(list.parent.parent)) throw new Refuse(d, "a function in a `case` is not supported. Put the case in `{ }`");
        this.names.set(symbol, this.lw.value(this.look(init, true), this));
        continue;
      }
      if (d.exclamationToken) throw new Refuse(d, "`!` can hide a missing value, so it is not supported on a declaration");
      if (!d.initializer) {
        // TypeScript only allows reading it once it has been assigned, but believes types that can be wrong.
        const t = this.textType(d.name) ?? this.grown(d) ?? this.tsType(d.name);
        const missing = !!parts(t).undefined && t.k === "option";
        const kept = missing ? t : option(t, "undefined");
        out.push({ let: name, type: toVir(kept), value: { none: toVir(kept.of) }, line });
        this.names.set(symbol, { ...val({ var: name }, kept), unset: !missing });
        continue;
      }
      const known = this.softType(d.name);
      const constant = (list.flags & ts.NodeFlags.Const) !== 0;
      // Which texts it can be is only sure for one that never changes.
      const texts = known || (constant && !this.changed.has(symbol)) ? undefined : this.textType(d.name);
      const [pre, v] = this.apart(() => this.expr(d.initializer, known ?? texts ?? this.grown(d)));
      out.push(...pre);
      let t = v.t;
      if (t.k === "function" && constant) {
        if (!pure(v.e)) out.push({ eval: v.e, line });
        this.names.set(symbol, val({ unit: true }, t));
        continue;
      }
      if (texts || ((d.type || !constant) && !(constant && !known && this.textType(d.name)))) {
        // `const x = xs[i]` may be undefined although TypeScript says otherwise. Keep that.
        const { core, ...absent } = parts(v.t);
        t = whole({ ...parts(texts || (!d.type && known) || (this.checker.getTypeAtLocation(d.name).flags & ts.TypeFlags.Any ? v.t : this.tsType(d.name))), ...absent });
      }
      out.push({ let: name, type: toVir(t), value: this.coerce(v, t, d.initializer), line });
      this.names.set(symbol, { ...val({ var: name }, t), owned: isFresh(d.initializer) });
    }
    return out;
  }

  /** The type of an array that starts empty, or of a variable without a value and a type, going by the places where it is used. A wrong guess is safe: every item is still fitted to it. */
  grown(d) {
    if (d.initializer ? !ts.isArrayLiteralExpression(d.initializer) || d.initializer.elements.length : d.type) return undefined;
    const symbol = this.checker.getSymbolAtLocation(d.name);
    const find = (n) => (ts.isIdentifier(n) && n !== d.name && this.checker.getSymbolAtLocation(n) === symbol && (this.softType(n) ?? this.textType(n))) || ts.forEachChild(n, find);
    return find(ts.findAncestor(d, ts.isFunctionLike) ?? d);
  }

  softType(node) {
    try {
      return this.tsType(node);
    } catch (e) {
      if (e instanceof Refuse) return undefined;
      throw e;
    }
  }

  /** The type of something with strings in it that can be any. */
  textType(node) {
    try {
      return fromTs(this.checker, this.checker.getTypeAtLocation(node), node, new Map([...(this.given ?? []), ["string", TEXT]]));
    } catch (e) {
      if (e instanceof Refuse) return undefined;
      throw e;
    }
  }

  forOf(s) {
    if (s.awaitModifier) throw new Refuse(s, "`for await` is not supported");
    if (!ts.isVariableDeclarationList(s.initializer)) throw new Refuse(s.initializer, "declare the loop variable in the loop, as in `for (const x of xs)`");
    if (!(s.initializer.flags & ts.NodeFlags.BlockScoped)) this.checkVar(s.initializer);
    const { name } = this.look(s.initializer.declarations[0]);
    const of = this.entries(s.expression, name);
    if (of) this.lw.method("entries", { k: "array" });
    if (of) return this.each(s, of, this.expr(of), [name.elements[1]?.name, name.elements[0].name], () => this.loopBody(s.statement));
    return this.each(s, s.expression, this.expr(s.expression), [name], () => this.loopBody(s.statement));
  }

  /** The array in `for (const [i, x] of xs.entries())`, if that is what it is. */
  entries(node, name) {
    const e = ts.skipParentheses(node);
    if (!ts.isCallExpression(e) || e.arguments.length || !ts.isPropertyAccessExpression(e.expression) || ts.isOptionalChain(e) || e.expression.name.text !== "entries") return undefined;
    if (!ts.isArrayBindingPattern(name) || name.elements.length > 2 || name.elements.some((x) => x.dotDotDotToken || x.initializer) || name.elements.every(ts.isOmittedExpression)) return undefined;
    this.look(this.look(e).expression);
    name.elements.forEach((x) => this.look(x));
    return e.expression.expression;
  }

  /** A loop over an array. `names` are for the item, its index and the array. */
  each(s, of, list, names, body) {
    let xs = this.present(list, of);
    // The characters of a text, which can be of two units. They have no numbers: a text has no `entries`.
    const text = isString(xs.t) && names.length === 1;
    if (text) xs = val(this.coerce(xs, TEXT, of), TEXT);
    if (xs.t.k !== "array" && !text) throw new Refuse(of, `looping over \`${show(xs.t)}\` is not supported yet`);
    if (this.isChanged(of)) throw new Refuse(of, "looping over an array that this function changes is not supported yet");
    const [all, i] = [this.fresh("all"), this.fresh("i")];
    const values = [text ? val(character({ var: all }, { var: i }), TEXT) : val({ index: { var: i }, of: { var: all } }, xs.t.of), val(op("int.to_f64", { var: i }), F64), val({ var: all }, xs.t)];
    const outer = this.prologue;
    this.prologue = [];
    names.forEach((name, n) => {
      if (!name) return;
      const item = this.fresh(ts.isIdentifier(name) ? name.text : "item");
      this.prologue.push({ let: item, type: toVir(values[n].t), value: values[n].e, line: this.line(s) });
      if (ts.isIdentifier(name)) this.names.set(this.checker.getSymbolAtLocation(name), val({ var: item }, values[n].t));
      else this.bind(name, val({ var: item }, values[n].t));
    });
    const start = this.prologue;
    this.prologue = outer;
    return [
      { let: all, type: toVir(xs.t), value: xs.e },
      { let: i, type: "int", value: int(0) },
      {
        while: op("int.lt", { var: i }, { len: { var: all } }),
        body: [...start, ...body(values)],
        step: [{ set: i, value: op("int.add", { var: i }, text ? cond(pair({ var: all }, { var: i }), int(2), int(1)) : int(1)) }],
      },
    ];
  }

  /** `xs.forEach(f)` as a loop, so that a function written there can change what is around it. */
  forEach(node) {
    const e = ts.skipParentheses(node);
    const f = ts.isCallExpression(e) && !ts.isOptionalChain(e) && ts.isPropertyAccessExpression(e.expression) && e.expression.name.text === "forEach" ? e.expression.expression : undefined;
    if (!f || e.arguments.length !== 1 || ts.isSpreadElement(e.arguments[0])) return undefined;
    const [pre, xs] = this.apart(() => this.present(this.expr(f), f));
    if (xs.t.k !== "array") return undefined;
    this.lw.method("forEach", xs.t);
    if (pre.length) throw new Refuse(f, "an assignment inside an expression is not supported here. Make it a statement of its own");
    const fn = ts.skipParentheses(e.arguments[0]);
    this.look(this.look(e).expression);
    if (!ts.isArrowFunction(fn) && !ts.isFunctionExpression(fn)) {
      const g = this.expr(fn);
      return this.each(e, f, xs, [], ([x, i]) => [{ eval: this.run(g, [val(x.e, x.t), i, val({ var: x.e.of.var }, xs.t)], e).e }]);
    }
    const odd = fn.asteriskToken || ts.getCombinedModifierFlags(fn) & ts.ModifierFlags.Async || fn.name || fn.typeParameters || fn.parameters.length > 3 || fn.parameters.some((p) => p.initializer || p.dotDotDotToken || p.name.text === "this");
    if (odd) throw new Refuse(fn, "only a plain function is supported in `.forEach()`");
    const outer = this.inline;
    this.look(fn);
    return this.each(e, f, xs, fn.parameters.map((p) => this.look(p).name), () => {
      this.breakable.push("loop");
      this.inline = { depth: this.breakable.length };
      try {
        if (!ts.isBlock(fn.body)) return this.apart(() => this.effect(fn.body)).flat();
        this.hoist(fn.body);
        return this.block(fn.body.statements);
      } finally {
        this.inline = outer;
        this.breakable.pop();
      }
    });
  }

  switch(s) {
    const on = this.expr(s.expression);
    const name = this.fresh("on");
    const value = val({ var: name }, on.t);
    const groups = [];
    let labels = [];
    const clauses = s.caseBlock.clauses;
    clauses.forEach((c, n) => {
      const last = n === clauses.length - 1;
      labels.push(c);
      if (c.statements.length === 0 && !last) return;
      let body = [...(c.statements.length === 1 && ts.isBlock(c.statements[0]) ? c.statements[0].statements : c.statements)];
      const end = body.at(-1);
      if (end && ts.isBreakStatement(end) && !end.label) body = body.filter((s) => s !== this.look(end));
      else if (!last && !(end && [K.ReturnStatement, K.ThrowStatement, K.ContinueStatement].includes(end.kind)) && !alwaysLeaves(body)) {
        throw new Refuse(c, "a `case` that runs on into the next one is not supported yet");
      }
      const isDefault = labels.some(ts.isDefaultClause);
      // It only counts if nothing else fits, wherever it is. But a value next to it comes before the ones below.
      if (isDefault && !last && labels.length > 1) throw new Refuse(c, "`default` together with a `case` is only supported at the end");
      groups.push({ labels, body, isDefault });
      labels = [];
    });
    this.breakable.push("switch");
    let out = [];
    for (const g of groups.sort((a, b) => a.isDefault - b.isDefault).reverse()) {
      const body = this.block(g.body);
      if (g.isDefault) {
        // The other labels here change nothing, but they are still worked out.
        const others = g.labels.filter(ts.isCaseClause).map((l) => this.expr(l.expression).e);
        out = [...others.filter((e) => !pure(e)).map((e) => ({ eval: e })), ...body];
        continue;
      }
      const test = g.labels.map((l) => this.equal(value, this.expr(l.expression), l)).reduce((a, b) => ({ or: [a, b] }));
      out = [{ if: test, then: body, else: out }];
    }
    this.breakable.pop();
    return [{ let: name, type: toVir(on.t), value: on.e }, ...out];
  }

  /** An expression used for what it does. */
  effect(e) {
    this.look(e);
    if (ts.isParenthesizedExpression(e)) return this.effect(e.expression);
    if (ts.isBinaryExpression(e) && e.operatorToken.kind === K.CommaToken) return [...this.effect(e.left), ...this.effect(e.right)];
    if (ts.isBinaryExpression(e) && e.operatorToken.kind === K.EqualsToken) return this.assign(e, () => this.expr(e.right, this.softType(e.left)));
    if (ts.isBinaryExpression(e) && LAZY_ASSIGNMENT.has(e.operatorToken.kind)) {
      if (!ts.isIdentifier(written(e))) throw new Refuse(e, `\`${e.operatorToken.getText()}\` is only supported for a variable`);
      const old = this.expr(e.left);
      const set = this.apart(() => this.assign(e, () => this.expr(e.right, this.softType(e.left)))).flat();
      const kind = e.operatorToken.kind;
      const when = kind === K.QuestionQuestionEqualsToken ? this.deep(old, () => no, yes) : kind === K.BarBarEqualsToken ? not(this.truthy(old, e)) : this.truthy(old, e);
      return [{ if: when, then: set, else: [] }];
    }
    if (ts.isBinaryExpression(e) && COMPOUND[e.operatorToken.kind]) {
      const kind = COMPOUND[e.operatorToken.kind];
      return this.assign(e, () => this.binary(kind, e.left, e.right, e));
    }
    if (written(e)) {
      return this.assign(e, () => {
        const v = this.expr(e.operand);
        const by = e.operator === K.PlusPlusToken ? "add" : "sub";
        return v.t.k === "int" ? val(op(`int.${by}`, v.e, int(1)), INT) : val(op(`f64.${by}`, this.number(v, e.operand), num(1)), F64);
      });
    }
    if (ts.isCallExpression(e) && ts.isPropertyAccessExpression(e.expression) && e.expression.name.text === "push") {
      const of = this.owned(this.look(e.expression).expression);
      if (of.t.k !== "array") throw new Refuse(e, "`push` is only supported on arrays");
      if (e.arguments.some(ts.isSpreadElement)) {
        const more = this.gather(e, e.arguments, of.t);
        const [all, i] = [this.fresh("all"), this.fresh("i")];
        return [
          { let: all, type: toVir(of.t), value: more.e },
          { let: i, type: "int", value: int(0) },
          { while: op("int.lt", { var: i }, { len: { var: all } }), body: [{ push: of.e.var, value: { index: { var: i }, of: { var: all } } }], step: [{ set: i, value: op("int.add", { var: i }, int(1)) }] },
        ];
      }
      const items = e.arguments.map((a) => this.coerce(this.expr(a, of.t.of), of.t.of, a));
      if (items.length < 2) return items.map((value) => ({ push: of.e.var, value }));
      // Every item is worked out before the first one is added.
      const names = items.map(() => this.fresh("item"));
      return [...items.map((value, i) => ({ let: names[i], type: toVir(of.t.of), value })), ...names.map((n) => ({ push: of.e.var, value: { var: n } }))];
    }
    if (isSplice(e)) return this.spliced(e).made;
    if (ts.isCallExpression(e) && ts.isPropertyAccessExpression(e.expression) && ["sort", "reverse"].includes(e.expression.name.text) && ts.isIdentifier(e.expression.expression) && this.find(this.checker.getSymbolAtLocation(e.expression.expression))?.owned) {
      const of = this.owned(this.look(e.expression).expression);
      const name = e.expression.name.text;
      if (of.t.k !== "array") throw new Refuse(e, `\`${name}\` is only supported on arrays`);
      return [{ set: of.e.var, value: this.arrayMethod(name, { ...val(of.e, of.t), kept: true }, e).e }];
    }
    return this.forEach(e) ?? [{ eval: this.expr(e).e }];
  }

  /** `xs.splice(from, count, ...items)`: the new array, and with `wanted` the one of what was taken out, under a name of its own. */
  spliced(e, wanted) {
    const of = this.owned(this.look(e.expression).expression);
    if (of.t.k !== "array") throw new Refuse(e, "`splice` is only supported on arrays");
    const [from, count, ...items] = e.arguments;
    if (!from || e.arguments.some(ts.isSpreadElement)) throw new Refuse(e, "`splice` is only supported with a place and with items that are written out");
    const params = [["xs", of], ["from", val(this.number(this.expr(from), from), F64)], ["count", val(count ? this.number(this.expr(count), count) : num(Infinity), F64)]];
    items.forEach((x, k) => params.push([`x${k}`, val(this.coerce(this.expr(x, of.t.of), of.t.of, x), of.t.of)]));
    const names = params.map(([n, v]) => [this.fresh(n), v]);
    const again = params.map(([n], k) => [n, val(k ? { var: names[k][0] } : of.e, params[k][1].t)]);
    const length = op("int.to_f64", { len: { var: "xs" } });
    const [start, end, i] = ["start", "end", "i"].map((n) => ({ var: n }));
    const size = this.share(op("int.add", start, this.count({ var: "count" })), (last) => cond(op("int.lt", last, start), start, cond(op("int.lt", { len: { var: "xs" } }, last), { len: { var: "xs" } }, last)));
    const places = [{ let: "start", type: "int", value: this.place({ var: "from" }, length) }, { let: "end", type: "int", value: size }];
    const within = { and: [op("int.le", start, i), op("int.lt", i, end)] };
    const keep = { push: "out", value: { var: "item" } };
    const put = items.map((_, k) => ({ push: "out", value: { var: `x${k}` } }));
    const make = (label, ...body) => this.helper(label, e, again, of.t, [list(of.t), ...places, ...body, { return: { var: "out" } }]).e;
    const removed = wanted && this.fresh("removed");
    const at = (when) => (put.length ? [{ if: when, then: put, else: [] }] : []);
    return {
      removed: val({ var: removed }, of.t),
      made: [
        ...names.slice(1).map(([n, v]) => ({ let: n, type: toVir(v.t), value: v.e })),
        ...(removed ? [{ let: removed, type: toVir(of.t), value: make("removed", ...walk(of.t.of, int(0), { if: within, then: [keep], else: [] })) }] : []),
        // The new ones go in front of the first one that was behind them.
        { set: of.e.var, value: make("splice", ...walk(of.t.of, int(0), ...at(op("int.eq", i, start)), { if: within, then: [], else: [keep] }), ...at(op("int.eq", start, { len: { var: "xs" } }))) },
      ],
    };
  }

  /** The value of an assignment that is part of an expression. The assignment itself goes in front of the whole statement. */
  assigned(node) {
    const target = written(node);
    const refuse = (why) => new Refuse(node, `an assignment inside an expression is not supported ${why}. Make it a statement of its own`);
    if (!ts.isIdentifier(target)) throw refuse("for a field or an item");
    if (LAZY_ASSIGNMENT.has(node.operatorToken?.kind)) throw refuse("with this operator");
    if (!this.pre) throw refuse("here");
    if (!this.comesFirst(node, this.checker.getSymbolAtLocation(target))) throw refuse("where something else comes before it, or decides whether it happens");
    const name = this.fresh("assigned");
    const old = ts.isPostfixUnaryExpression(node) && this.expr(target);
    // In `x++`, the value is the old one, as a number.
    const before = old && (old.t.k === "int" ? old : val(this.number(old, target), F64));
    if (before) this.pre.push({ let: name, type: toVir(before.t), value: before.e, line: this.line(node) });
    const made = this.effect(node);
    for (const s of made) s.line ??= this.line(node);
    this.pre.push(...made);
    if (before) return val({ var: name }, before.t);
    const now = this.raw(target);
    if (isReference(now.t) || now.t.k === "function") throw refuse("for an array, an object or a function");
    this.pre.push({ let: name, type: toVir(now.t), value: now.e, line: this.line(node) });
    return { ...val({ var: name }, now.t), loose: ANY_WAY };
  }

  /** Whether an assignment to `symbol` always happens in its statement, and nothing that is worked out before it could tell if it came first. */
  comesFirst(node, symbol) {
    const still = (n) => {
      if (ts.isIdentifier(n)) return this.checker.getSymbolAtLocation(n) !== symbol;
      if (ts.isPropertyAccessExpression(n)) return still(n.expression);
      if (written(n)) return false;
      if (ts.isCallExpression(n)) return this.lw.builtin(n.expression)?.of === "Math" && n.arguments.every(still);
      const plain = ts.isLiteralExpression(n) || ts.isParenthesizedExpression(n) || ts.isBinaryExpression(n) || ts.isPrefixUnaryExpression(n) || ts.isElementAccessExpression(n) || [K.TrueKeyword, K.FalseKeyword, K.NullKeyword].includes(n.kind);
      return plain && !ts.forEachChild(n, (c) => (ts.isExpression(c) && !still(c)) || undefined);
    };
    for (let n = node, p = n.parent; ; n = p, p = p.parent) {
      if (ts.isStatement(p) || ts.isVariableDeclaration(p) || ts.isArrowFunction(p)) return true;
      // What comes after `?.` may be left out.
      if (ts.isOptionalChain(p) && n !== p.expression) return false;
      if (ts.isPrefixUnaryExpression(p) && written(p)) return false;
      if (ts.isParenthesizedExpression(p) || ts.isPrefixUnaryExpression(p) || ts.isPropertyAccessExpression(p) || ts.isAsExpression(p) || ts.isNonNullExpression(p) || ts.isSpreadElement(p)) continue;
      if (ts.isConditionalExpression(p) && n === p.condition) continue;
      if (ts.isBinaryExpression(p)) {
        const kind = p.operatorToken.kind;
        // `xs[i++] += 1` is translated as `xs[i++] = xs[i++] + 1`.
        if (n === p.left && !COMPOUND[kind] && !LAZY_ASSIGNMENT.has(kind)) continue;
        if (n === p.left) return false;
        const lazy = [K.AmpersandAmpersandToken, K.BarBarToken, K.QuestionQuestionToken].includes(kind) || LAZY_ASSIGNMENT.has(kind);
        // `x = ...` doesn't look at what `x` was.
        if (!lazy && ((kind === K.EqualsToken && ts.isIdentifier(p.left)) || still(p.left))) continue;
      }
      if (ts.isElementAccessExpression(p) && (n === p.expression || still(p.expression))) continue;
      if (ts.isArrayLiteralExpression(p) && p.elements.slice(0, p.elements.indexOf(n)).every(still)) continue;
      if (ts.isCallExpression(p) && (n === p.expression || (still(p.expression) && p.arguments.slice(0, p.arguments.indexOf(n)).every(still)))) continue;
      return false;
    }
  }

  /** What `node` does to the place that it changes. `value` gives what goes there. */
  assign(node, value) {
    const target = this.look(written(node));
    if (ts.isIdentifier(target)) {
      const symbol = this.checker.getSymbolAtLocation(target);
      const v = this.find(symbol);
      if (v?.captured) throw new Refuse(target, `changing \`${target.text}\` from a function inside its own is not supported`);
      if (!v?.e || v.parts) throw new Refuse(target, `\`${target.text}\` is defined outside this function, and changing it is not supported`);
      if (this.inline && !this.outside.has(symbol)) throw new Refuse(node, UNSEEN);
      if (!v.e.var) throw new Refuse(target, `assigning to the parameter \`${target.text}\` is not supported yet`);
      const t = v.unset ? v.t.of : v.t;
      if (isReference(t) && this.changed.has(symbol) && !isFresh(node.right)) {
        throw new Refuse(node, `\`${target.text}\` is changed in this function, so giving it an array or object that has another name is not supported yet`);
      }
      const e = this.coerce(value(), t, node);
      return [{ set: v.e.var, value: v.unset ? { some: e } : e }];
    }
    if (ts.isElementAccessExpression(target)) {
      const of = this.owned(target.expression);
      if (of.t.k !== "array") throw new Refuse(target, "assigning to a computed field is not supported yet");
      const at = this.fresh("at");
      const i = { var: at };
      const start = { let: at, type: "f64", value: this.index(target.argumentExpression) };
      const v = this.coerce(value(), of.t.of, node);
      // Writing past the end makes a longer array, perhaps with holes.
      const gap = [{ gap: "this can write outside the array, which changes its length", line: this.line(node) }];
      const line = this.line(node);
      return [start, { if: this.inside(i, of.e), then: [{ set_index: of.e.var, index: op("f64.to_int", i), value: v, line }], else: gap }];
    }
    if (ts.isPropertyAccessExpression(target)) {
      const of = this.owned(target.expression);
      const field = of.t.k === "record" && of.t.fields.find((f) => f[0] === target.name.text);
      if (!field) throw new Refuse(target, "assigning to this property is not supported");
      return [{ set_field: of.e.var, field: field[0], value: this.coerce(value(), field[1], node) }];
    }
    throw new Refuse(target, "this kind of assignment is not supported yet");
  }

  /** A local that nothing else can refer to, so that changing it has no other effect. */
  owned(node) {
    if (ts.isIdentifier(this.look(node))) {
      const symbol = this.checker.getSymbolAtLocation(node);
      const v = this.find(symbol);
      if (v?.owned && !this.changed.has(symbol)) throw new Refuse(node, UNSEEN);
      if (v?.owned) return v;
    }
    throw new Refuse(node, "changing an array or object is only supported for one that this function created, in a variable of its own");
  }

  // Expressions

  condition(node) {
    const e = ts.skipParentheses(node);
    const kind = ts.isBinaryExpression(e) && e.operatorToken.kind;
    // Here only the truth of `a || b` counts, so the two can be of different types.
    if (kind === K.AmpersandAmpersandToken || kind === K.BarBarToken) {
      const isAnd = kind === K.AmpersandAmpersandToken;
      const a = this.condition(this.look(e).left);
      if (a === yes || a === no) return (a === yes) === isAnd ? this.condition(e.right) : (this.look(e.right, true), a);
      return { [isAnd ? "and" : "or"]: [a, this.condition(e.right)] };
    }
    return this.truthy(this.expr(node), node);
  }

  truthy(value, node) {
    const v = this.plainly(value);
    switch (v.t.k) {
      case "bool":
        return v.e;
      case "f64":
        // Zero, minus zero and NaN are false.
        return this.share(v.e, (x) => not({ or: [op("f64.eq", x, num(0)), op("f64.is_nan", x)] }));
      case "int":
        return not(op("int.eq", v.e, int(0)));
      case "undefined":
      case "null":
        return this.after(v.e, no);
      case "option":
        return this.cases(v, (e) => this.truthy(val(e, v.t.of), node), no);
      case "enum":
        return v.t.values.includes("") ? not({ is: "", of: v.e }) : this.after(v.e, yes);
      case "text":
        return not(op("int.eq", { len: v.e }, int(0)));
      default:
        // Every array and object is true, even an empty one.
        return this.after(v.e, yes);
    }
  }

  /** JavaScript's number for a value that TypeScript believes to be one. With `any`, also for what is only turned into one on purpose. */
  number(value, node, any = false) {
    const v = this.plainly(value);
    if (v.t.k === "f64") return v.e;
    if (any && v.t.k === "bool") return cond(v.e, num(1), num(0));
    if (v.t.k === "undefined") return this.after(v.e, NAN);
    if (v.t.k === "null") return this.after(v.e, num(0));
    if (v.t.k === "option") return this.cases(v, (e) => this.number(val(e, v.t.of), node, any), v.t.absent === "null" ? num(0) : NAN);
    if (any && isString(v.t)) return (this.worked([v], node, Number) ?? val(this.lw.text("number", node, this.coerce(v, TEXT, node)), F64)).e;
    throw new Refuse(node, `using \`${show(v.t)}\` as a number is not supported`);
  }

  /** The place in an array that an expression names. */
  index(node) {
    const v = this.expr(node);
    // `xs[null]` is not `xs[0]`.
    if (parts(v.t).null) throw new Refuse(node, `using \`${show(v.t)}\` as an index is not supported`);
    return this.number(v, node);
  }

  /** The VIR code for `v` as a `t`. Reports a gap where the value could not be a `t` after all. */
  coerce(v, t, node) {
    if (sameType(v.t, t)) return v.e;
    if (v.t.k === "never" || t.k === "never") return this.after(v.e, { gap: "TypeScript says that no value can get here, but one can", type: toVir(t) });
    if (t.k === "option") {
      const none = t.gone && !v.t.gone ? { gap: `this can be \`undefined\`, but \`exactOptionalPropertyTypes\` says that the field is not there then`, type: toVir(t) } : { none: toVir(t.of) };
      if (v.t.k === t.absent) return this.after(v.e, none);
      if (v.t.k === "option" && v.t.absent === t.absent) return this.cases(v, (e) => ({ some: this.coerce(val(e, v.t.of), t.of, node) }), none);
      const { core, ...absent } = parts(v.t);
      if (!absent.undefined && (!absent.null || parts(t.of).null)) return { some: this.coerce(v, t.of, node) };
    }
    if (v.t.k === "option") {
      return this.cases(v, (e) => this.coerce(val(e, v.t.of), t, node), v.t.absent === t.k ? { unit: true } : { gap: `this can be \`${v.t.absent}\` where \`${show(t)}\` is expected`, type: toVir(t) });
    }
    if (v.t.k === "only") return this.coerce(this.plainly(v), t, node);
    if (t.k === "only") {
      const is = this.fits(v, t);
      if (is !== no) return cond(is, { variant: nameOf(t.value), value: { unit: true }, type: toVir(t) }, { gap: `this can be something other than \`${show(t)}\``, type: toVir(t) });
    }
    if ([v.t, t].some((x) => x.k === "union") && [v.t, t].every((x) => ["union", "record"].includes(x.k))) {
      const type = toVir(t);
      let found = false;
      const e = this.share(v.e, (o) =>
        this.either(val(o, v.t), (r) => {
          const kinds = (t.k === "union" ? t.variants : [[undefined, t]]).map(([n, u]) => [n, u, this.fits(r, u)]).filter((k) => k[2] !== no);
          // With one kind left, any part that doesn't fit after all is noticed on the way.
          if (kinds.length === 1) kinds[0][2] = yes;
          if (kinds.some((k) => !k[2])) throw new Refuse(node, `which of the kinds in \`${show(t)}\` this is can't be told yet`);
          found ||= kinds.length > 0;
          const make = ([n, u]) => (n === undefined ? this.coerce(r, u, node) : { variant: n, value: this.coerce(r, u, node), type });
          return kinds.reduceRight((rest, k) => cond(k[2], make(k), rest), { gap: `this can be \`${show(r.t)}\` where \`${show(t)}\` is expected`, type });
        }),
      );
      if (found) return e;
    }
    if (t.k === "text" && v.t.k === "enum") {
      const long = v.t.values.find((s) => s.length > TEXT_SIZE);
      if (long) throw new Refuse(node, `a text of more than ${TEXT_SIZE} characters can't be put together with others yet`);
      return this.among(v, spelled);
    }
    if (t.k === "enum" && v.t.k === "text") {
      const type = toVir(t);
      return this.share(v.e, (e) => t.values.reduceRight((rest, s) => cond(isText(e, s), { variant: nameOf(s), value: { unit: true }, type }, rest), { gap: `this can be a string outside \`${show(t)}\``, type }));
    }
    if (t.k === "enum" && v.t.k === "enum") {
      const type = toVir(t);
      const pick = (s) => ({ variant: nameOf(s), value: { unit: true }, type });
      const shared = v.t.values.filter((s) => t.values.includes(s));
      if (v.t.values.length === 1 && shared.length === 1) return this.after(v.e, pick(shared[0]));
      const other = { gap: `this can be a string outside \`${show(t)}\``, type };
      const every = shared.length === v.t.values.length;
      return this.share(v.e, (e) => shared.reduceRight((rest, s, i) => (every && i === shared.length - 1 ? pick(s) : cond({ is: nameOf(s), of: e }, pick(s), rest)), other));
    }
    if (t.k === "record" && v.t.k === "record" && t.tuple === v.t.tuple) {
      const from = new Map(v.t.fields);
      const missing = t.fields.find(([n, f]) => !from.has(n) && !(f.k === "option" && f.absent === "undefined"));
      // An extra field would still be there at run time, and visible to a comparison of the results.
      const extra = v.t.fields.find(([n]) => !t.fields.some((f) => f[0] === n));
      if (!missing && !extra) {
        return this.share(v.e, (e) => ({ record: t.fields.map(([n, f]) => [n, from.has(n) ? this.coerce(val({ field: n, of: e }, from.get(n)), f, node) : { none: toVir(f.of) }]) }));
      }
    }
    if (t.k === "array" && v.t.k === "array" && isLiteral(v.e)) return { array: v.e.array.map((e) => this.coerce(val(e, v.t.of), t.of, node)), elem: toVir(t.of), max: CAPACITY };
    if (t.k === "null" && v.t.k !== "undefined") return this.after(v.e, { gap: `this can be \`${show(v.t)}\` where \`null\` is expected`, type: toVir(t) });
    if (t.k === "undefined" && v.t.k !== "null") throw new Refuse(node, "returning a value from a function declared `void` is not supported");
    throw new Refuse(node, `\`${show(v.t)}\` can't be used as \`${show(t)}\` here yet`);
  }

  /** Whether `v`, which can be used more than once, is a `t`: VIR code, or nothing if that can't be told. */
  fits(v, t) {
    if (sameType(v.t, t)) return yes;
    if (v.t.k === "option") {
      const [there, missing] = [this.fits(val({ unwrap: v.e }, v.t.of), t), this.fits(val({ unit: true }, v.t.absent === "null" ? NULL : UNDEFINED), t)];
      return there === missing ? there : there && missing && cond({ is_some: v.e }, there, missing);
    }
    if (t.k === "option") return v.t.k === t.absent ? yes : this.fits(v, t.of);
    if (v.t.k === "only") return t.k === "only" ? no : this.fits(this.plainly(v), t);
    if (t.k === "only") return v.t.k === "bool" && typeof t.value === "boolean" ? (t.value ? v.e : not(v.e)) : v.t.k === "f64" && typeof t.value === "number" ? op("f64.same", v.e, num(t.value)) : no;
    if (t.k === "union" || v.t.k === "union") {
      let known = true;
      const e = this.either(v, (r) => {
        const all = records(t).map((u) => this.fits(r, u));
        known &&= !all.includes(undefined);
        return all.reduce((a, b) => (a === yes || b === yes ? yes : a === no ? b : b === no ? a : { or: [a, b] }));
      });
      return known ? e : undefined;
    }
    if (v.t.k === "enum" && t.k === "text") return yes;
    if (v.t.k === "text" && t.k === "enum") return t.values.map((s) => isText(v.e, s)).reduce((a, b) => ({ or: [a, b] }));
    if (v.t.k !== t.k) return no;
    if (t.k === "enum") {
      const shared = v.t.values.filter((s) => t.values.includes(s));
      return shared.length === v.t.values.length ? yes : shared.map((s) => ({ is: nameOf(s), of: v.e })).reduce((a, b) => (a === no ? b : { or: [a, b] }), no);
    }
    if (t.k !== "record") return undefined;
    const [from, to] = [new Map(v.t.fields), new Map(t.fields)];
    if (t.tuple !== v.t.tuple || v.t.fields.some(([n]) => !to.has(n))) return no;
    const all = t.fields.map(([n, f]) => (from.has(n) ? this.fits(val({ field: n, of: v.e }, from.get(n)), f) : parts(f).undefined ? yes : no));
    return all.includes(no) ? no : all.includes(undefined) ? undefined : all.reduce(and, yes);
  }

  /** `v` where TypeScript says that it is absent, as a `t`, which says how. */
  only(v, t) {
    if (v.t.k === "option") return this.cases(v, (e) => this.only(val(e, v.t.of), t), this.only(val({ unit: true }, v.t.absent === "null" ? NULL : UNDEFINED), t));
    return parts(v.t).core || !parts(t)[v.t.k] ? { gap: `TypeScript takes this to be ${show(t)}, but it can be \`${show(v.t)}\``, type: toVir(t) } : this.coerce(v, t);
  }

  join(a, b, node) {
    if (sameType(a, b)) return a;
    const [x, y] = [parts(a), parts(b)];
    if (x.undefined || x.null || y.undefined || y.null) return whole({ null: x.null || y.null, undefined: [x, y].some((p) => p.undefined === true) || x.undefined || y.undefined, core: x.core && y.core ? this.join(x.core, y.core, node) : (x.core ?? y.core) });
    if (a.k === "enum" && b.k === "enum") return { k: "enum", values: [...new Set([...a.values, ...b.values])].sort() };
    if (isString(a) && isString(b)) return TEXT;
    if (a.k === "never" || b.k === "never") return a.k === "never" ? b : a;
    const wide = (t) => (t.k !== "only" ? t : typeof t.value === "boolean" ? BOOL : F64);
    if (a.k === "only" || b.k === "only") return this.join(wide(a), wide(b), node);
    if (a.tuple && b.tuple && a.fields.length === b.fields.length) return { ...a, fields: a.fields.map(([n, t], i) => [n, this.join(t, b.fields[i][1], node)]) };
    if ([a, b].every((t) => ["union", "record"].includes(t.k) && !t.tuple)) {
      // Objects with the same fields are one kind if their fields go together. The others have to be told apart.
      const all = records(b).reduce((all, r) => {
        const names = (t) => JSON.stringify(t.fields.map((f) => f[0]));
        const i = all.some((t) => sameType(t, r)) ? -2 : all.findIndex((t) => names(t) === names(r));
        if (i === -2) return all;
        try {
          if (i >= 0) return all.with(i, { ...r, fields: r.fields.map(([n, t], k) => [n, this.join(all[i].fields[k][1], t, node)]) });
        } catch (e) {
          if (!(e instanceof Refuse)) throw e;
        }
        return [...all, r];
      }, records(a));
      return union(all, node);
    }
    throw new Refuse(node, `a choice between \`${show(a)}\` and \`${show(b)}\` is not supported yet`);
  }

  choose(c, a, b, node, want) {
    const t = want ?? this.join(a.t, b.t, node);
    return val(cond(c, this.coerce(a, t, node), this.coerce(b, t, node)), t);
  }

  /** `want` helps literals that have no type of their own, such as `[]`. */
  expr(node, want) {
    return this.plainly(this.left(this.told(this.raw(node, want), node), node));
  }

  /** `v` as one of the kinds of objects that TypeScript leaves over here. */
  left(v, node) {
    const { core, ...absent } = parts(v.t);
    if (core?.k !== "union" || v.free || !(ts.isIdentifier(node) || ts.isPropertyAccessExpression(node))) return v;
    const now = this.softType(node);
    const real = now && parts(now).core;
    if (!["record", "union"].includes(real?.k)) return v;
    const kinds = core.variants.map((k) => k[1]).filter((r) => records(real).some((n) => this.fits(val({ var: "x" }, r), n) !== no));
    if (!kinds.length || kinds.length === core.variants.length) return v;
    const t = whole({ core: union(kinds, node), ...absent });
    return { ...v, ...val(this.coerce(v, t, node), t) };
  }

  told(v, node) {
    // TypeScript has narrowed `x` to exclude undefined, but the variable still holds an optional value.
    if (v.t.k === "option" && !v.free && (ts.isIdentifier(node) || ts.isPropertyAccessExpression(node))) {
      const F = ts.TypeFlags;
      const now = this.checker.getTypeAtLocation(node);
      const kinds = now.isUnion() ? now.types : [now];
      const has = (flag) => kinds.some((t) => t.flags & flag);
      if (has(F.Any | F.Unknown | F.TypeParameter)) return v;
      const real = parts(v.t);
      const t = whole({
        core: kinds.some((t) => !(t.flags & (F.Undefined | F.Null))) ? real.core : undefined,
        undefined: has(F.Undefined) || (real.undefined && v.loose?.undefined),
        null: has(F.Null) || (real.null && v.loose?.null),
      });
      return parts(t).core ? val(this.coerce(v, t, node), t) : val(this.only(v, t), t);
    }
    return v;
  }

  /** `o?.a.b`: if `o` is absent, all of the rest is left out. */
  chain(node) {
    let start;
    for (let n = node; ts.isOptionalChain(n); n = n.expression) if (n.questionDotToken && !this.links.has(n.expression)) start = n.expression;
    if (!start) return undefined;
    const v = this.expr(start);
    const { core } = parts(v.t);
    if (!core) return val(this.after(v.e, { unit: true }), UNDEFINED);
    const name = this.fresh("start");
    this.links.set(start, val({ unwrap: { var: name } }, core));
    const rest = this.raw(node);
    // `a[o?.i ?? 0] += 1` works out the index twice, each time with a name of its own.
    this.links.delete(start);
    const t = this.join(rest.t, UNDEFINED, node);
    if (hasFunction(t)) throw new Refuse(node, "a function that may be missing is not supported here");
    const there = this.deep(v, (x) => ({ some: x.e }), { none: toVir(core) });
    return { ...val({ let_in: name, value: there, in: cond({ is_some: { var: name } }, this.coerce(rest, t, node), this.coerce(MISSING, t)) }, t), loose: ANY_WAY };
  }

  raw(node, want) {
    // What a function does is read where it is called.
    this.look(node, ts.isArrowFunction(node) || ts.isFunctionExpression(node));
    if (this.links.has(node)) return this.links.get(node);
    if (ts.isOptionalChain(node) && !(ts.isOptionalChain(node.parent) && node.parent.expression === node)) {
      const all = this.chain(node);
      if (all) return all;
    }
    switch (node.kind) {
      case K.ParenthesizedExpression:
      case K.SatisfiesExpression:
        return this.expr(node.expression, want);
      case K.NumericLiteral:
        return val(num(Number(node.text)), F64);
      case K.BigIntLiteral:
        return val(int(BigInt(node.text.slice(0, -1))), INT);
      case K.TrueKeyword:
        return val(yes, BOOL);
      case K.FalseKeyword:
        return val(no, BOOL);
      case K.NullKeyword:
        return val({ unit: true }, NULL);
      case K.StringLiteral:
      case K.NoSubstitutionTemplateLiteral: {
        return this.constant(node.text, node);
      }
      case K.TemplateExpression:
        return node.templateSpans.reduce((all, s) => {
          const next = this.glue(all, this.asText(this.expr(this.look(s).expression), s.expression), node);
          return this.glue(next, this.constant(s.literal.text, node), node);
        }, this.constant(node.head.text, node));
      case K.Identifier:
        return this.identifier(node);
      case K.PrefixUnaryExpression:
        return this.unary(node);
      case K.PostfixUnaryExpression:
        return this.assigned(node);
      case K.TypeOfExpression:
        // Not `expr`, which gives what TypeScript believes the value to be.
        return this.typeOf(this.raw(ts.skipParentheses(node.expression)));
      case K.BinaryExpression:
        return this.binary(node.operatorToken.kind, node.left, node.right, node, want);
      case K.ConditionalExpression: {
        const c = this.condition(node.condition);
        if (c === yes || c === no) {
          this.look(c === yes ? node.whenFalse : node.whenTrue, true);
          return this.expr(c === yes ? node.whenTrue : node.whenFalse, want);
        }
        return this.choose(c, this.expr(node.whenTrue, want), this.expr(node.whenFalse, want), node);
      }
      case K.PropertyAccessExpression:
        return this.property(node);
      case K.ElementAccessExpression:
        return this.element(node);
      case K.CallExpression:
        return this.call(node, want);
      case K.ArrayLiteralExpression:
        return this.arrayLiteral(node, want);
      case K.ObjectLiteralExpression:
        return this.objectLiteral(node, want);
      case K.ArrowFunction:
      case K.FunctionExpression:
        return this.lw.value(node, this);
      case K.AsExpression:
      case K.TypeAssertionExpression:
      case K.NonNullExpression: {
        // These change nothing at run time, so a value carries on as what it is, and not as what TypeScript is told.
        const told = node.type && !ts.isConstTypeReference(node.type) && this.softType(node.type);
        return { ...this.expr(node.expression, told || want), loose: ANY_WAY };
      }
      case K.NewExpression: {
        const array = this.lw.isGlobal(node.expression, "Array");
        throw new Refuse(node, array ? "`new Array(n)` has holes instead of items, so it is only supported as `new Array(n).fill(x)`" : `\`new ${node.expression.getText().slice(0, 40)}\` is not supported yet`);
      }
      default:
        throw new Refuse(node, `${NAMES[node.kind] ?? `\`${K[node.kind]}\``} is not supported yet`);
    }
  }

  identifier(node, symbol = this.checker.getSymbolAtLocation(node)) {
    const local = this.find(symbol);
    if (local?.t.k === "function") return val(local.e, local.t);
    if (local) {
      if (local.unset) {
        const t = local.t.of;
        return val(this.cases(local, (e) => e, { gap: `\`${node.text}\` may not have a value yet here`, type: toVir(t) }), t);
      }
      if (isReference(local.t) && this.changed.has(symbol)) this.checkShared(node, local.captured);
      const declared = local.t.k === "option" ? this.softDeclared(symbol, node) : undefined;
      return { ...val(local.e, local.t), free: this.outside.has(symbol), loose: declared && { undefined: !parts(declared).undefined, null: !parts(declared).null } };
    }
    if (this.lw.isGlobal(node, "undefined")) return val({ unit: true }, UNDEFINED);
    if (this.lw.isGlobal(node, "NaN")) return val(NAN, F64);
    if (this.lw.isGlobal(node, "Infinity")) return val(num(Infinity), F64);
    for (const name of ["Boolean", "Number", "String", "isNaN", "isFinite"]) if (this.lw.isGlobal(node, name)) return this.lw.native(name);
    const known = this.lw.builtin(node);
    if (known) return this.builtin(known, node);
    const { decl } = this.lw.declaration(node);
    if (!decl) throw new Refuse(node, node.text === "arguments" ? "`arguments` is not supported" : `\`${node.text}\` can't be found`);
    if (ts.isEnumMember(decl)) throw new Refuse(node, "enums are not supported yet");
    if (decl.getSourceFile() === node.getSourceFile() && ts.findAncestor(decl.parent, ts.isFunctionLike)) {
      throw new Refuse(node, `\`${node.text}\` belongs to a function around this one, and has no value yet where that calls this`);
    }
    if (this.checker.getTypeOfSymbolAtLocation(this.lw.declaration(node).symbol, node).getCallSignatures().length) return this.lw.value(this.lw.target(node));
    return this.lw.constant(decl, node);
  }

  softDeclared(symbol, node) {
    try {
      return fromTs(this.checker, this.checker.getTypeOfSymbolAtLocation(symbol, symbol.valueDeclaration ?? node), node, new Map([...(this.given ?? []), ["string", TEXT]]));
    } catch (e) {
      if (e instanceof Refuse) return undefined;
      throw e;
    }
  }

  /** The variable `e` is in a `return`, and nothing else there reads it. No function inside this one does either, because that could be called there. */
  isLast(e) {
    const id = ts.skipParentheses(e);
    const at = ts.findAncestor(e, (n) => ts.isReturnStatement(n) || ts.isFunctionLike(n));
    if (!ts.isIdentifier(id) || !ts.isReturnStatement(at)) return false;
    const symbol = this.checker.getSymbolAtLocation(id);
    const fn = ts.findAncestor(at, ts.isFunctionLike);
    const others = (n, there) => (ts.isIdentifier(n) && n !== id && there && this.lw.modules.symbol(n) === symbol) || !!ts.forEachChild(n, (c) => others(c, there || n === at || (n !== fn && ts.isFunctionLike(n))));
    return !others(fn, false);
  }

  /** What makes it possible that the value of `e` is, or is in, something that this function changes. Nothing if it is shown not to be. */
  isChanged(e) {
    if (!this.changed.size) return undefined;
    const every = (...es) => es.reduce((found, e) => found ?? this.isChanged(e), undefined);
    if (ts.isIdentifier(e)) return this.changed.has(this.checker.getSymbolAtLocation(e)) ? e : undefined;
    if (isFresh(e)) return undefined;
    if (ts.isConditionalExpression(e)) return every(e.whenTrue, e.whenFalse);
    // Only its arguments could be something from here, because a function that hands out what is around it is refused.
    if (ts.isCallExpression(e)) return every(...e.arguments);
    if (ts.isBinaryExpression(e)) return [K.QuestionQuestionToken, K.BarBarToken, K.AmpersandAmpersandToken].includes(e.operatorToken.kind) ? every(e.left, e.right) : e.operatorToken.kind === K.CommaToken ? every(e.right) : e;
    const same = ts.isParenthesizedExpression(e) || ts.isAsExpression(e) || ts.isNonNullExpression(e) || ts.isSatisfiesExpression(e) || ts.isTypeAssertionExpression(e);
    return same || ts.isPropertyAccessExpression(e) || ts.isElementAccessExpression(e) ? every(e.expression) : e;
  }

  /** An array or object that this function changes may only be returned, or read through. */
  checkShared(node, captured = false) {
    let n = node;
    // For `{ own }`, the name is already in the object.
    let inside = ts.isShorthandPropertyAssignment(node.parent);
    while (n.parent) {
      const p = n.parent;
      // Reading through it or copying it is fine, because what is in it never changes. That is not so for something that it was put into.
      if (!inside && (ts.isPropertyAccessExpression(p) || (ts.isElementAccessExpression(p) && p.expression === n) || ts.isSpreadElement(p) || ts.isSpreadAssignment(p))) return;
      if (ts.isReturnStatement(p) && !captured) return;
      // `const { a, b } = counts` reads them at once.
      if (!inside && ts.isVariableDeclaration(p) && !ts.isIdentifier(p.name)) return;
      const into = ts.isObjectLiteralExpression(p) || ts.isPropertyAssignment(p) || ts.isShorthandPropertyAssignment(p) || ts.isArrayLiteralExpression(p);
      if (into || ts.isParenthesizedExpression(p) || ts.isConditionalExpression(p)) {
        inside ||= into;
        n = p;
        continue;
      }
      break;
    }
    throw new Refuse(node, `\`${node.text}\` is changed in this function and also shared, which is not supported yet`);
  }

  unary(node) {
    const v = () => this.expr(node.operand);
    switch (node.operator) {
      case K.ExclamationToken:
        return val(not(this.condition(node.operand)), BOOL);
      case K.MinusToken: {
        // Fold, so that a negative literal is one number.
        if (ts.isNumericLiteral(node.operand)) return val(num(-Number(this.look(node.operand).text)), F64);
        const x = v();
        return x.t.k === "int" ? val(op("int.neg", x.e), INT) : val(op("f64.neg", this.number(x, node)), F64);
      }
      case K.PlusToken:
        return val(this.number(v(), node, true), F64);
      case K.TildeToken: {
        const x = v();
        if (x.t.k === "int") throw new Refuse(node, "bitwise operators on bigints are not supported yet");
        return val(op("bv.to_f64", op("bv.not", op("f64.to_int32", this.number(x, node)))), F64);
      }
      default:
        return this.assigned(node);
    }
  }

  typeOf(v) {
    const name = (t) => ({ f64: "number", int: "bigint", bool: "boolean", enum: "string", text: "string", undefined: "undefined", function: "function", only: typeof t.value })[t.k] ?? "object";
    const names = (t) => (t.k === "option" ? [...names(t.of), name({ k: t.absent })] : [name(t)]);
    const t = { k: "enum", values: [...new Set(names(v.t))].sort() };
    const pick = (v) => {
      if (v.t.k === "option") return this.cases(v, (e) => pick(val(e, v.t.of)), pick(val({ unit: true }, { k: v.t.absent })));
      return this.after(v.e, { variant: name(v.t), value: { unit: true }, type: toVir(t) });
    };
    return val(pick(v), t);
  }

  isArray(v) {
    if (v.t.k === "option") return val(this.cases(v, (e) => this.isArray(val(e, v.t.of)).e, { bool: false }), BOOL);
    return val(this.after(v.e, { bool: v.t.k === "array" || !!v.t.tuple }), BOOL);
  }

  /** `x ** y`. These are the cases in which JavaScript says what the result is. Any other is "implementation-approximated". */
  power(x, y, node) {
    const [zero, one, infinity] = [0, 1, Infinity].map(num);
    const [eq, lt, abs, nan] = ["f64.eq", "f64.lt", "f64.abs", "f64.is_nan"].map((name) => (...args) => op(name, ...args));
    return this.share(x, (x) =>
      this.share(y, (y) => {
        const up = lt(zero, y);
        const edge = { or: [eq(x, zero), eq(abs(x), infinity)] };
        const size = cond(op("bool.eq", eq(abs(x), infinity), up), infinity, zero);
        const odd = eq(abs(op("f64.rem", y, num(2))), one);
        const below = { or: [lt(x, zero), op("f64.same", x, num(-0))] };
        // Every engine gives `x * x` for a power of 2, if that is a whole number of which each digit counts: V8 since Node 24 and SpiderMonkey multiply,
        // JavaScriptCore does so for every whole power up to 1000, and fdlibm, which older ones use, promises the exact result.
        const square = y.f64 === num(2).f64 && { and: [op("f64.is_whole", x), op("f64.le", abs(x), num(94906265))] };
        const gap = { gap: `JavaScript does not say exactly what \`${node.getText().slice(0, 40)}\` is, so the result can differ between machines. For a whole power, write it out, as in \`x * x\``, type: "f64" };
        return [
          [nan(y), NAN],
          [eq(y, zero), one],
          [nan(x), NAN],
          [edge, cond({ and: [below, odd] }, op("f64.neg", size), size)],
          [eq(abs(y), infinity), cond(eq(abs(x), one), NAN, cond(op("bool.eq", lt(one, abs(x)), up), infinity, zero))],
          [{ and: [lt(x, zero), not(op("f64.is_whole", y))] }, NAN],
          ...(square ? [[square, op("f64.mul", x, x)]] : []),
        ].reduceRight((rest, [when, then]) => cond(when, then, rest), gap);
      }),
    );
  }

  binary(kind, left, right, node, want) {
    if (kind === K.AmpersandAmpersandToken || kind === K.BarBarToken) {
      const isAnd = kind === K.AmpersandAmpersandToken;
      const a = this.expr(left, want);
      const c = this.truthy(a, left);
      if (c === yes || c === no) return (c === yes) === isAnd ? this.expr(right, want) : (this.look(right, true), a);
      const b = this.expr(right, want);
      if (a.t.k === "bool" && b.t.k === "bool") return val(isAnd ? { and: [a.e, b.e] } : { or: [a.e, b.e] }, BOOL);
      if (isAnd && a.t.k === "bool" && !["bool", "only", "never", undefined].includes(parts(b.t).core?.k)) throw new Refuse(node, `this is \`false\` or \`${show(b.t)}\`, which is not supported yet. Write \`c ? x : ""\` instead of \`c && x\`, or \`.filter(Boolean)\` right behind the array that it is in`);
      const t = this.join(a.t, b.t, node);
      return val(
        this.share(a.e, (e) => {
          const one = val(e, a.t);
          return isAnd ? this.choose(this.truthy(one, left), b, one, node, t).e : this.choose(this.truthy(one, left), one, b, node, t).e;
        }),
        t,
      );
    }
    if (kind === K.QuestionQuestionToken) {
      const a = this.expr(left, want);
      const { core, ...absent } = parts(a.t);
      if (!absent.undefined && !absent.null) {
        this.look(right, true);
        return a;
      }
      const b = this.expr(right, want ?? core);
      if (!core && pure(a.e)) return b;
      const t = core ? this.join(core, b.t, node) : b.t;
      return val(this.deep(a, (v) => this.coerce(v, t, node), this.coerce(b, t, node)), t);
    }
    if (kind >= K.FirstAssignment && kind <= K.LastAssignment) return this.assigned(node);
    if (kind === K.InKeyword) {
      const of = this.expr(right);
      if (!ts.isStringLiteralLike(left) || !["union", "record"].includes(of.t.k) || of.t.tuple) throw new Refuse(node, "`in` is only supported with a written name and an object");
      const name = checkName(this.look(left).text, left);
      const has = (r) => {
        const field = r.t.fields.find((f) => f[0] === name);
        if (!field) return no;
        const { undefined: missing } = parts(field[1]);
        // `undefined` and nothing else: it can be there or not.
        if (missing && field[1].k !== "option") throw new Refuse(node, unsure(name, " to `in`"));
        return missing ? this.cases(val({ field: name, of: r.e }, field[1]), () => yes, missing === "gone" ? no : { gap: unsure(name, " to `in`"), type: "bool" }) : yes;
      };
      return val(this.share(of.e, (o) => this.either(val(o, of.t), has)), BOOL);
    }
    const [a, b] = [this.expr(left), this.expr(right)];
    switch (kind) {
      case K.EqualsEqualsEqualsToken:
        return val(this.equal(a, b, node), BOOL);
      case K.ExclamationEqualsEqualsToken:
        return val(not(this.equal(a, b, node)), BOOL);
      case K.EqualsEqualsToken:
      case K.ExclamationEqualsToken: {
        // `null` and `undefined` equal each other and nothing else. Two values of one kind are compared as `===` does.
        const isNone = (v) => this.deep(v, () => no, yes);
        const [x, y] = [parts(a.t).core, parts(b.t).core];
        if (x && y && x.k !== y.k && !(isString(x) && isString(y))) throw new Refuse(node, "`==` and `!=` between different kinds of values are not supported. Use `===` or `!==`");
        const e = this.settle([a, b], (a, b) => (x && y ? this.share(b.e, (o) => this.deep(a, (a) => this.same(a, val(o, b.t), node), isNone(val(o, b.t)))) : x ? and(isNone(a), isNone(b)) : isNone(b)));
        return val(kind === K.EqualsEqualsToken ? e : not(e), BOOL);
      }
    }
    if (kind === K.PlusToken) {
      const text = (v) => isString(parts(v.t).core ?? v.t);
      if (isString(a.t) || isString(b.t)) return this.glue(this.asText(a, left), this.asText(b, right), node);
      // Without one that is there for sure, this can be a sum of numbers: `undefined + undefined` is NaN.
      if (text(a) || text(b)) {
        const [x, y] = [[a, left], [b, right]].map(([v, n]) => (text(v) ? val(this.coerce(v, parts(v.t).core, n), parts(v.t).core) : this.asText(v, n)));
        return this.glue(x, y, node);
      }
    }
    if (a.t.k === "int" || b.t.k === "int") {
      if (a.t.k !== "int" || b.t.k !== "int") throw new Refuse(node, "mixing bigints with other values is not supported");
      if (kind === K.AsteriskAsteriskToken) {
        const n = Number(b.e.int ?? NaN);
        if (!(n >= 0 && n <= 1000) || (n > 16 && !a.e.int)) throw new Refuse(node, "`**` on bigints is only supported with a small number as the exponent");
        if (a.e.int) return val(int(BigInt(a.e.int) ** BigInt(n)), INT);
        return val(this.share(a.e, (x) => (n ? Array(n).fill(x).reduce((p, q) => op("int.mul", p, q)) : int(1))), INT);
      }
      const name = BIGINT[kind];
      if (!name) throw new Refuse(node, "this operator is not supported on bigints yet");
      return name.startsWith("swap ") ? val(this.settle([a, b], (a, b) => op(name.slice(5), b.e, a.e)), BOOL) : val(op(name, a.e, b.e), /lt|le/.test(name) ? BOOL : INT);
    }
    const both = [a, b].map((v) => parts(v.t));
    if (both.every((p) => p.core && isString(p.core) && !p.null) && /lt|le/.test(NUMBER[kind])) {
      // `undefined` is NaN to all of these.
      return val(this.settle([a, b], (a, b) => this.share(b.e, (o) => this.deep(a, (a) => this.deep(val(o, b.t), (b) => this.before(kind, a, b, node), no), no))), BOOL);
    }
    if (isString(a.t) || isString(b.t)) throw new Refuse(node, `\`${ts.tokenToString(kind)}\` is not supported on texts and other values yet`);
    const [x, y] = [this.number(a, left), this.number(b, right)];
    if (kind === K.AsteriskAsteriskToken) return val(this.power(x, y, node), F64);
    const bits = BITS[kind];
    if (bits) {
      const signed = kind !== K.GreaterThanGreaterThanGreaterThanToken;
      const l = op(signed ? "f64.to_int32" : "f64.to_uint32", x);
      const shift = bits === "bv.shl" || bits === "bv.shr";
      const r = shift ? op("bv.and", op("f64.to_uint32", y), { bv: "31", bits: 32, signed: false }) : op("f64.to_int32", y);
      return val(op("bv.to_f64", op(bits, l, r)), F64);
    }
    const name = NUMBER[kind];
    if (!name) throw new Refuse(node, `the operator \`${ts.tokenToString(kind)}\` is not supported yet`);
    return name.startsWith("swap ") ? val(this.settle([val(x, F64), val(y, F64)], (x, y) => op(name.slice(5), y.e, x.e)), BOOL) : val(op(name, x, y), /lt|le/.test(name) ? BOOL : F64);
  }

  /** `a < b` and its relatives for two texts, which can be used more than once. */
  before(kind, a, b, node) {
    const known = this.worked([a, b], node, { [K.LessThanToken]: (x, y) => x < y, [K.LessThanEqualsToken]: (x, y) => x <= y, [K.GreaterThanToken]: (x, y) => x > y, [K.GreaterThanEqualsToken]: (x, y) => x >= y }[kind]);
    if (known) return this.plainly(known).e;
    // `a <= b` is the opposite of `b < a`.
    if (kind === K.LessThanEqualsToken || kind === K.GreaterThanEqualsToken) return not(this.before(kind === K.LessThanEqualsToken ? K.GreaterThanToken : K.LessThanToken, a, b, node));
    if (kind === K.GreaterThanToken) [a, b] = [b, a];
    const short = (v) => v.t.k === "enum" && v.t.values.every((s) => s.length <= 16);
    if (short(b)) return this.share(this.coerce(a, TEXT, node), (x) => this.among(b, (s) => below(x, s)));
    if (short(a)) return this.share(this.coerce(b, TEXT, node), (y) => this.among(a, (s) => above(y, s)));
    return this.lw.text("before", node, this.coerce(a, TEXT, node), this.coerce(b, TEXT, node));
  }

  /** `===` */
  equal(a, b, node) {
    return this.settle([a, b], (a, b) => this.same(a, b, node));
  }

  same(x, y, node) {
    let [a, b] = [this.plainly(x), this.plainly(y)];
    if (!parts(b.t).core) [a, b] = [b, a];
    if (a.t.k === "undefined" || a.t.k === "null") return this.isAbsent(b, a.t.k);
    if (a.t.k !== "option") [a, b] = [b, a];
    if (a.t.k === "option") return this.share(b.e, (o) => this.cases(a, (e) => this.same(val(e, a.t.of), val(o, b.t), node), this.isAbsent(val(o, b.t), a.t.absent)));
    if (isString(a.t) && isString(b.t) && (a.t.k === "text" || b.t.k === "text")) {
      if (a.t.k === "enum") [a, b] = [b, a];
      if (b.t.k === "enum") return this.share(a.e, (x) => this.among(b, (s) => isText(x, s)));
      return this.share(a.e, (x) => this.share(b.e, (y) => ({ and: [op("int.eq", { len: x }, { len: y }), this.lw.text("stands", node, x, y, int(0))] })));
    }
    if (a.t.k !== b.t.k && ![a, b].every((v) => ["union", "record"].includes(v.t.k))) return no;
    switch (a.t.k) {
      case "f64":
        return op("f64.eq", a.e, b.e);
      case "int":
        return op("int.eq", a.e, b.e);
      case "bool":
        return op("bool.eq", a.e, b.e);
      case "enum": {
        const shared = a.t.values.filter((s) => b.t.values.includes(s));
        const one = (v, e, s) => (v.t.values.length === 1 ? yes : { is: nameOf(s), of: e });
        if (!shared.length && pure(a.e) && pure(b.e)) return no;
        if (a.t.values.length === 1 && b.t.values.length === 1 && pure(a.e) && pure(b.e)) return yes;
        return this.share(a.e, (x) => this.share(b.e, (y) => shared.map((s) => and(one(a, x, s), one(b, y, s))).reduce((p, q) => (p === no ? q : { or: [p, q] }), no)));
      }
      case "function":
        if (a.t.id === b.t.id) return yes;
      default:
        throw new Refuse(node, "comparing functions, arrays or objects with `===` compares their identity, which is not supported");
    }
  }

  /** What JavaScript itself makes of values that are all known, for each combination of them. Nothing if one isn't known, or there are too many. */
  worked(values, node, make) {
    const all = values.map((v) => (v.t.k === "enum" ? v.t.values : v.e.f64 ? [numberOf(v.e)] : undefined));
    if (all.includes(undefined) || all.reduce((n, a) => n * a.length, 1) > MANY) return undefined;
    const each = ([first, ...rest], done = []) => (first ? first.flatMap((x) => each(rest, [...done, x])) : [this.constant(make(...done), node)]);
    const results = each(all);
    const t = results.map((r) => r.t).reduce((a, b) => this.join(a, b, node));
    const pick = ([v, ...rest], i = 0) => (!v ? this.coerce(results[i], t, node) : v.t.k === "enum" ? this.among(v, (s) => pick(rest, i * v.t.values.length + v.t.values.indexOf(s))) : pick(rest, i));
    // Each is worked out once, in order, although every combination looks at it.
    const bind = ([v, ...rest], done = []) => {
      if (!v) return pick(done);
      if (v.t.k !== "enum" || pure(v.e) && v.t.values.length === 1) return bind(rest, [...done, v]);
      return this.share(v.e, (e) => bind(rest, [...done, val(e, v.t)]));
    };
    return val(bind(values), t);
  }

  /** `v` as a text: what `String(v)` gives, for a value that isn't an object. */
  asText(value, node, why = "JavaScript then writes as few digits as it takes to tell the number from its neighbours") {
    const v = this.plainly(value);
    if (isString(v.t)) return v;
    if (v.t.k === "undefined" || v.t.k === "null") return val(this.after(v.e, this.constant(v.t.k, node).e), this.constant(v.t.k, node).t);
    if (v.t.k === "bool") return this.choose(v.e, this.constant("true", node), this.constant("false", node), node);
    if (v.t.k === "option") {
      const [there, none] = [this.asText(val({ var: "x" }, v.t.of), node), this.constant(v.t.absent, node)];
      const t = this.join(there.t, none.t, node);
      return val(this.cases(v, (e) => this.coerce(this.asText(val(e, v.t.of), node), t, node), this.coerce(none, t, node)), t);
    }
    if (v.t.k === "int") {
      const most = int(10n ** BigInt(DIGITS));
      return val(this.share(v.e, (x) => cond({ and: [op("int.lt", x, most), op("int.lt", op("int.neg", most), x)] }, this.lw.text("digits", node, x), { gap: `holdsup can only write out whole numbers of up to ${DIGITS} digits yet`, type: toVir(TEXT) })), TEXT);
    }
    if (v.t.k !== "f64") throw new Refuse(node, `making a text from \`${show(v.t)}\` is not supported`);
    if (v.e.f64 && plainNumber(numberOf(v.e))) return this.constant(String(numberOf(v.e)), node);
    const exact = (x) => ({ and: [op("f64.is_whole", x), op("f64.le", op("f64.abs", x), num(2 ** 53))] });
    return val(this.share(v.e, (x) => cond(exact(x), this.lw.text("digits", node, op("f64.to_int", x)), { gap: `holdsup can only write out whole numbers up to 2 ** 53 yet. \`${node.getText().replace(/\s+/g, " ").slice(0, 40)}\` can have a fraction here, or be larger, NaN or infinite. ${why}`, type: toVir(TEXT) })), TEXT);
  }

  /** `a + b` for two texts. */
  glue(a, b, node) {
    const known = this.worked([a, b], node, (x, y) => x + y);
    if (known) return known;
    const only = (v, s) => v.t.k === "enum" && v.t.values.length === 1 && (s === undefined || v.t.values[0] === s) && pure(v.e);
    if (only(a, "")) return b;
    if (only(b, "")) return a;
    const [x, y] = [this.coerce(a, TEXT, node), this.coerce(b, TEXT, node)];
    if (only(b)) return val(this.lw.shared(`append ${b.t.values[0]}`, node, () => append(b.t.values[0]), [x]), TEXT);
    return val(this.lw.text("concat", node, x, y), TEXT);
  }

  /** A method of a text. */
  textMethod(name, of, node) {
    const refuse = (why) => new Refuse(node, `\`.${name}()\` is ${why}`);
    if (node.arguments.some((a) => ts.isRegularExpressionLiteral(ts.skipParentheses(a)))) throw refuse("only supported with a text, not with a regular expression");
    let args = node.arguments.map((a) => this.expr(a));
    if (name === "concat") return node.arguments.reduce((all, a, i) => this.glue(all, this.asText(args[i], a), node), of);
    // What isn't there means something else in each of them, such as the text "undefined".
    args = args.map((v, i) => (v.t.k === "option" && parts(v.t).core ? val(this.coerce(v, parts(v.t).core, node.arguments[i]), parts(v.t).core) : v));
    // A `?` is behind what can be left out.
    const wants = TEXT_METHODS[name].split(" ").filter(Boolean);
    const fits = (a, want) => want && (want.startsWith("text") ? isString(a.t) : a.t.k === "f64");
    if (wants.some((w, i) => !w.endsWith("?") && !args[i]) || !args.every((a, i) => fits(a, wants[i]))) {
      throw refuse(`only supported ${wants.length ? `with ${wants.map((w) => `${w.startsWith("text") ? "a text" : "a number"}${w.endsWith("?") ? " that can be left out" : ""}`).join(" and ")}` : "without arguments"}`);
    }
    // What the other case of other letters is depends on the version of Unicode.
    if (/^to/.test(name) && of.t.k === "enum" && !of.t.values.every((s) => /^[\0-\x7f]*$/.test(s))) throw refuse("only supported for ASCII texts");
    const known = name !== "split" && this.worked([of, ...args], node, (s, ...rest) => {
      if (/^(pad|repeat)/.test(name) && rest.some((x) => x > TEXT_SIZE)) throw refuse(`only supported with numbers up to ${TEXT_SIZE}`);
      try {
        return s[name](...rest);
      } catch (e) {
        throw refuse(`not supported here, because it fails with "${e.message}"`);
      }
    });
    if (known) return known;
    const length = (xs) => op("int.to_f64", { len: xs });
    const text = (what, ...args) => this.lw.text(what, node, ...args);
    const shared = (what, make, ...args) => this.lw.shared(what, node, make, args);
    // A place, where anything before the text is its start, and anything behind it is its end.
    const spot = (n, xs) => (n ? op("f64.to_int", op("f64.js_max", num(0), op("f64.js_min", this.share(n.e, (n) => cond(op("f64.is_nan", n), num(0), op("f64.trunc", n))), length(xs)))) : int(0));
    const find = (xs, s, n, last) => {
      const more = last ? [] : [spot(n, xs)];
      return s.t.k === "enum" ? this.among(s, (s) => shared(`${last ? "last" : "find"} ${s}`, findIn(s, last), xs, ...more)) : shared(last ? "last" : "find", findIn(undefined, last), xs, s.e, ...more);
    };
    // What `some` makes of the place `n`, if there is one. NaN is 0.
    const pick = (xs, n, some, none) => this.share(this.share(op("f64.trunc", n ? n.e : num(0)), (k) => cond(op("f64.is_nan", k), num(0), name === "at" ? cond(op("f64.lt", k, num(0)), op("f64.add", length(xs), k), k) : k)), (k) => cond(this.inside(k, xs), some(op("f64.to_int", k)), none));
    const unit = (xs, i) => ({ index: i, of: xs });
    const both = (xs, i) => op("int.add", op("int.mul", op("int.sub", unit(xs, i), int(0xd800)), int(0x400)), op("int.add", op("int.sub", unit(xs, op("int.add", i, int(1))), int(0xdc00)), int(0x10000)));
    const space = (s) => (s ? this.coerce(s, TEXT, node) : spelled(" "));
    const use = {
      at: (xs, n) => pick(xs, n, (i) => ({ some: units([unit(xs, i)]) }), { none: toVir(TEXT) }),
      charAt: (xs, n) => pick(xs, n, (i) => units([unit(xs, i)]), spelled("")),
      charCodeAt: (xs, n) => pick(xs, n, (i) => op("int.to_f64", unit(xs, i)), NAN),
      codePointAt: (xs, n) => pick(xs, n, (i) => ({ some: op("int.to_f64", cond(pair(xs, i), both(xs, i), unit(xs, i))) }), { none: "f64" }),
      includes: (xs, s, n) => op("int.le", int(0), find(xs, s, n)),
      indexOf: (xs, s, n) => op("int.to_f64", find(xs, s, n)),
      lastIndexOf: (xs, s) => op("int.to_f64", find(xs, s, undefined, true)),
      startsWith: (xs, s, n) => (s.t.k === "enum" && !n ? this.among(s, (s) => startsWith(xs, s)) : text("stands", xs, this.coerce(s, TEXT, node), spot(n, xs))),
      endsWith: (xs, s) => (s.t.k === "enum" ? this.among(s, (s) => endsWith(xs, s)) : text("stands", xs, s.e, op("int.sub", { len: xs }, { len: s.e }))),
      padStart: (xs, n, s) => text("concat", text("filler", xs, this.count(n.e), space(s)), xs),
      padEnd: (xs, n, s) => text("concat", xs, text("filler", xs, this.count(n.e), space(s))),
      slice: (xs, from, to) => text("slice", xs, from ? this.place(from.e, length(xs)) : int(0), to ? this.place(to.e, length(xs)) : { len: xs }),
      // It takes the two places in either order.
      substring: (xs, from, to) => this.share(spot(from, xs), (a) => this.share(to ? spot(to, xs) : { len: xs }, (b) => this.share(op("int.lt", b, a), (turned) => text("slice", xs, cond(turned, b, a), cond(turned, a, b))))),
      repeat: (xs, n) => this.share(op("f64.trunc", n.e), (n) => cond({ and: [op("f64.le", num(0), n), op("f64.lt", n, num(Infinity))] }, text("filler", spelled(""), op("int.mul", this.count(n), { len: xs }), xs), { gap: "`.repeat()` can get something else than a number from 0 on here", type: toVir(TEXT) })),
      replace: (xs, s, by) => this.replaced(name, xs, s, by, node),
      replaceAll: (xs, s, by) => this.replaced(name, xs, s, by, node),
      split: (xs, s) => {
        if (s && s.t.k !== "enum") throw refuse("only supported with a text that is written out");
        return s ? this.among(s, (s) => shared(`split ${s}`, split(s), xs)) : { array: [xs], elem: toVir(TEXT), max: CAPACITY };
      },
      trim: (xs) => shared(name, trim(name), xs),
      trimStart: (xs) => shared(name, trim(name), xs),
      trimEnd: (xs) => shared(name, trim(name), xs),
      toLowerCase: (xs) => shared(name, inCase(name), xs),
      toUpperCase: (xs) => shared(name, inCase(name), xs),
    }[name];
    const t = { includes: BOOL, startsWith: BOOL, endsWith: BOOL, indexOf: F64, lastIndexOf: F64, charCodeAt: F64, codePointAt: option(F64, "undefined"), at: option(TEXT, "undefined"), split: { k: "array", of: TEXT } }[name] ?? TEXT;
    return { ...val(this.once([val(this.coerce(of, TEXT, node), TEXT), ...args], use), t), ...(t.k === "option" && { loose: ANY_WAY }) };
  }

  /** Works out values from left to right, exactly once each, for a use that may look at them more than once. */
  once([v, ...rest], use, done = []) {
    return v ? this.share(v.e, (e) => this.once(rest, use, [...done, val(e, v.t)])) : use(...done.map((v, i) => (i ? v : v.e)));
  }

  /** `xs.replace(s, by)` or `xs.replaceAll(s, by)`, all of which can be used more than once. */
  replaced(name, xs, s, by, node) {
    const each = (v, use) => (v.t.k === "enum" ? this.among(v, use) : use());
    const gap = (test, why, e) => cond(test, { gap: why, type: toVir(TEXT) }, e);
    return each(s, (s0) => each(by, (t) => {
      // What a `$` in the replacement stands for.
      const t0 = t?.replace(/\$([$&`'])/g, (all, c) => {
        if (c === "$") return "$";
        if (c !== "&" || s0 === undefined) throw new Refuse(node, `\`${all}\` in the replacement stands for a part of the text here, which is not supported yet`);
        return s0;
      });
      const next = t0 === undefined ? by : this.constant(t0, node);
      let e;
      if (name === "replace") {
        const at = s0 === undefined ? this.lw.shared("find", node, findIn(), [xs, s.e, int(0)]) : this.lw.shared(`find ${s0}`, node, findIn(s0), [xs, int(0)]);
        const part = (from, to) => val(this.lw.text("slice", node, xs, from, to), TEXT);
        const size = s0 === undefined ? { len: s.e } : int(s0.length);
        e = this.share(at, (i) => cond(op("int.lt", i, int(0)), xs, this.glue(this.glue(part(int(0), i), next, node), part(op("int.add", i, size), { len: xs }), node).e));
      } else {
        const why = "`.replaceAll()` of an empty text is not supported yet";
        if (s0 === "") throw new Refuse(node, why);
        e = this.lw.shared(`replaceAll ${JSON.stringify([s0 ?? 0, t0 ?? 0])}`, node, replaceAll(s0, t0), [xs, ...(s0 === undefined ? [s.e] : []), ...(t0 === undefined ? [by.e] : [])]);
        if (s0 === undefined) e = gap(op("int.eq", { len: s.e }, int(0)), why, e);
      }
      return t0 === undefined ? gap(op("int.le", int(0), this.lw.shared("find $", node, findIn("$"), [by.e, int(0)])), "the replacement can have a `$` in it here, which can stand for something else", e) : e;
    }));
  }

  /** `String.fromCharCode(...)` */
  fromCodes(node) {
    const codes = node.arguments.map((a) => this.number(this.expr(a), a));
    const made = codes.map((c) => this.share(op("f64.trunc", c), (x) => cond({ and: [op("f64.le", num(0), x), op("f64.le", x, num(0xffff))] }, op("f64.to_int", x), { gap: "`String.fromCharCode` is only supported for numbers from 0 to 65535 here", type: "int" })));
    if (made.length > TEXT_SIZE) throw new Refuse(node, `a text of more than ${TEXT_SIZE} characters is not supported here`);
    return val(units(made), TEXT);
  }

  /** `parseInt(s, 10)` for a text. */
  parsed(node) {
    const [s, base] = node.arguments.map((a) => this.expr(a));
    if (!s || !isString(s.t) || node.arguments.length > 2 || (base && !(base.e.f64 && numberOf(base.e) === 10))) throw new Refuse(node, "`parseInt` is only supported as `parseInt(s, 10)` with a text");
    const free = !base;
    return this.worked([s], node, (s) => (free ? parseInt(s) : parseInt(s, 10))) ?? val(this.lw.shared(`parseInt${free ? "" : " 10"}`, node, parseWhole(free), [this.coerce(s, TEXT, node)]), F64);
  }

  /** `x.toFixed(d)` for a whole number. */
  fixed(x, node) {
    const d = node.arguments.length ? this.expr(node.arguments[0]).e : num(0);
    const digits = d.f64 ? numberOf(d) : -1;
    if (node.arguments.length > 1 || !(Number.isInteger(digits) && digits >= 0 && digits <= 100)) throw new Refuse(node, "`.toFixed()` is only supported with a whole number from 0 to 100, written out");
    if (x.e.f64) return this.constant(numberOf(x.e).toFixed(digits), node);
    return this.glue(this.asText(x, node, "Rounding to a number of digits is not supported yet"), this.constant(digits ? `.${"0".repeat(digits)}` : "", node), node);
  }

  /** `xs.join(separator)` */
  joined(xs, node) {
    const by = node.arguments.length ? this.expr(node.arguments[0]) : this.constant(",", node);
    if (node.arguments.length > 1 || !isString(by.t)) throw new Refuse(node, "`.join()` is only supported with one text");
    const { core } = parts(xs.t.of);
    if (["array", "record", "union", "function"].includes(core?.k)) throw new Refuse(node, `making a text from \`${show(xs.t)}\` is not supported`);
    const empty = this.constant("", node);
    // What is missing leaves nothing behind.
    const each = (v) => {
      const { core } = parts(v.t);
      if (v.t === core) return this.asText(v, node);
      const t = core ? this.join(this.asText(val(v.e, core), node).t, empty.t, node) : empty.t;
      return val(this.deep(v, (v) => this.coerce(this.asText(v, node), t, node), this.coerce(empty, t, node)), t);
    };
    if (isLiteral(xs.e) && pure(by.e)) return xs.e.array.map((e) => each(val(e, xs.t.of))).reduce((all, v, i) => this.glue(i ? this.glue(all, by, node) : all, v, node), empty);
    const [out, item] = [val({ var: "out" }, TEXT), val({ var: "item" }, xs.t.of)];
    const add = (v) => ({ set: "out", value: this.coerce(this.glue(out, v, node), TEXT, node) });
    return this.helper("join", node, [["xs", xs], ["by", by]], TEXT, [
      { let: "out", type: toVir(TEXT), value: spelled("") },
      ...walk(xs.t.of, int(0), { if: op("int.lt", int(0), { var: "i" }), then: [add(val({ var: "by" }, by.t))], else: [] }, add(each(item))),
      { return: out.e },
    ]);
  }

  /** The number of units that a number of JavaScript stands for. More than there can be is as good as infinitely many. */
  count(e) {
    const most = num(2 ** 31);
    return op("f64.to_int", this.share(e, (x) => cond(op("f64.is_nan", x), num(0), op("f64.js_max", op("f64.neg", most), op("f64.js_min", op("f64.trunc", x), most)))));
  }

  /** The place in something of this length that `slice` means, where a negative number counts from the end. */
  place(e, length) {
    const whole = this.share(e, (v) => cond(op("f64.is_nan", v), num(0), op("f64.trunc", v)));
    return op("f64.to_int", this.share(whole, (w) => cond(op("f64.lt", w, num(0)), op("f64.js_max", op("f64.add", length, w), num(0)), op("f64.js_min", w, length))));
  }

  /** A number or a text that is written down. */
  constant(value, node) {
    if (typeof value === "number") return val(num(value), F64);
    if (typeof value === "boolean") return val(value ? yes : no, BOOL);
    if (value === undefined) return MISSING;
    const t = { k: "enum", values: [wellFormed(value, node)] };
    return val({ variant: nameOf(value), value: { unit: true }, type: toVir(t) }, t);
  }

  /** A built-in constant, or function as a value. */
  builtin({ of, name }, node) {
    if (of === "Number" && name in NUMBER_CONSTANTS) return val(num(Number[name]), F64);
    if (of === "Math" && typeof Math[name] === "number") return val(num(Math[name]), F64);
    if (of === "Number" ? name in NUMBER_TESTS : name in ROUND || name === "sign") return this.lw.native(`${of}.${name}`);
    throw new Refuse(node, `\`${of}.${name}\` is not supported here yet`);
  }

  property(node) {
    const name = node.name.text;
    if (ts.isIdentifier(node.expression)) {
      const parts = this.find(this.checker.getSymbolAtLocation(node.expression))?.parts;
      if (parts?.has(name)) {
        this.look(node.expression);
        return parts.get(name);
      }
      const known = this.lw.builtin(node);
      if (known) {
        this.look(node.expression);
        return this.builtin(known, node);
      }
    }
    const member = this.checker.getSymbolAtLocation(node)?.valueDeclaration;
    if (member && ts.isEnumMember(member) && ts.isIdentifier(this.look(node.expression))) return this.constant(this.lw.member(node, member), node);
    const of = this.expr(node.expression);
    return this.field(this.present(of, node.expression), name, node);
  }

  field(of, name, node) {
    if (isString(of.t) && name === "length") return this.worked([of], node, (s) => s.length) ?? val(op("int.to_f64", { len: this.coerce(of, TEXT, node) }), F64);
    if (of.t.k === "array" && name === "length") return val(op("int.to_f64", { len: of.e }), F64);
    if (of.t.k === "record" && of.t.tuple && name === "length") return val(this.after(of.e, num(of.t.fields.length)), F64);
    const field = of.t.k === "record" && of.t.fields.find((f) => f[0] === name);
    if (field) return val({ field: name, of: of.e }, readType(field[1]));
    if ((of.t.k === "union" || (of.t.k === "record" && !of.t.tuple)) && !(name in {})) {
      // What an object doesn't have reads as `undefined`.
      const read = (r) => (r.t.fields.some((f) => f[0] === name) ? this.field(r, name, node) : MISSING);
      const t = records(of.t).map((r) => read(val(of.e, r)).t).reduce((a, b) => this.join(a, b, node));
      return val(this.share(of.e, (o) => this.either(val(o, of.t), (r) => this.coerce(read(r), t, node))), t);
    }
    if (!parts(of.t).core || of.t.k === "option") throw new Refuse(node, `reading \`.${name}\` from a value that may be ${of.t.absent ?? of.t.k} is not supported here. Check for it first`);
    throw new Refuse(node, `\`.${name}\` is not supported yet`);
  }

  /** `of[key]`, where `key` is one of a few texts. */
  pickField(of, key, node) {
    const names = key.t.values.map((n) => checkName(n, node));
    const has = (n) => records(of.t).some((r) => r.fields.some((f) => f[0] === n));
    const read = (o, n) => (has(n) ? this.field(o, n, node) : MISSING);
    const t = names.map((n) => read(of, n).t).reduce((a, b) => this.join(a, b, node));
    const e = this.settle([of, key], (o, k) => this.share(o.e, (x) => this.share(k.e, (k) => names.reduceRight((rest, n) => {
      const e = this.coerce(read(val(x, of.t), n), t, node);
      return rest === undefined ? e : cond({ is: nameOf(n), of: k }, e, rest);
    }, undefined))));
    return [e, t];
  }

  /** `i` is a valid index of the array `xs`. */
  inside(i, xs) {
    const len = op("int.to_f64", { len: xs });
    return { and: [op("f64.is_whole", i), { and: [op("f64.le", num(0), i), op("f64.lt", i, len)] }] };
  }

  element(node) {
    const base = this.expr(node.expression);
    const of = this.present(base, node.expression);
    if (of.t.k === "record" && of.t.tuple) {
      const key = node.argumentExpression;
      const field = ts.isNumericLiteral(key) && of.t.fields.find((f) => f[0] === key.text);
      if (field) return this.look(key), val({ field: field[0], of: of.e }, field[1]);
      const i = this.index(key);
      if (of !== base && !pure(i)) throw new Refuse(node, "calling a function for the index is not supported here, because it runs before a missing tuple is noticed. Give its result a name first");
      const t = of.t.fields.map((f) => f[1]).reduce((a, b) => this.join(a, b, node), UNDEFINED);
      const e = this.settle([of, val(i, F64)], (o, i) => this.share(o.e, (x) => this.share(i.e, (k) => of.t.fields.reduceRight((rest, [n, f]) => cond(op("f64.eq", k, num(Number(n))), this.coerce(val({ field: n, of: x }, f), t, node), rest), this.coerce(MISSING, t, node)))));
      return { ...val(e, t), loose: ANY_WAY };
    }
    if (["record", "union"].includes(of.t.k) && !of.t.tuple) {
      const key = this.expr(node.argumentExpression);
      if (key.t.k !== "enum" || (of !== base && !pure(key.e))) throw new Refuse(node, "reading a computed field is only supported with a name that is one of a few known texts");
      return val(...this.pickField(of, key, node));
    }
    if (of.t.k !== "array" && !isString(of.t)) throw new Refuse(node, "reading a computed field is not supported yet");
    const i = this.index(node.argumentExpression);
    if (of !== base && !pure(i)) throw new Refuse(node, "calling a function for the index is not supported here, because it runs before a missing array is noticed. Give its result a name first");
    if (of.t.k === "array") return this.item(of.t, of.e, i);
    const known = this.worked([of, val(i, F64)], node, (s, i) => s[i]);
    if (known) return { ...known, loose: ANY_WAY };
    const none = { none: toVir(TEXT) };
    return { ...val(this.cases(this.item({ k: "array", of: INT }, this.coerce(of, TEXT, node), i), (e) => ({ some: units([e]) }), none), option(TEXT, "undefined")), loose: ANY_WAY };
  }

  /** The item `i` of the array `e`, or `undefined` if there is none. */
  item(t, e, i) {
    const split = (some, none) => this.share(e, (xs) => this.share(i, (k) => cond(this.inside(k, xs), some({ index: op("f64.to_int", k), of: xs }), none)));
    // An array of optional values gives `undefined` both for an absent item and past the end.
    if (t.of.k === "option" && t.of.absent === "undefined") return { ...val(split((e) => e, { none: toVir(t.of.of) }), t.of), loose: ANY_WAY };
    return { ...val(split((e) => ({ some: e }), { none: toVir(t.of) }), option(t.of, "undefined")), loose: ANY_WAY, split };
  }

  call(node, want) {
    const f = node.expression;
    if (isSplice(node)) {
      const root = rootIdentifier(f);
      if (!this.pre || !root || !this.comesFirst(node, this.checker.getSymbolAtLocation(root))) throw new Refuse(node, "`splice` is only supported here as a statement, or as the value of a variable");
      const { made, removed } = this.spliced(node, true);
      for (const s of made) s.line ??= this.line(node);
      this.pre.push(...made);
      return removed;
    }
    const known = !(ts.isIdentifier(f) && this.find(this.checker.getSymbolAtLocation(f))) && this.lw.builtin(f);
    // `Math.max`, or a method, which is told by its name.
    if (known) this.look(f, true);
    else if (ts.isPropertyAccessExpression(f)) this.look(f);
    if (node.arguments.some(ts.isSpreadElement)) {
      if (known?.of !== "Math" || !/^(min|max)$/.test(known.name)) throw new Refuse(node, "spreading arguments is not supported yet");
      const one = this.math(known.name, [val({ var: "total" }, F64), val({ var: "item" }, F64)], node);
      const xs = this.gather(node, node.arguments, { k: "array", of: F64 });
      return this.helper(known.name, node, [["xs", xs]], F64, [{ let: "total", type: "f64", value: this.math(known.name, [], node).e }, ...walk(F64, int(0), { set: "total", value: one.e }), { return: { var: "total" } }]);
    }
    const args = () => node.arguments.map((a) => this.expr(a));
    if (known?.of === "Math") return this.math(known.name, args(), node);
    if (this.lw.isGlobal(f, "Number") && node.arguments.length === 1) {
      this.look(f);
      return val(this.number(this.expr(node.arguments[0]), node, true), F64);
    }
    if (known && known.name in NUMBER_TESTS && node.arguments.length === 1) return this.known(`Number.${known.name}`, args(), node);
    if (this.lw.isGlobal(f, "parseInt") || (known?.of === "Number" && known.name === "parseInt")) {
      if (!known) this.look(f);
      return this.parsed(node);
    }
    if (ts.isPropertyAccessExpression(f)) {
      const name = f.name.text;
      if (name === "fromCharCode" && this.lw.isGlobal(f.expression, "String")) {
        this.look(f.expression);
        return this.fromCodes(node);
      }
      if (this.lw.isGlobal(f.expression, "Object") || this.lw.isGlobal(f.expression, "Array")) this.look(f.expression);
      if (this.lw.isGlobal(f.expression, "Object") && name === "is" && node.arguments.length === 2) {
        const [a, b] = node.arguments.map((x) => this.coerce(this.expr(x), F64, x));
        return val(op("f64.same", a, b), BOOL);
      }
      const made = ts.skipParentheses(f.expression);
      if (name === "fill" && (ts.isNewExpression(made) || ts.isCallExpression(made)) && this.lw.isGlobal(made.expression, "Array")) return this.filled(made, node, want);
      if (name === "from" && this.lw.isGlobal(f.expression, "Array")) return this.arrayFrom(node);
      if (name === "isArray" && this.lw.isGlobal(f.expression, "Array") && node.arguments.length === 1 && !ts.isSpreadElement(node.arguments[0])) return this.isArray(this.raw(ts.skipParentheses(node.arguments[0])));
      if (name === "filter" && ts.isArrayLiteralExpression(made) && made.elements.length && node.arguments.length === 1 && this.lw.isGlobal(node.arguments[0], "Boolean") && !made.elements.some((e) => ts.isSpreadElement(e) || ts.isOmittedExpression(e))) return this.sifted(made, node);
      if (ARRAY_METHODS.has(name) || name in TEXT_METHODS || ["toString", "toFixed", "join"].includes(name)) {
        const xs = this.present(this.expr(f.expression), f.expression);
        this.lw.method(name, xs.t);
        if (isString(xs.t) && name in TEXT_METHODS) return this.textMethod(name, xs, node);
        if (name === "toString" && !node.arguments.length && ["f64", "int", "bool", "enum", "text"].includes(xs.t.k)) return this.asText(xs, node);
        if (name === "toString" && xs.t.k === "f64") throw new Refuse(node, "`.toString()` is only supported without a base");
        if (name === "toFixed" && xs.t.k === "f64") return this.fixed(xs, node);
        if (name === "join" && xs.t.k === "array") return this.joined(xs, node);
        if (xs.t.k === "array" && name === "concat") return this.gather(node, node.arguments, want?.k === "array" ? want : xs.t, xs);
        if (xs.t.k === "array" && ARRAY_METHODS.has(name)) return this.arrayMethod(name, xs, node, node.arguments, want);
      }
      if (this.lw.isGlobal(f.expression, "Object") && ["keys", "values", "entries"].includes(name)) throw new Refuse(node, ORDER);
      throw new Refuse(node, `calling \`.${name}()\` is not supported yet`);
    }
    const far = ts.isIdentifier(f) && !this.find(this.checker.getSymbolAtLocation(f)) && !["Boolean", "Number", "String", "isNaN", "isFinite"].some((name) => this.lw.isGlobal(f, name));
    const g = far ? this.lw.value(this.lw.target(this.look(f))) : this.expr(f);
    const { fn, home } = this.lw.values.get(g.t.id) ?? {};
    if (!fn) return this.run(g, args(), node);
    const own = this.instance(fn, node);
    const given = new Map([...(home?.given ?? []), ...(own ?? [])]);
    const values = node.arguments.map((a, i) => this.expr(a, fn.parameters[i] && this.lw.parameterType(fn.parameters[i], given)));
    return this.run(g, values, node, own);
  }

  /** The types that the type parameters of `fn` stand for in this call, if TypeScript says so. With overloads, it only knows them for the overload. */
  instance(fn, call) {
    const signature = fn.typeParameters && this.checker.getResolvedSignature(call);
    if (signature?.declaration !== fn) return undefined;
    const types = this.checker.getTypeArgumentsForResolvedSignature(signature) ?? [];
    const own = new Map();
    try {
      fn.typeParameters.forEach((p, i) => types[i] && own.set(this.checker.getSymbolAtLocation(p.name), fromTs(this.checker, types[i], call, this.given)));
    } catch (e) {
      if (e instanceof Refuse) return undefined;
      throw e;
    }
    return own;
  }

  /** Calls the function `f` with these values. `near` gives what it needs from around it, which only matters inside a helper. */
  run(f, values, node, own, near = (c) => this.reach(c.root, c.symbol).e) {
    if (f.t.k !== "function") throw new Refuse(node, `this calls \`${show(f.t)}\`, which is not a function that can be read`);
    const { fn, home, native } = this.lw.values.get(f.t.id);
    if (native) return this.known(native, values, node);
    const label = fn.name?.text ?? (ts.isVariableDeclaration(fn.parent) && ts.isIdentifier(fn.parent.name) ? fn.parent.name.text : "callback");
    if (this.lw.replaced(fn.getSourceFile()).has(fn)) throw new Refuse(node, `\`${label}\` is replaced by something else while the program runs`);
    const { name, params, result, captures } = this.lw.function(fn, label, values.map((v) => v.t), home, own);
    if (!params || !result || !captures) throw new Refuse(node, "recursion is not supported yet");
    // JavaScript drops any value that the function has no parameter for.
    if (!values.slice(params.length).every((v) => pure(v.e))) throw new Refuse(node, "too many arguments");
    const args = params.map((p, i) => this.coerce(values[i] ?? MISSING, p.t, node.arguments?.[i] ?? node));
    return val(this.after(f.e, { call: name, args: [...captures.map(near), ...args] }), result);
  }

  /** Calls one of the functions that every program has. */
  known(name, [v, ...more], node) {
    if (!v || (more.length && !more.every((x) => pure(x.e)))) throw new Refuse(node, `calling \`${name}\` this way is not supported yet`);
    if (name === "Boolean") return val(this.truthy(v, node), BOOL);
    if (name === "Number") return val(this.number(v, node, true), F64);
    if (name === "String") return this.asText(v, node);
    const [of, test] = name.split(".");
    if (of === "Math") return this.math(test, [v], node);
    if (!test) return val(this.share(this.number(v, node), NUMBER_TESTS[name]), BOOL);
    // Unlike the global `isNaN`, these don't turn a missing value into NaN first.
    return val(this.deep(v, (v) => this.share(this.number(v, node), NUMBER_TESTS[test]), no), BOOL);
  }

  /** A VIR function of its own for one place in the code, and the call of it. */
  helper(label, node, params, result, body, captures = []) {
    const { file, line } = this.lw.place(node);
    const name = `${file}#${label}@${line}:${node.getStart()}$${this.lw.count++}`;
    placed(body, line);
    this.lw.functions.push({ name, file, line, params: [...params.map(([n, v]) => [n, toVir(v.t)]), ...captures.map((c) => [c.name, toVir(c.t)])], result: toVir(result), body });
    return val({ call: name, args: [...params.map(([, v]) => v.e), ...captures.map((c) => this.reach(c.root, c.symbol).e)] }, result);
  }

  /** A tuple with `...xs` in it, where `xs` is a tuple too: only then it is known how many items there are. */
  tupled(node, want) {
    const params = [];
    const items = [];
    node.elements.forEach((item, n) => {
      if (ts.isOmittedExpression(item)) throw new Refuse(item, "a hole in an array is not supported yet");
      const spread = ts.isSpreadElement(this.look(item));
      const v = this.expr(spread ? item.expression : item, spread ? undefined : want.fields[items.length]?.[1]);
      if (spread && !v.t.tuple) throw new Refuse(item, `spreading \`${show(v.t)}\` is only supported in an array, and not where the number of items has to be known`);
      const name = `x${n}`;
      params.push([name, v]);
      items.push(...(spread ? v.t.fields.map(([field, t]) => val({ field, of: { var: name } }, t)) : [val({ var: name }, v.t)]));
    });
    if (items.length !== want.fields.length) throw new Refuse(node, `this has ${items.length} items, where \`${show(want)}\` is expected`);
    return this.helper("tuple", node, params, want, [{ return: { record: want.fields.map(([f, t], i) => [f, this.coerce(items[i], t, node)]) } }]);
  }

  /** A new array of type `t` with these items, some of which are `...xs`. With `first`, they go behind that array, as `concat` does it. */
  gather(node, items, t, first) {
    const params = first ? [["xs", first]] : [];
    const push = (v) => ({ push: "out", value: this.coerce(v, t.of, node) });
    const all = (n, of) => ({ while: op("int.lt", { var: "i" }, { len: { var: n } }), body: [push(val({ index: { var: "i" }, of: { var: n } }, of))], step: [{ set: "i", value: op("int.add", { var: "i" }, int(1)) }] });
    const body = first ? [all("xs", first.t.of)] : [];
    items.forEach((item, n) => {
      if (ts.isOmittedExpression(item)) throw new Refuse(item, "a hole in an array is not supported yet");
      const spread = ts.isSpreadElement(this.look(item));
      // `concat` spreads an argument that is an array, and a tuple is one.
      const v = this.listed(this.expr(spread ? item.expression : item, spread ? t : t.of), item, spread);
      const { core } = parts(v.t);
      const several = core?.k === "array" || core?.tuple;
      const name = `x${n}`;
      params.push([name, v]);
      if (first && several && v.t !== core) throw new Refuse(item, `adding \`${show(v.t)}\` with \`.concat()\` is not supported`);
      if (v.t.k === "array" && (spread || first)) body.push({ set: "i", value: int(0) }, all(name, v.t.of));
      else if (v.t.tuple && (spread || first)) body.push(...v.t.fields.map(([f, of]) => push(val({ field: f, of: { var: name } }, of))));
      else if (spread) throw new Refuse(item, `spreading \`${show(v.t)}\` is not supported yet`);
      else body.push(push(val({ var: name }, v.t)));
    });
    return this.helper("gather", node, params, t, [{ let: "i", type: "int", value: int(0) }, list(t), ...body, { return: { var: "out" } }]);
  }

  /** `v` for a place that takes its items: for a text, these are its characters. */
  listed(v, node, wanted = true) {
    if (wanted && isString(v.t)) this.lw.note("String.prototype[Symbol.iterator]", "builtins");
    return wanted && isString(v.t) ? val(this.lw.text("characters", node, this.coerce(v, TEXT, node)), { k: "array", of: TEXT }) : v;
  }

  /** `["a", on && "b"].filter(Boolean)`. What is false goes away, so it needs no type. */
  sifted(made, node) {
    this.look(this.look(node.expression).expression, false);
    this.look(made);
    this.callback(node.arguments[0]);
    const all = made.elements.map((e) => this.sure(e)).filter((v) => parts(v.t).core);
    if (!all.length) throw new Refuse(node, "nothing can be left of this array");
    const t = { k: "array", of: all.map((v) => parts(v.t).core).reduce((a, b) => this.join(a, b, node)) };
    const put = (v, n) => {
      const x = v.t.k === "option" ? val({ unwrap: { var: `x${n}` } }, v.t.of) : val({ var: `x${n}` }, v.t);
      const push = { if: this.truthy(x, node), then: [{ push: "out", value: this.coerce(x, t.of, node) }], else: [] };
      return v.t.k === "option" ? { if: { is_some: { var: `x${n}` } }, then: [push], else: [] } : push;
    };
    return this.helper("sifted", node, all.map((v, n) => [`x${n}`, v]), t, [list(t), ...all.map(put), { return: { var: "out" } }]);
  }

  /** The value of `e`, or `undefined` in place of some that are false: only for where these are dropped. */
  sure(e) {
    this.look(e);
    if (ts.isParenthesizedExpression(e)) return this.sure(e.expression);
    const either = ts.isConditionalExpression(e) ? [e.condition, () => this.sure(e.whenTrue), () => this.sure(e.whenFalse)] : ts.isBinaryExpression(e) && e.operatorToken.kind === K.AmpersandAmpersandToken ? [e.left, () => this.sure(e.right), () => MISSING] : undefined;
    const v = either ? this.choose(this.condition(either[0]), either[1](), either[2](), e) : this.expr(e);
    const { core, ...absent } = parts(v.t);
    if (e.kind === K.FalseKeyword || (!core && pure(v.e))) return MISSING;
    if (!core) throw new Refuse(e, "this is never there");
    return absent.undefined || absent.null ? val(this.deep(v, (v) => ({ some: v.e }), { none: toVir(core) }), option(core, "undefined")) : v;
  }

  /** An array of a given length. `make` gives each item. */
  sized(label, node, length, item, params, captures) {
    const t = { k: "array", of: item.t };
    const n = { var: "n" };
    return this.helper(label, node, [["n", val(length, F64)], ...params], t, [
      { if: { and: [op("f64.is_whole", n), { and: [op("f64.le", num(0), n), op("f64.le", n, num(4294967295))] }] }, then: [], else: [{ fail: "throw", msg: "RangeError: Invalid array length" }] },
      list(t),
      { let: "i", type: "int", value: int(0) },
      { while: op("int.lt", { var: "i" }, op("f64.to_int", n)), body: [{ push: "out", value: item.e }], step: [{ set: "i", value: op("int.add", { var: "i" }, int(1)) }] },
      { return: { var: "out" } },
    ], captures);
  }

  /** `new Array(n).fill(x)` */
  filled(made, node, want) {
    if (made.arguments?.length !== 1 || node.arguments.length !== 1) throw new Refuse(node, "`.fill()` is only supported as `new Array(n).fill(x)`");
    this.look(this.look(made).expression);
    const n = this.expr(made.arguments[0]);
    if (n.t.k !== "f64") throw new Refuse(made, `\`new Array(n)\` is only supported with a number, and this is \`${show(n.t)}\``);
    const t = want?.k === "array" ? want : this.softType(node);
    const x = this.expr(node.arguments[0], t?.of);
    // The length is checked first.
    if (!pure(x.e)) throw new Refuse(node.arguments[0], "calling a function here is not supported yet. Give its result a name first");
    const of = t?.of ?? x.t;
    if (!parts(of).core) throw new Refuse(node, `an array of \`${show(of)}\` is not supported`);
    return this.sized("fill", node, n.e, val({ var: "x" }, of), [["x", val(this.coerce(x, of, node), of)]]);
  }

  /** `Array.from(xs)`, `Array.from(xs, f)` and `Array.from({ length: n }, f)` */
  arrayFrom(node) {
    const [from, f, ...more] = node.arguments;
    if (!from || more.length) throw new Refuse(node, "`Array.from` is only supported with one or two arguments");
    const only = ts.isObjectLiteralExpression(from) && from.properties.length === 1 && from.properties[0];
    if (!only || !ts.isPropertyAssignment(only) || only.name.text !== "length") {
      const xs = this.listed(this.expr(from), from);
      if (xs.t.k !== "array") throw new Refuse(from, `\`Array.from\` of \`${show(xs.t)}\` is not supported yet`);
      return f ? this.arrayMethod("map", xs, node, [f]) : this.arrayMethod("slice", xs, node, []);
    }
    if (!f) throw new Refuse(node, "an array of `undefined` is not supported. Give `Array.from` a function for the items");
    this.look(from);
    const n = this.number(this.expr(this.look(only).initializer), only.initializer);
    const captures = [];
    const item = this.run(this.callback(f), [MISSING, val(op("int.to_f64", { var: "i" }), F64)], node, undefined, (c) => (captures.push(c), { var: c.name }));
    if (!parts(item.t).core) throw new Refuse(node, `an array of \`${show(item.t)}\` is not supported`);
    // Unlike `new Array(n)`, this rounds the length, and takes NaN and anything below zero for zero.
    const length = this.share(n, (x) => cond(op("f64.lt", num(0), x), op("f64.trunc", x), num(0)));
    return this.sized("from", node, length, item, [], captures);
  }

  /** `xs.every(f)` and its relatives: a VIR function with a loop. `xs` can't change on the way, because no callback can change it. `kept` says that the caller puts the sorted array in its place. */
  arrayMethod(name, xs, node, args = node.arguments, want) {
    const most = { reduce: 2, slice: 2, reverse: 0, toReversed: 0 }[name] ?? 1;
    if (args.length > most || (args.length === 0 && most && name !== "slice")) throw new Refuse(node, `\`.${name}()\` with ${args.length} arguments is not supported yet`);
    const [all, i, item] = [{ var: "xs" }, { var: "i" }, val({ var: "item" }, xs.t.of)];
    const params = [["xs", xs]];
    const position = op("int.to_f64", i);
    const each = (first, ...body) => walk(xs.t.of, first, ...body);
    let f;
    const captures = [];
    const ask = (...before) => {
      const given = [...before, item, val(position, F64)];
      // `Array.from` doesn't give the array.
      if (args === node.arguments) given.push(val(all, xs.t));
      // It could keep the array itself, and so see later changes.
      const by = args === node.arguments && this.lw.values.get(f.t.id).fn?.parameters.length >= given.length && this.isChanged(node.expression.expression);
      if (by) throw new Refuse(node, `\`${by.getText()}\` is changed in this function and also shared, which is not supported yet`);
      return this.run(f, given, node, undefined, (c) => (captures.push(c), { var: c.name }));
    };
    const compare = (wanted) => {
      const x = this.expr(args[0], xs.t.of);
      params.push(["x", x]);
      return wanted(item, val({ var: "x" }, x.t));
    };
    let result, body;
    if (["every", "some", "find", "findIndex", "filter", "map", "reduce", "sort", "toSorted"].includes(name)) f = this.callback(args[0]);
    if (["sort", "reverse"].includes(name) && !xs.kept && !isFresh(node.expression.expression)) {
      // What is returned can't be seen under its other name any more.
      if (this.inline || !(ts.isReturnStatement(outer(node).parent) || this.isLast(node.expression.expression))) throw new Refuse(node, `\`.${name}()\` changes the array itself, so it is only supported on a copy, as in \`[...xs].${name}(${name === "sort" ? "..." : ""})\`, or as a statement of its own for an array that this function made`);
      this.owned(node.expression.expression);
    }
    switch (name) {
      case "reverse":
      case "toReversed":
        result = xs.t;
        body = [list(result), ...each(int(0), { push: "out", value: { index: op("int.sub", op("int.sub", { len: all }, i), int(1)), of: all } }), { return: { var: "out" } }];
        break;
      case "sort":
      case "toSorted": {
        if (parts(xs.t.of).undefined) throw new Refuse(node, "sorting an array that can have `undefined` in it is not supported yet");
        result = xs.t;
        body = this.sorted(xs.t, node, (a, b) => {
          const v = this.run(f, [val(a, xs.t.of), val(b, xs.t.of)], node, undefined, (c) => (captures.includes(c) || captures.push(c), { var: c.name }));
          if (!this.lw.quiet(v.e)) throw new Refuse(node, "sorting is only supported with a function that can't throw and has no loop, because JavaScript doesn't say which items it is called with");
          return this.number(v, node);
        });
        break;
      }
      case "every":
      case "some": {
        const test = this.truthy(ask(), node);
        result = BOOL;
        body = [...each(int(0), { if: name === "some" ? test : not(test), then: [{ return: name === "some" ? yes : no }], else: [] }), { return: name === "some" ? no : yes }];
        break;
      }
      case "find":
      case "findIndex": {
        const none = name === "find" ? this.item(xs.t, all, num(-1)) : val(num(-1), F64);
        result = none.t;
        body = [...each(int(0), { if: this.truthy(ask(), node), then: [{ return: name === "find" ? this.coerce(item, result) : position }], else: [] }), { return: none.e }];
        break;
      }
      case "at": {
        params.push(["n", val(this.number(this.expr(args[0]), args[0]), F64)]);
        const n = cond(op("f64.is_nan", { var: "n" }), num(0), op("f64.trunc", { var: "n" }));
        const found = this.item(xs.t, all, this.share(n, (n) => cond(op("f64.lt", n, num(0)), op("f64.add", op("int.to_f64", { len: all }), n), n)));
        result = found.t;
        body = [{ return: found.e }];
        break;
      }
      case "filter":
        result = xs.t;
        body = [list(result), ...each(int(0), { if: this.truthy(ask(), node), then: [{ push: "out", value: item.e }], else: [] }), { return: { var: "out" } }];
        break;
      case "map": {
        const made = ask();
        if (made.t.k === "undefined" || made.t.k === "null") throw new Refuse(node, `an array of \`${made.t.k}\` is not supported`);
        result = this.mapped(made, want, node);
        body = [list(result), ...each(int(0), { push: "out", value: this.coerce(made, result.of, node) }), { return: { var: "out" } }];
        break;
      }
      case "reduce": {
        result = args.length > 1 ? (this.softType(node) ?? this.textType(node)) : xs.t.of;
        const first = args.length > 1 && this.expr(args[1], result);
        result ??= first.t;
        const total = val({ var: "total" }, result);
        const start = args.length > 1 ? { var: "start" } : { index: int(0), of: all };
        if (args.length > 1) params.push(["start", val(this.coerce(first, result, args[1]), result)]);
        const empty = { if: op("int.eq", { len: all }, int(0)), then: [{ fail: "throw", msg: "TypeError: Reduce of empty array with no initial value" }], else: [] };
        const step = { set: "total", value: this.coerce(ask(total), result, node) };
        body = [...(args.length > 1 ? [] : [empty]), { let: "total", type: toVir(result), value: start }, ...each(int(args.length > 1 ? 0 : 1), step), { return: total.e }];
        break;
      }
      case "includes": {
        // Like `===`, but NaN is the same as NaN.
        const nan = (v) => (v.t.k === "f64" ? op("f64.is_nan", v.e) : v.t.k === "option" ? this.cases(v, (e) => nan(val(e, v.t.of)), no) : no);
        const test = compare((a, b) => ({ or: [this.equal(a, b, node), { and: [nan(a), nan(b)] }] }));
        result = BOOL;
        body = [...each(int(0), { if: test, then: [{ return: yes }], else: [] }), { return: no }];
        break;
      }
      case "indexOf": {
        const test = compare((a, b) => this.equal(a, b, node));
        result = F64;
        body = [...each(int(0), { if: test, then: [{ return: position }], else: [] }), { return: num(-1) }];
        break;
      }
      case "slice": {
        const [from, to] = args.map((a) => this.expr(a));
        params.push(["from", val(from ? this.number(from, args[0]) : num(0), F64)]);
        // Only an end that is missing means the end of the array. NaN means 0.
        params.push(["to", val(!to || to.t.k === "undefined" ? (to ? this.after(to.e, num(Infinity)) : num(Infinity)) : to.t.k === "option" && to.t.absent === "undefined" ? this.cases(to, (e) => this.number(val(e, to.t.of), args[1]), num(Infinity)) : this.number(to, args[1]), F64)]);
        const length = op("int.to_f64", { len: all });
        result = xs.t;
        const [loop, walk] = each(this.place({ var: "from" }, length), { if: op("int.lt", i, { var: "end" }), then: [{ push: "out", value: item.e }], else: [{ break: true }] });
        body = [list(result), { let: "end", type: "int", value: this.place({ var: "to" }, length) }, loop, walk, { return: { var: "out" } }];
      }
    }
    return this.helper(name, node, params, result, body, captures);
  }

  /**
   * Sorts `xs` by inserting each item. JavaScript doesn't say which way it sorts, but if `compare` never contradicts itself for these items, every
   * way gives the same. So this checks that it doesn't: the items have places in a row, and any two of them compare as their places do.
   */
  sorted(t, node, compare) {
    const [i, j] = [{ var: "i" }, { var: "j" }];
    const before = (k) => op("int.sub", k, int(1));
    const at = (k, of = "out") => ({ index: k, of: { var: of } });
    const less = (e) => op("f64.lt", e, num(0));
    const more = (e) => op("f64.lt", num(0), e);
    const level = (e) => and(not(less(e)), not(more(e)));
    const up = (name) => [{ set: name, value: op("int.add", { var: name }, int(1)) }];
    const row = { k: "array", of: INT };
    const gap = { gap: `the function given to \`.${node.expression.name.text}()\` contradicts itself for some items, for example because of NaN, and then JavaScript does not say what the result is` };
    const both = (test, other) => and(test({ var: "ab" }), other({ var: "ba" }));
    return [
      list(t),
      ...walk(t.of, int(0), { push: "out", value: { var: "item" } }, { let: "j", type: "int", value: i }, {
        while: { and: [op("int.lt", int(0), j), more(compare(at(before(j)), at(j)))] },
        body: [{ let: "low", type: toVir(t.of), value: at(j) }, { set_index: "out", index: j, value: at(before(j)) }, { set_index: "out", index: before(j), value: { var: "low" } }],
        step: [{ set: "j", value: before(j) }],
      }),
      { let: "places", type: toVir(row), value: { array: [], elem: "int", max: CAPACITY } },
      { set: "i", value: int(0) },
      {
        while: op("int.lt", i, { len: { var: "out" } }),
        body: [
          { push: "places", value: cond(op("int.lt", int(0), i), op("int.add", at(before(i), "places"), cond(less(compare(at(before(i)), at(i))), int(1), int(0))), int(0)) },
          { let: "k", type: "int", value: int(0) },
          {
            while: op("int.le", { var: "k" }, i),
            body: [
              { let: "ab", type: "f64", value: compare(at({ var: "k" }), at(i)) },
              { let: "ba", type: "f64", value: compare(at(i), at({ var: "k" })) },
              { if: cond(op("int.lt", at({ var: "k" }, "places"), at(i, "places")), both(less, more), both(level, level)), then: [], else: [gap] },
            ],
            step: up("k"),
          },
        ],
        step: up("i"),
      },
      { return: { var: "out" } },
    ];
  }

  /** The array of what a callback gives: as the wanted type, if that is what TypeScript's own says less about. */
  mapped(made, want, node) {
    const of = want && parts(want).core?.k === "array" && parts(want).core.of;
    if (of && isReference(of) && !sameType(of, made.t)) {
      try {
        this.coerce(val({ var: "x" }, made.t), of, node);
        return { k: "array", of };
      } catch (e) {
        if (!(e instanceof Refuse)) throw e;
      }
    }
    return { k: "array", of: made.t };
  }

  callback(node) {
    const f = this.expr(node);
    if (f.t.k !== "function" || !pure(f.e)) throw new Refuse(node, "only a function that can be read can be given to an array method here");
    return f;
  }

  math(name, values, node) {
    const args = values.map((v) => this.number(v, node));
    if (name in ROUND && args.length === 1) return val(op(ROUND[name], args[0]), F64);
    if (name === "min" || name === "max") {
      const start = num(name === "min" ? Infinity : -Infinity);
      return val(args.length ? args.reduce((a, b) => op(`f64.js_${name}`, a, b)) : start, F64);
    }
    if (name === "sign" && args.length === 1) {
      return val(this.share(args[0], (y) => cond(op("f64.lt", num(0), y), num(1), cond(op("f64.lt", y, num(0)), num(-1), y))), F64);
    }
    if (name === "pow" && args.length === 2) return val(this.power(...args, node), F64);
    if (name === "imul" && args.length === 2) return val(op("bv.to_f64", op("bv.mul", ...args.map((x) => op("f64.to_int32", x)))), F64);
    if (name === "clz32" && args.length === 1) {
      // One less for each power of two that it reaches.
      const zeros = (n, low, high) => (low === high ? num(32 - low) : cond(op("f64.lt", n, num(2 ** ((low + high) >> 1))), zeros(n, low, (low + high) >> 1), zeros(n, ((low + high) >> 1) + 1, high)));
      return val(this.share(op("bv.to_f64", op("f64.to_uint32", args[0])), (n) => zeros(n, 0, 32)), F64);
    }
    const why = { random: "because it gives something else each time", fround: "because rounding to 32 bits can't be followed yet", f16round: "because rounding to 16 bits can't be followed yet", imul: "with this many arguments", clz32: "with this many arguments" };
    throw new Refuse(node, `\`Math.${name}\` is not supported, ${why[name] ?? "because its exact result can differ between machines"}`);
  }

  arrayLiteral(node, want) {
    if (want?.k === "record" && want.tuple && node.elements.some(ts.isSpreadElement)) return this.tupled(node, want);
    if (want?.k === "record" && want.tuple && want.fields.length === node.elements.length) {
      return val({ record: node.elements.map((e, i) => [String(i), this.coerce(this.expr(e, want.fields[i][1]), want.fields[i][1], e)]) }, want);
    }
    if (want?.k === "option") return this.arrayLiteral(node, want.of);
    let t = want?.k === "array" ? want : undefined;
    // Which texts these can be is known better here than by TypeScript, for which they are strings.
    if (!t && node.elements.length && !this.softType(node) && !node.elements.some((e) => ts.isSpreadElement(e) || ts.isOmittedExpression(e)) && (this.textType(node)?.k ?? "array") === "array") {
      const items = node.elements.map((e) => this.expr(e));
      t = { k: "array", of: items.map((v) => v.t).reduce((a, b) => this.join(a, b, node)) };
      if (items.length <= CAPACITY) return val({ array: items.map((v, i) => this.coerce(v, t.of, node.elements[i])), elem: toVir(t.of), max: CAPACITY }, t);
    }
    if (!t) {
      const own = this.checker.getTypeAtLocation(node);
      if (node.elements.length === 0) throw new Refuse(node, "the type of this empty array is unclear. Write it down, as in `const xs: number[] = []`");
      // TypeScript takes `["a", "b"]` for an array of any strings.
      const texts = node.elements.every(ts.isStringLiteralLike) && [...new Set(node.elements.map((e) => wellFormed(e.text, e)))].sort();
      const [one] = node.elements;
      // What `any` hides is clear for a copy.
      t = texts ? { k: "array", of: { k: "enum", values: texts } } : (this.softType(node) || (node.elements.length === 1 && ts.isSpreadElement(one) && this.apart(() => this.listed(this.expr(one.expression), one))[1].t) || this.textType(node) || fromTs(this.checker, own, node, this.given));
      if (t.k === "record") return this.arrayLiteral(node, t);
    }
    if (node.elements.some(ts.isSpreadElement)) return this.gather(node, node.elements, t);
    if (node.elements.length > CAPACITY) throw new Refuse(node, `an array of more than ${CAPACITY} items is not supported yet`);
    const items = node.elements.map((e) => {
      if (ts.isOmittedExpression(e)) throw new Refuse(e, "a hole in an array is not supported yet");
      return this.coerce(this.expr(e, t.of), t.of, e);
    });
    return val({ array: items, elem: toVir(t.of), max: CAPACITY }, t);
  }

  /** The kind of object that a literal is meant to be, going by its names and by what is written out in it. */
  meant(node, want) {
    const { core } = want ? parts(want) : {};
    if (core?.k !== "union") return core?.k === "record" ? core : undefined;
    const could = (t, e) => {
      const { core } = parts(t);
      const value = { [K.TrueKeyword]: true, [K.FalseKeyword]: false }[e.kind] ?? (ts.isNumericLiteral(e) ? Number(e.text) : undefined);
      if (ts.isStringLiteralLike(e)) return core?.k === "enum" && core.values.includes(e.text);
      return value === undefined || core?.k !== "only" || core.value === value;
    };
    const kinds = records(core).filter((t) => node.properties.every((p) => {
      const field = p.name && t.fields.find((f) => f[0] === p.name.text);
      return field ? !ts.isPropertyAssignment(p) || could(field[1], ts.skipParentheses(p.initializer)) : !p.name;
    }));
    return kinds.length === 1 ? kinds[0] : undefined;
  }

  /** The object that `...e` copies from. For a missing one, and for the `c` of `c && { ... }` if it is false, that is `undefined`: nothing to copy. */
  spread(e, wanted) {
    this.look(e);
    if (ts.isParenthesizedExpression(e)) return this.spread(e.expression, wanted);
    const empty = (e) => ts.isObjectLiteralExpression(e) && !e.properties.length;
    if (empty(e)) return MISSING;
    if (ts.isConditionalExpression(e)) return this.choose(this.condition(e.condition), this.spread(e.whenTrue, wanted), this.spread(e.whenFalse, wanted), e);
    const kind = ts.isBinaryExpression(e) && e.operatorToken.kind;
    if (kind === K.AmpersandAmpersandToken) return this.choose(this.condition(e.left), this.spread(e.right, wanted), MISSING, e);
    if ([K.BarBarToken, K.QuestionQuestionToken].includes(kind) && empty(ts.skipParentheses(e.right))) {
      this.look(e.right, true);
      return this.spread(e.left, wanted);
    }
    const v = this.expr(e, wanted);
    const { core, ...absent } = parts(v.t);
    if (!core) return val(this.after(v.e, MISSING.e), UNDEFINED);
    if (!["record", "union"].includes(core.k) || core.tuple) throw new Refuse(e, `spreading \`${show(v.t)}\` is not supported yet`);
    return absent.undefined || absent.null ? val(this.deep(v, (v) => ({ some: v.e }), { none: toVir(core) }), option(core, "undefined")) : v;
  }

  /** The field `own` of something spread, over the one that was there `before`. */
  over(before, own, name, node) {
    const { t } = own;
    if (t.k !== "option" || t.absent !== "undefined") return own;
    // A field that is missing keeps the earlier value, and one that is there with `undefined` in it does not.
    if (!t.gone) return val(this.cases(own, (e) => e, { gap: unsure(name), type: toVir(t.of) }), t.of);
    const all = this.join(t.of, before.t, node);
    return val(this.cases(own, (e) => this.coerce(val(e, t.of), all, node), this.coerce(before, all, node)), all);
  }

  objectLiteral(node, want) {
    const wanted = this.meant(node, want);
    // Every value that is worked out, in order. One without a name is spread.
    const names = [];
    const values = [];
    for (const p of node.properties) {
      this.look(p);
      if (ts.isSpreadAssignment(p)) {
        const v = this.spread(p.expression, wanted);
        if (v.t.k === "option" && v.t.of.k === "union") throw new Refuse(p, `spreading \`${show(v.t)}\` is not supported yet`);
        names.push(undefined);
        values.push(v);
        continue;
      }
      if (!ts.isPropertyAssignment(p) && !ts.isShorthandPropertyAssignment(p)) throw new Refuse(p, "only plain `name: value` fields are supported here yet");
      if (!ts.isIdentifier(p.name) && !ts.isStringLiteral(p.name)) throw new Refuse(p.name, "a computed field name is not supported");
      checkName(p.name.text, p.name);
      const hint = wanted?.fields.find((f) => f[0] === p.name.text)?.[1];
      let v;
      if (ts.isPropertyAssignment(p)) v = this.expr(p.initializer, hint);
      else {
        const symbol = this.checker.getShorthandAssignmentValueSymbol(p);
        const local = this.find(symbol);
        if (!local) throw new Refuse(p, `write \`${p.name.text}: ${p.name.text}\` here`);
        if (isReference(local.t) && this.changed.has(symbol)) this.checkShared(p.name, local.captured);
        v = local.unset ? this.identifier(p.name, symbol) : val(local.e, local.t);
      }
      names.push(p.name.text);
      values.push(v);
    }
    if (values.length === 0) {
      const { core } = want ? parts(want) : {};
      if (core?.k !== "record" || core.tuple) throw new Refuse(node, "an empty object is not supported yet");
      return val(this.coerce(val(MISSING.e, { k: "record", tuple: false, fields: [] }), core, node), core);
    }
    // The object for these values. Its fields are in the order of the type.
    const build = (vs) => {
      const fields = new Map();
      vs.forEach((v, i) => {
        if (names[i] !== undefined) return fields.set(names[i], v);
        if (v.t.k === "undefined") return;
        const maybe = v.t.k === "option";
        for (const [name, t] of (maybe ? v.t.of : v.t).fields) {
          const own = val({ field: name, of: maybe ? { unwrap: v.e } : v.e }, t);
          const before = fields.get(name);
          if (!maybe) fields.set(name, before ? this.over(before, own, name, node) : own);
          else if (before) fields.set(name, this.choose({ is_some: v.e }, this.over(before, own, name, node), before, node));
          else {
            const { undefined: missing = "gone", ...there } = parts(t);
            if (t.k === "undefined") throw new Refuse(node, `spreading \`${name}: undefined\` where it is not always spread is not supported yet`);
            const all = whole({ ...there, undefined: missing });
            fields.set(name, val(cond({ is_some: v.e }, this.coerce(own, all, node), { none: toVir(all.of) }), all));
          }
        }
      });
      if (!fields.size) throw new Refuse(node, "an empty object is not supported yet");
      const all = [...fields].sort(([a], [b]) => (a < b ? -1 : 1));
      return val({ record: all.map(([n, v]) => [n, v.e]) }, { k: "record", tuple: false, fields: all.map(([n, v]) => [n, v.t]) });
    };
    // The same for each kind of object that something spread can be.
    const each = (vs, use) => {
      const i = vs.findIndex((v, i) => names[i] === undefined && v.t.k === "union");
      return i < 0 ? use(build(vs)) : this.either(vs[i], (r) => each(vs.with(i, r), use));
    };
    let t;
    // Then the other fields are used in more than one place, and still only worked out once.
    const several = values.some((v, i) => names[i] === undefined && ["union", "option"].includes(v.t.k));
    const e = this.settle(values, (...vs) => {
      const all = (i, done) => i === vs.length ? finish(done) : names[i] === undefined || several ? this.share(vs[i].e, (o) => all(i + 1, [...done, val(o, vs[i].t)])) : all(i + 1, [...done, vs[i]]);
      const finish = (done) => {
        each(done, (v) => ((t = t ? this.join(t, v.t, node) : v.t), no));
        return each(done, (v) => this.coerce(v, t, node));
      };
      return all(0, []);
    });
    // As the wanted type, if it is one for sure, so that `c ? { a: 1 } : { b: 2 }` is a choice between two values of one type.
    const union = want && parts(want).core;
    return union?.k === "union" && t.k === "record" && this.fits(val({ var: "x" }, t), union) === yes ? val(this.coerce(val(e, t), union, node), union) : val(e, t);
  }
}

export const spotOf = (node) => `${node.getSourceFile().fileName}:${node.kind}:${node.pos}`;
/** An error in holdsup itself. It only stops the contract that it is in the way of. */
export const bug = (e, node) => {
  const text = `holdsup stopped here with an error of its own, which is a bug in holdsup: ${e?.message ?? e}`;
  // But the stack can also run out inside of TypeScript, and what that says about other code from then on is anyone's guess. So `translate` starts
  // again from nothing, without this place.
  if (e instanceof RangeError && /call stack/.test(e.message)) throw Object.assign(e, { lost: e.lost ?? (node && [spotOf(node), text]) });
  return text;
};
export const GENERIC = "This function is generic, and TypeScript found no types for it that fit this contract. Write a small function with the types that you mean, such as `const mine = (xs: number[]): number => sum(xs)`, and a contract for that";
const UNSEEN = "holdsup found out about this change too late to follow it, which is a bug in holdsup";
const unsure = (name, where = "") => `\`${name}\` can be missing here, or be there and be undefined, which makes a difference${where}. \`exactOptionalPropertyTypes\` in tsconfig.json rules out the second`;
const ORDER = "going through the fields of an object is not supported, because their order and any field that is there but undefined can make a difference";
/** An implicit `any`, on a parameter or in a pattern. It gets the type of what it is given. */
const UNTYPED = new Set([7006, 7031]);
const ROUND = { floor: "f64.floor", ceil: "f64.ceil", trunc: "f64.trunc", round: "f64.js_round", abs: "f64.abs", sqrt: "f64.sqrt" };
const ARRAY_METHODS = new Set(["every", "some", "filter", "map", "reduce", "find", "findIndex", "at", "includes", "indexOf", "slice", "concat", "sort", "toSorted", "reverse", "toReversed"]);
/** The methods of texts, and what they take. */
const TEXT_METHODS = {
  __proto__: null,
  at: "number", charAt: "number?", charCodeAt: "number", codePointAt: "number", concat: "", endsWith: "text", includes: "text number?", indexOf: "text number?", lastIndexOf: "text", padEnd: "number text?",
  padStart: "number text?", repeat: "number", replace: "text text", replaceAll: "text text", slice: "number? number?", split: "text?", startsWith: "text number?", substring: "number number?", toLowerCase: "", toUpperCase: "",
  trim: "", trimEnd: "", trimStart: "",
};
/** So many texts, or combinations of them, are told apart one by one. */
const MANY = 64;
const MUTATORS = new Set(["push", "pop", "shift", "unshift", "splice", "sort", "reverse", "fill", "copyWithin"]);

const NUMBER = {
  [K.PlusToken]: "f64.add",
  [K.MinusToken]: "f64.sub",
  [K.AsteriskToken]: "f64.mul",
  [K.SlashToken]: "f64.div",
  [K.PercentToken]: "f64.rem",
  [K.LessThanToken]: "f64.lt",
  [K.LessThanEqualsToken]: "f64.le",
  [K.GreaterThanToken]: "swap f64.lt",
  [K.GreaterThanEqualsToken]: "swap f64.le",
};
const BIGINT = {
  [K.PlusToken]: "int.add",
  [K.MinusToken]: "int.sub",
  [K.AsteriskToken]: "int.mul",
  [K.SlashToken]: "int.truncdiv",
  [K.PercentToken]: "int.truncmod",
  [K.LessThanToken]: "int.lt",
  [K.LessThanEqualsToken]: "int.le",
  [K.GreaterThanToken]: "swap int.lt",
  [K.GreaterThanEqualsToken]: "swap int.le",
};
const BITS = {
  [K.AmpersandToken]: "bv.and",
  [K.BarToken]: "bv.or",
  [K.CaretToken]: "bv.xor",
  [K.LessThanLessThanToken]: "bv.shl",
  [K.GreaterThanGreaterThanToken]: "bv.shr",
  [K.GreaterThanGreaterThanGreaterThanToken]: "bv.shr",
};
const COMPOUND = {
  [K.PlusEqualsToken]: K.PlusToken,
  [K.MinusEqualsToken]: K.MinusToken,
  [K.AsteriskEqualsToken]: K.AsteriskToken,
  [K.SlashEqualsToken]: K.SlashToken,
  [K.PercentEqualsToken]: K.PercentToken,
  [K.AsteriskAsteriskEqualsToken]: K.AsteriskAsteriskToken,
  [K.AmpersandEqualsToken]: K.AmpersandToken,
  [K.BarEqualsToken]: K.BarToken,
  [K.CaretEqualsToken]: K.CaretToken,
  [K.LessThanLessThanEqualsToken]: K.LessThanLessThanToken,
  [K.GreaterThanGreaterThanEqualsToken]: K.GreaterThanGreaterThanToken,
  [K.GreaterThanGreaterThanGreaterThanEqualsToken]: K.GreaterThanGreaterThanGreaterThanToken,
};
const LAZY_ASSIGNMENT = new Set([K.AmpersandAmpersandEqualsToken, K.BarBarEqualsToken, K.QuestionQuestionEqualsToken]);
const NUMBER_CONSTANTS = { MAX_SAFE_INTEGER: 1, MIN_SAFE_INTEGER: 1, MAX_VALUE: 1, MIN_VALUE: 1, EPSILON: 1, NaN: 1, POSITIVE_INFINITY: 1, NEGATIVE_INFINITY: 1 };
const NUMBER_TESTS = {
  isNaN: (x) => op("f64.is_nan", x),
  isFinite: (x) => op("f64.is_finite", x),
  isInteger: (x) => op("f64.is_whole", x),
  isSafeInteger: (x) => ({ and: [op("f64.is_whole", x), op("f64.le", op("f64.abs", x), num(Number.MAX_SAFE_INTEGER))] }),
};
const NAMES = {
  [K.AwaitExpression]: "`await`",
  [K.YieldExpression]: "`yield`",
  [K.TryStatement]: "`try`",
  [K.LabeledStatement]: "a label",
  [K.ClassDeclaration]: "a class inside a function",
  [K.ClassExpression]: "a class",
  [K.ThisKeyword]: "`this`",
  [K.SuperKeyword]: "`super`",
  [K.TaggedTemplateExpression]: "a tagged template",
  [K.RegularExpressionLiteral]: "a regular expression",
  [K.DeleteExpression]: "`delete`",
  [K.VoidExpression]: "`void`",
};

/** Methods of the standard library that always finish, and call nothing that they are given. */
const HARMLESS = /^(String|Number|Boolean|BigInt|to(String|Fixed|Precision|Exponential|LocaleString|UpperCase|LowerCase)|join|stringify|trim|slice|concat|setPrototypeOf|abs|floor|ceil|round|trunc|min|max|isInteger|isNaN|isFinite)$/;

/** A value of this type runs no code of the project when it is turned into text. */
function plainData(checker, type) {
  const F = ts.TypeFlags;
  if (type.isUnion()) return type.types.every((t) => plainData(checker, t));
  if (checker.isArrayType(type)) return plainData(checker, checker.getTypeArguments(type)[0]);
  return (type.flags & (F.NumberLike | F.StringLike | F.BooleanLike | F.BigIntLike | F.Undefined | F.Null)) !== 0;
}

/** A JavaScript file without `import` or `export`. */
export const isCommonJs = (file) => ts.isSourceFileJS(file) && !file.statements.some((s) => ts.isImportDeclaration(s) || ts.isExportDeclaration(s) || ts.isExportAssignment(s) || s.modifiers?.some((m) => m.kind === K.ExportKeyword));

/** Whether the name of this function can be seen outside its block depends on how the file is run. */
const inBlock = (n) => ts.isFunctionDeclaration(n) && !ts.isSourceFile(n.parent) && !ts.isFunctionLike(n.parent.parent) && !ts.isModuleBlock(n.parent);

/** Only a promise that something exists elsewhere. */
export const ambient = (decl) => (ts.getCombinedNodeFlags(decl) & ts.NodeFlags.Ambient) !== 0 || decl.getSourceFile().isDeclarationFile;

const list = (t) => ({ let: "out", type: toVir(t), value: { array: [], elem: toVir(t.of), max: CAPACITY } });
/** In a helper, runs `body` for each `item` of `xs`. */
const walk = (of, first, ...body) => [
  { let: "i", type: "int", value: first },
  { while: op("int.lt", { var: "i" }, { len: { var: "xs" } }), body: [{ let: "item", type: toVir(of), value: { index: { var: "i" }, of: { var: "xs" } } }, ...body], step: [{ set: "i", value: op("int.add", { var: "i" }, int(1)) }] },
];

const isString = (t) => t.k === "enum" || t.k === "text";
/** The number that `num` made this from. */
const numberOf = (e) => new Float64Array(new BigUint64Array([BigInt(e.f64)]).buffer)[0];
/** JavaScript writes out all digits of these. */
const plainNumber = (x) => Number.isInteger(x) && Math.abs(x) <= 2 ** 53;

const isSplice = (e) => ts.isCallExpression(e) && ts.isPropertyAccessExpression(e.expression) && e.expression.name.text === "splice";
const isLiteral = (e) => "array" in e;
/** An expression with the parentheses around it. */
const outer = (e) => (ts.isParenthesizedExpression(e.parent) ? outer(e.parent) : e);

/** Nothing of these is there when the code runs: types, signs such as `+` that say what the part around them is, and the name of a part. */
const isErased = (n) => isType(n) || ts.isTypeParameterDeclaration(n) || (ts.isToken(n) && !ts.isExpression(n)) || ((ts.isIdentifier(n) || ts.isLiteralExpression(n)) && [n.parent.name, n.parent.propertyName].includes(n));
/** These do nothing by themselves. What is in them is looked at. */
const HOLDS = new Set([K.ParenthesizedExpression, K.AsExpression, K.SatisfiesExpression, K.TypeAssertionExpression, K.NonNullExpression, K.Block, K.VariableDeclarationList, K.CaseBlock, K.CaseClause, K.DefaultClause, K.ObjectBindingPattern, K.ArrayBindingPattern]);

/** The expression makes a new array or object that nothing else refers to, all the way down. */
function isFresh(e) {
  if (ts.isParenthesizedExpression(e) || ts.isAsExpression(e) || ts.isSatisfiesExpression(e)) return isFresh(e.expression);
  if (ts.isCallExpression(e) && ts.isPropertyAccessExpression(e.expression) && ["sort", "reverse"].includes(e.expression.name.text)) return isFresh(e.expression.expression);
  if (ts.isCallExpression(e) && ts.isPropertyAccessExpression(e.expression)) return ["toSorted", "toReversed", "map", "filter", "slice", "splice", "concat", "fill", "from", "split"].includes(e.expression.name.text);
  return ts.isArrayLiteralExpression(e) || ts.isObjectLiteralExpression(e);
}

/** The place that an expression changes: the left side of an assignment, or what `++` works on. Nothing if it changes nothing by itself. */
export function written(n) {
  const assigns = ts.isBinaryExpression(n) && n.operatorToken.kind >= K.FirstAssignment && n.operatorToken.kind <= K.LastAssignment;
  const steps = (ts.isPrefixUnaryExpression(n) || ts.isPostfixUnaryExpression(n)) && [K.PlusPlusToken, K.MinusMinusToken].includes(n.operator);
  return assigns || steps ? ts.skipParentheses(assigns ? n.left : n.operand) : undefined;
}

/** The variable that a place or a value is in, if that is all there is to it. */
function rootIdentifier(e) {
  while (ts.isPropertyAccessExpression(e) || ts.isElementAccessExpression(e) || ts.isParenthesizedExpression(e)) e = e.expression;
  return ts.isIdentifier(e) ? e : undefined;
}

function alwaysLeaves(statements) {
  const s = statements.at(-1);
  if (!s) return false;
  if (ts.isBlock(s)) return alwaysLeaves(s.statements);
  if (ts.isIfStatement(s)) return !!s.elseStatement && alwaysLeaves([s.thenStatement]) && alwaysLeaves([s.elseStatement]);
  return ts.isReturnStatement(s) || ts.isThrowStatement(s) || ts.isContinueStatement(s);
}

function throwMessage(e) {
  if (ts.isNewExpression(e) && ts.isIdentifier(e.expression)) {
    const m = e.arguments?.[0];
    return m && ts.isStringLiteralLike(m) ? `${e.expression.text}: ${m.text}` : e.expression.text;
  }
  return "throw";
}
