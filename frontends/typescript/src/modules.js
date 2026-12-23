// What depends on how the files of a project are put together: which of them runs first, and who changes what a file exports.

import ts from "typescript";
import { dirname } from "node:path";
import { isCommonJs, written } from "./lower.js";
import { isType } from "./types.js";

const K = ts.SyntaxKind;
export const isImport = (n) => ts.isCallExpression(n) && n.expression.kind === K.ImportKeyword;
export const isRequire = (n) => ts.isCallExpression(n) && ts.isIdentifier(n.expression) && n.expression.text === "require" && n.arguments.length === 1;
/** The outermost expression that is the same value: parentheses and types change nothing. */
const outermost = (n) => {
  while (ts.isParenthesizedExpression(n.parent) || (isImport(n) && ts.isAwaitExpression(n.parent)) || ts.isAsExpression(n.parent) || ts.isNonNullExpression(n.parent) || ts.isSatisfiesExpression(n.parent) || ts.isTypeAssertionExpression(n.parent)) n = n.parent;
  return n;
};
const decorated = (n) => ts.isDecorator(n) || !!ts.forEachChild(n, decorated);
/** Functions that only read the object that they get first, and those of them that give what is in it. */
const READS = /^(console\.\w+|Object\.(keys|values|entries|freeze|isFrozen|hasOwn|getOwnPropertyNames))$/;
const GIVES = /^Object\.(values|entries)$/;
/** Functions that change the object that they get first. */
export const WRITES = /^(Object\.(assign|definePropert(y|ies)|setPrototypeOf)|Reflect\.(set|defineProperty|deleteProperty|setPrototypeOf)|[\w.]+\.(spyOn|stub|replaceProperty)|([\w.]+\.)?mock\.method)$/;
/** A `this` that belongs to the function `n`, or to nothing around `n` that could give it one. */
const ownThis = (n) => ts.forEachChild(n, (c) => c.kind === K.ThisKeyword || (!((ts.isFunctionLike(c) && !ts.isArrowFunction(c)) || ts.isClassLike(c)) && ownThis(c)));

export class Modules {
  /** `resolve` says which file a name means in a file, and `settings` what every config that has a say in a file sets. */
  constructor(program, resolve, settings) {
    this.program = program;
    this.checker = program.getTypeChecker();
    this.resolve = resolve;
    this.settings = settings;
    this.found = { edges: new Map(), circles: new Map(), reads: new Map(), mentions: new Map(), es: new Map() };
  }

  once(kind, file, make) {
    const all = this.found[kind];
    if (!all.has(file)) all.set(file, make());
    return all.get(file);
  }

  /** A file with code. One in `node_modules` counts too: it can be a link to another package of the same project. */
  project(file) {
    return !!file && !file.isDeclarationFile;
  }

  /**
   * Whether an import or export is still there after compiling. Most tools compile each file by itself and only drop what the file itself
   * shows to be a type, or not to be used. So nothing here may depend on what is in another file.
   */
  runs(d) {
    const file = d.getSourceFile();
    if (ts.isSourceFileJS(file)) return true;
    // Node.js runs `.ts` files too, and only takes the types out of them.
    const all = /\.[cm]?ts$/.test(d.moduleSpecifier.text) || this.settings(file.fileName).some((o) => o.verbatimModuleSyntax || o.preserveValueImports || o.importsNotUsedAsValues);
    if (ts.isExportDeclaration(d)) return !d.isTypeOnly && (all || !d.exportClause || ts.isNamespaceExport(d.exportClause) || !d.exportClause.elements.length || d.exportClause.elements.some((e) => !e.isTypeOnly));
    const clause = d.importClause;
    if (!clause || all) return !clause?.isTypeOnly;
    const names = clause.namedBindings;
    if (names && ts.isNamedImports(names) && !clause.name && !names.elements.length) return true;
    return !clause.isTypeOnly && [clause, ...(!names ? [] : ts.isNamespaceImport(names) ? [names] : names.elements)].some((e) => e.name && !e.isTypeOnly && this.mentions(file).has(e.name.text));
  }

  /** Whether a file is an ES module when it runs, so that nothing can change what it exports. Without a sure sign it may be compiled to CommonJS. */
  isEs(file) {
    return this.once("es", file, () => {
      if (this.settings(file.fileName).some((o) => o.module === ts.ModuleKind.CommonJS) || /\.c[jt]s$/.test(file.fileName)) return false;
      const manifest = ts.findConfigFile(dirname(file.fileName), ts.sys.fileExists, "package.json");
      return /\.m[jt]s$/.test(file.fileName) || (!!manifest && ts.readConfigFile(manifest, ts.sys.readFile).config?.type === "module");
    });
  }

  /** The names that a file uses for more than a type, going by its text alone. */
  mentions(file) {
    return this.once("mentions", file, () => {
      const out = new Set();
      // A decorator can get the types of what it is on, and JSX uses a name that isn't there.
      const types = decorated(file);
      if (file.languageVariant === ts.LanguageVariant.JSX) for (const o of [{}, ...this.settings(file.fileName)]) for (const name of ["React", o.jsxFactory, o.jsxFragmentFactory, o.reactNamespace, ...(/@jsx(?:Frag)?\s+[\w$]+/g.exec(file.text) ?? []).map((t) => t.split(/\s+/)[1])]) if (name) out.add(name.split(".")[0]);
      const visit = (n) => {
        if (ts.isImportDeclaration(n) || (!types && isType(n))) return;
        if (ts.isExportDeclaration(n)) {
          if (!n.moduleSpecifier && !n.isTypeOnly && n.exportClause) for (const e of n.exportClause.elements) if (!e.isTypeOnly) out.add((e.propertyName ?? e.name).text);
        } else if (ts.isIdentifier(n) && !(ts.isPropertyAccessExpression(n.parent) && n.parent.name === n) && !(ts.isPropertyAssignment(n.parent) && n.parent.name === n)) out.add(n.text);
        else ts.forEachChild(n, visit);
      };
      visit(file);
      return out;
    });
  }

  /** The files of the project that this one loads. `unseen` is a place that loads one which can't be told. */
  edges(file) {
    return this.once("edges", file, () => {
      const out = { to: new Set(), unseen: undefined };
      const add = (specifier) => {
        const name = this.resolve(file.fileName, specifier.text);
        const to = name && this.program.getSourceFile(name);
        if (this.project(to)) out.to.add(to);
        else if (/\.[cm]?[jt]sx?$/.test(name ?? "") && !/[\\/]node_modules[\\/]/.test(name)) out.unseen ??= specifier;
      };
      const waits = (n) => !ts.isFunctionLike(n) && (ts.isAwaitExpression(n) || (ts.isForOfStatement(n) && !!n.awaitModifier) || !!ts.forEachChild(n, waits));
      const waiting = waits(file);
      const calls = (n) => {
        // `import()` runs later, unless the file waits for it.
        if (isRequire(n) || (waiting && isImport(n))) {
          if (ts.isStringLiteralLike(n.arguments[0])) add(n.arguments[0]);
          else out.unseen ??= n;
        } else if (ts.isIdentifier(n) && this.isLoader(n)) out.unseen ??= n;
        ts.forEachChild(n, calls);
      };
      for (const s of file.statements) {
        if ((ts.isImportDeclaration(s) || ts.isExportDeclaration(s)) && s.moduleSpecifier && this.runs(s)) add(s.moduleSpecifier);
        if (ts.isImportEqualsDeclaration(s) && ts.isExternalModuleReference(s.moduleReference) && !s.isTypeOnly) add(s.moduleReference.expression);
      }
      calls(file);
      return out;
    });
  }

  /** The file of the project that `require` loads in TypeScript, where the result has no type. */
  untyped(n) {
    if (!ts.isStringLiteralLike(n.arguments[0]) || this.checker.getSymbolAtLocation(n.arguments[0])) return;
    const file = this.program.getSourceFile(this.resolve(n.getSourceFile().fileName, n.arguments[0].text) ?? "");
    return this.project(file) ? file : undefined;
  }

  /** `require` that is handed on, or made: what it loads can't be followed. */
  isLoader(n) {
    const p = n.parent;
    if (ts.isImportSpecifier(p) || ts.isTypeOfExpression(p) || isType(p)) return false;
    if (n.text === "createRequire") return !(ts.isCallExpression(p) && ts.isVariableDeclaration(p.parent) && ts.isIdentifier(p.parent.name) && p.parent.name.text === "require") && !(ts.isPropertyAccessExpression(p) && p.name === n && ts.isCallExpression(p.parent) && ts.isVariableDeclaration(p.parent.parent) && p.parent.parent.name.getText() === "require");
    // A text that is there to read counts only if it can get at another file.
    if (n.text === "eval") return ts.isCallExpression(p) && p.expression === n && !(p.arguments.length === 1 && ts.isStringLiteralLike(p.arguments[0]) && !/require|import|module|exports|this|global|eval|Function|\\/.test(p.arguments[0].text));
    if (n.text !== "require" || (this.isName(n) && !ts.isPropertyAccessExpression(p))) return false;
    if (ts.isPropertyAccessExpression(p)) return p.name === n;
    return !isRequire(p) || p.expression !== n;
  }

  /** The files that load this one and are loaded by it, however indirectly. Which of them runs first depends on where the program starts. */
  circle(file) {
    return this.once("circles", file, () => {
      const reach = (next) => {
        const seen = new Set([file]);
        for (const f of seen) for (const g of next(f)) seen.add(g);
        return seen;
      };
      const forward = reach((f) => this.edges(f).to);
      const back = new Map();
      for (const f of forward) for (const g of this.edges(f).to) (back.get(g) ?? back.set(g, []).get(g)).push(f);
      const backward = reach((f) => back.get(f) ?? []);
      const blind = [...forward].find((f) => this.edges(f).unseen);
      return { files: backward, blind: blind && this.edges(blind).unseen };
    });
  }

  /** Everything that the code of a file mentions while it loads, and everything that this mentions in turn. A function that is mentioned may be called. */
  reads(file) {
    return this.once("reads", file, () => {
      const seen = new Set();
      const left = [];
      const touch = (symbol) => {
        if (symbol && symbol.flags & ts.SymbolFlags.Alias) symbol = this.checker.getAliasedSymbol(symbol);
        for (let d of symbol?.declarations ?? []) {
          if (seen.has(d) || !this.project(d.getSourceFile())) continue;
          seen.add(d);
          if (ts.isSourceFile(d)) for (const s of this.checker.getExportsOfModule(symbol)) touch(s);
          else {
            if (ts.isBindingElement(d)) d = ts.findAncestor(d, ts.isVariableDeclaration) ?? d;
            // `exports.f = ...`
            if (ts.isExpression(d) && ts.isBinaryExpression(d.parent)) d = d.parent;
            left.push(d);
          }
        }
      };
      const all = (n) => {
        if (isType(n)) return;
        if (ts.isIdentifier(n)) {
          // `m.f` is about `f`, and not about everything in `m`.
          const symbol = (ts.isShorthandPropertyAssignment(n.parent) && this.checker.getShorthandAssignmentValueSymbol(n.parent)) || this.checker.getSymbolAtLocation(n);
          if (!(ts.isPropertyAccessExpression(n.parent) && n.parent.expression === n && this.module(n))) touch(symbol);
        } else if (isRequire(n) && this.untyped(n)) touch(this.untyped(n).symbol);
        else if (isRequire(n) && !(ts.isPropertyAccessExpression(n.parent) || ts.isVariableDeclaration(n.parent) || ts.isExpressionStatement(n.parent))) touch(this.checker.getSymbolAtLocation(n.arguments[0]));
        ts.forEachChild(n, all);
      };
      // Making a function runs nothing in it. It is looked at where it is mentioned.
      const value = (e) => {
        if (ts.isParenthesizedExpression(e) || ts.isAsExpression(e) || ts.isSatisfiesExpression(e)) value(e.expression);
        else if (ts.isArrayLiteralExpression(e)) e.elements.forEach(value);
        else if (ts.isObjectLiteralExpression(e)) {
          for (const p of e.properties) {
            if (p.name && ts.isComputedPropertyName(p.name)) all(p.name);
            if (ts.isPropertyAssignment(p)) value(p.initializer);
            else if (!ts.isMethodDeclaration(p) && !ts.isAccessor(p)) all(p);
          }
        } else if (!ts.isArrowFunction(e) && !ts.isFunctionExpression(e)) all(e);
      };
      for (const s of file.statements) {
        if (ts.isImportDeclaration(s) || ts.isExportDeclaration(s) || ts.isFunctionDeclaration(s)) continue;
        // At the end of the file, `using` calls what it was given.
        if (ts.isVariableStatement(s) && (s.declarationList.flags & ts.NodeFlags.Using) !== ts.NodeFlags.Using) for (const d of s.declarationList.declarations) ts.isIdentifier(d.name) ? d.initializer && value(d.initializer) : all(d);
        else if (ts.isExportAssignment(s)) value(s.expression);
        else if (ts.isClassDeclaration(s) && !decorated(s)) {
          s.heritageClauses?.forEach(all);
          for (const m of s.members) {
            if (m.name && ts.isComputedPropertyName(m.name)) all(m.name);
            if (ts.isClassStaticBlockDeclaration(m)) all(m);
            else if (ts.isPropertyDeclaration(m) && m.initializer && ts.getCombinedModifierFlags(m) & ts.ModifierFlags.Static) value(m.initializer);
          }
        } else all(s);
      }
      while (left.length) all(left.pop());
      return seen;
    });
  }

  /** Why the value of a `const` may not be there yet when something reads it. Declared functions are there from the start. */
  early(decl) {
    const file = decl.getSourceFile();
    const { files, blind } = this.circle(file);
    if (blind) return { blind };
    const by = [...files].find((f) => f !== file && this.reads(f).has(decl));
    return by && { by };
  }

  /** The module that an expression stands for, as in `import * as m` or `require("./m")`. */
  module(n) {
    let symbol;
    if (isRequire(n) || isImport(n)) {
      symbol = this.checker.getSymbolAtLocation(n.arguments[0]);
      if (!symbol) return this.untyped(n);
    }
    else if (ts.isIdentifier(n) && ts.isShorthandPropertyAssignment(n.parent)) symbol = this.checker.getShorthandAssignmentValueSymbol(n.parent);
    else if (ts.isIdentifier(n) || ts.isPropertyAccessExpression(n)) symbol = this.checker.getSymbolAtLocation(ts.isIdentifier(n) ? n : n.name);
    if (symbol && symbol.flags & ts.SymbolFlags.Alias) symbol = this.checker.getAliasedSymbol(symbol);
    return symbol?.declarations?.find(ts.isSourceFile);
  }

  /**
   * The place that writes to what a file exports. Compiled to CommonJS, that is an ordinary object. When holdsup runs the code it is not,
   * so there the write does nothing.
   */
  changed(file) {
    return this.uses("written", file);
  }

  /** The place that hands on everything that a file exports, to something that can't be followed. */
  handed(file) {
    return this.uses("handed", file);
  }

  /** The built-ins that get everything that a file exports, and are known not to change it. */
  relied(file) {
    this.found.uses ??= this.findUses();
    return this.found.uses.relied.get(file) ?? [];
  }

  uses(kind, file) {
    this.found.uses ??= this.findUses();
    return this.found.uses[kind].get(file) ?? this.found.uses[kind].get(undefined);
  }

  /** Follows all the exports of a file, under every name that they get. The key `undefined` stands for a file that can't be told. */
  findUses() {
    const out = { written: new Map(), handed: new Map(), relied: new Map() };
    const mentions = new Map();
    const starts = [];
    const visit = (n) => {
      if (isType(n) || ts.isImportDeclaration(n) || ts.isExportDeclaration(n)) return;
      if (ts.isIdentifier(n)) {
        const symbol = this.symbol(n);
        if (symbol) (mentions.get(symbol) ?? mentions.set(symbol, []).get(symbol)).push(n);
      }
      if (this.isOwn(n)) starts.push([n, n.getSourceFile()]);
      const loads = isRequire(n) || isImport(n);
      if (loads && !ts.isStringLiteralLike(n.arguments[0])) starts.push([n, undefined]);
      if (ts.isIdentifier(n) && (this.isLoader(n) || this.isRegistry(n)) && !out.written.has(undefined)) out.written.set(undefined, n);
      const of = (loads || ts.isIdentifier(n) || ts.isPropertyAccessExpression(n)) && !this.isName(n) && this.module(n);
      if (of && this.project(of) && !(of === n.getSourceFile() && this.defines(n))) starts.push([n, of]);
      else if (of && ts.isCallExpression(n.parent)) out.relied.set(of, (out.relied.get(of) ?? new Set()).add("Object.defineProperty"));
      ts.forEachChild(n, visit);
    };
    // Packages from outside know nothing about the files of this project.
    for (const f of this.program.getSourceFiles()) if (this.project(f) && !/[\\/]node_modules[\\/]/.test(f.fileName)) visit(f);
    for (const [n, of] of starts) this.trace(n, of, mentions, out, new Map());
    return { ...out, mentions, starts };
  }

  /** Everything in the project that names this variable, apart from its declaration. */
  names(decl) {
    this.found.uses ??= this.findUses();
    return (this.found.uses.mentions.get(this.checker.getSymbolAtLocation(decl.name)) ?? []).filter((n) => n !== decl.name);
  }

  /** Whether other files can get at a variable, and the places that could do so without its name: `written` if they take it out of there, `handed` if they have all exports of its file. */
  around(decl) {
    const symbol = this.checker.getSymbolAtLocation(decl.name);
    const out = { exported: false, written: undefined, handed: undefined };
    const under = new Map();
    const exported = (file) => under.get(file) ?? under.set(file, this.checker.getExportsOfModule(file.symbol).filter((s) => (s.flags & ts.SymbolFlags.Alias ? this.checker.getAliasedSymbol(s) : s) === symbol).map((s) => s.name)).get(file);
    const files = this.program.getSourceFiles().filter((f) => this.project(f) && f.symbol && exported(f).length);
    out.exported = files.length > 0;
    const starts = this.found.uses.starts.filter(([, of]) => !of || files.includes(of));
    if (!files.length || !starts.length) return out;
    const names = new Set(files.flatMap(exported));
    const known = new Set(this.names(decl));
    const visit = (n) => {
      // `(lib as any).T`
      if (ts.isPropertyAccessExpression(n) && names.has(n.name.text) && !known.has(n.name)) out.written ??= n;
      if (ts.isBindingElement(n) && ts.isObjectBindingPattern(n.parent) && names.has((n.propertyName ?? n.name).text)) out.written ??= n;
      if (ts.isElementAccessExpression(n) && ts.isStringLiteralLike(n.argumentExpression) && names.has(n.argumentExpression.text)) out.written ??= n;
      ts.forEachChild(n, visit);
    };
    for (const f of this.program.getSourceFiles()) if (this.project(f) && !/[\\/]node_modules[\\/]/.test(f.fileName)) visit(f);
    for (const [n] of starts) {
      const e = outermost(n);
      if (!ts.isPropertyAccessExpression(e.parent) && !ts.isExpressionStatement(e.parent)) out.handed ??= n;
    }
    return out;
  }

  /** What a name stands for, through imports. */
  symbol(n) {
    const symbol = (ts.isShorthandPropertyAssignment(n.parent) && this.checker.getShorthandAssignmentValueSymbol(n.parent)) || this.checker.getSymbolAtLocation(n);
    return symbol && symbol.flags & ts.SymbolFlags.Alias ? this.checker.getAliasedSymbol(symbol) : symbol;
  }

  /** Finds out what happens to `n`, which is everything that the file `of` exports. */
  trace(n, of, mentions, out, seen) {
    const e = outermost(n);
    const p = e.parent;
    // One name can stand for several files.
    const known = seen.get(of) ?? seen.set(of, new Set()).get(of);
    if (known.has(e)) return;
    known.add(e);
    const on = (n, file = of) => this.trace(n, file, mentions, out, seen);
    const write = () => out.written.has(of) || out.written.set(of, n);
    // What a file exports, under this name if there is one, and the files whose exports are in there as a whole.
    const exported = (name, file = of) => (file ? this.checker.getExportsOfModule(file.symbol) : []).filter((s) => name === undefined || s.name === name).map((s) => (s.flags & ts.SymbolFlags.Alias ? this.checker.getAliasedSymbol(s) : s));
    const inner = (name, file) => exported(name, file).flatMap((s) => s.declarations?.find(ts.isSourceFile) ?? []);
    const hand = (file = of, done = new Set()) => {
      if (done.has(file)) return;
      out.handed.has(file) || out.handed.set(file, n);
      done.add(file);
      for (const f of inner(undefined, file)) hand(f, done);
    };
    const parts = () => inner().forEach((f) => hand(f));
    const follow = (symbol, file = of) => {
      for (const u of mentions.get(symbol) ?? []) if (u.parent.name !== u || ts.isShorthandPropertyAssignment(u.parent)) on(u, file);
        else if (ts.isPropertyAccessExpression(u.parent)) on(u.parent, file);
    };
    const bind = (name, file = of) => {
      if (ts.isIdentifier(name)) follow(this.checker.getSymbolAtLocation(name), file);
      else if (ts.isArrayBindingPattern(name)) hand(file);
      else for (const x of name.elements) for (const f of inner(x.dotDotDotToken ? undefined : (x.propertyName ?? x.name).text, file)) x.dotDotDotToken ? hand(f) : bind(x.name, f);
    };
    if (isImport(n) && !ts.isAwaitExpression(n.parent)) {
      // Without `await`, this is only a promise of the exports.
      const then = ts.isPropertyAccessExpression(p) && p.name.text === "then" && ts.isCallExpression(p.parent) && ts.skipParentheses(p.parent.arguments[0] ?? p);
      if (then && (ts.isArrowFunction(then) || ts.isFunctionExpression(then)) && !then.parameters[0]?.dotDotDotToken) then.parameters[0] && bind(then.parameters[0].name);
      else if (!ts.isExpressionStatement(p)) hand();
      return;
    }
    if (ts.isPropertyAccessExpression(p) || (ts.isElementAccessExpression(p) && p.expression === e)) {
      const name = ts.isPropertyAccessExpression(p) ? p.name.text : ts.isStringLiteralLike(p.argumentExpression) ? p.argumentExpression.text : undefined;
      const whole = outermost(p);
      const called = ts.isCallExpression(whole.parent) && whole.parent.expression === whole;
      // `m.f()` gives `f` all of `m` as its `this`.
      const own = (d) => d && this.project(d.getSourceFile()) && !ts.isClassLike(d) && ownThis(ts.isVariableDeclaration(d) && d.initializer && ts.isFunctionExpression(ts.skipParentheses(d.initializer)) ? ts.skipParentheses(d.initializer) : d);
      if (this.isWritten(whole) || (called && exported(name).some((s) => own(s.valueDeclaration)))) write();
      for (const f of inner(name)) on(p, f);
    } else if ((ts.isVariableDeclaration(p) || ts.isParameter(p) || ts.isBindingElement(p)) && p.initializer === e) bind(p.name);
    else if (((ts.isPropertyDeclaration(p) || ts.isPropertyAssignment(p)) && p.initializer === e) || ts.isShorthandPropertyAssignment(p)) {
      // What it is in can go anywhere.
      hand();
      follow(this.checker.getSymbolAtLocation(p.name));
      if (ts.isObjectLiteralExpression(p.parent)) follow(this.checker.getContextualType(p.parent)?.getProperty(p.name.text));
    } else if (ts.isCallExpression(p) && p.expression !== e) {
      const f = p.expression.getText();
      if (p.arguments[0] !== e ? f !== "Object.assign" : !READS.test(f)) p.arguments[0] === e && WRITES.test(f) ? write() : hand();
      else {
        if (/^Object\./.test(f)) out.relied.set(of, (out.relied.get(of) ?? new Set()).add(f));
        if (GIVES.test(f) || f === "Object.assign") parts();
      }
    } else if (ts.isBinaryExpression(p) && [K.BarBarToken, K.AmpersandAmpersandToken, K.QuestionQuestionToken, K.CommaToken].includes(p.operatorToken.kind)) {
      if (p.right === e || ![K.AmpersandAmpersandToken, K.CommaToken].includes(p.operatorToken.kind)) on(p);
    } else if (ts.isConditionalExpression(p)) {
      if (p.condition !== e) on(p);
    } else if (ts.isBinaryExpression(p) && written(p)) {
      if (p.right === e && ts.isIdentifier(written(p))) bind(written(p));
      else hand();
    } else if (ts.isSpreadAssignment(p) || ts.isSpreadElement(p)) parts();
    else if (!(ts.isCallExpression(p) || ts.isBinaryExpression(p) || ts.isExpressionStatement(p) || ts.isExportAssignment(p) || ts.isExternalModuleReference(p) || ts.isTypeOfExpression(p) || ts.isForInStatement(p) || ts.isIfStatement(p) || ts.isPrefixUnaryExpression(p))) hand();
  }

  /** `require.cache` and other ways from one file to all that are loaded. Asking whether this file is the first is fine. */
  isRegistry(n) {
    const p = n.parent;
    if (!(ts.isPropertyAccessExpression(p) || ts.isElementAccessExpression(p)) || p.expression !== n || !/^(require|module)$/.test(n.text)) return false;
    if (this.checker.getSymbolAtLocation(n)?.declarations?.some((d) => !ts.isSourceFile(d) && this.project(d.getSourceFile()) && !(ts.getCombinedNodeFlags(d) & ts.NodeFlags.Ambient) && d.name)) return false;
    if (ts.isElementAccessExpression(p) || /^(cache|children|extensions|constructor)$/.test(p.name.text)) return true;
    const q = outermost(p).parent;
    return /^(main|parent)$/.test(p.name.text) && !(ts.isPrefixUnaryExpression(q) || ts.isIfStatement(q) || (ts.isBinaryExpression(q) && !written(q) && ![K.BarBarToken, K.AmpersandAmpersandToken, K.QuestionQuestionToken, K.CommaToken].includes(q.operatorToken.kind)));
  }

  /** Another way to the exports of a file: `module` without `.exports`, or `this` outside of any function. */
  isOwn(n) {
    if (n.kind === K.ThisKeyword) return !ts.findAncestor(n, (p) => (ts.isFunctionLike(p) && !ts.isArrowFunction(p)) || ts.isClassLike(p));
    if (!isCommonJs(n.getSourceFile())) return false;
    return ts.isIdentifier(n) && n.text === "module" && !this.isName(n) && !(ts.isPropertyAccessExpression(n.parent) && n.parent.name.text === "exports") && ts.isExpressionNode(n);
  }

  /** A CommonJS file says what it exports, while it loads: `module.exports = ...`, `exports.a = exports.b = ...`. The runner compares the result with the text. */
  defines(n) {
    const p = n.parent;
    if (!isCommonJs(n.getSourceFile())) return false;
    if (ts.isCallExpression(p)) return /^Object\.defineProperty\(exports, "__esModule", \{ value: true \}\)$/.test(p.getText()) && ts.isExpressionStatement(p.parent) && ts.isSourceFile(p.parent.parent);
    let e = ts.isPropertyAccessExpression(p) && p.expression === n ? p : n;
    if (!ts.isPropertyAccessExpression(e)) return false;
    while (ts.isBinaryExpression(e.parent) && e.parent.operatorToken.kind === K.EqualsToken && (e.parent.left === e || ts.isBinaryExpression(e))) e = e.parent;
    return ts.isBinaryExpression(e) && ts.isExpressionStatement(e.parent) && ts.isSourceFile(e.parent.parent);
  }

  /** The name in a declaration, or the last part of `a.b`. */
  isName(n) {
    return n.parent.name === n && !ts.isShorthandPropertyAssignment(n.parent);
  }

  isWritten(place) {
    return isWritten(place);
  }
}

/** The place is changed: by an assignment, also one of a pattern, by a loop, `++` or `delete`. */
export function isWritten(place) {
  for (let n = place; n.parent; n = n.parent) {
    const p = n.parent;
    if (ts.isDeleteExpression(p)) return true;
    if (written(p)) return ts.isBinaryExpression(p) ? p.left === n : true;
    if ((ts.isForOfStatement(p) || ts.isForInStatement(p)) && p.initializer === n) return true;
    if (!(ts.isParenthesizedExpression(p) || ts.isArrayLiteralExpression(p) || ts.isObjectLiteralExpression(p) || ts.isPropertyAssignment(p) || ts.isShorthandPropertyAssignment(p) || ts.isSpreadElement(p) || ts.isSpreadAssignment(p))) return false;
  }
  return false;
}
