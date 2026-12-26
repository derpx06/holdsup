// Finds code of the project that replaces a built-in. The runner only notices that in files that the proof loads.

import ts from "typescript";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, relative, resolve, sep } from "node:path";
import { WRITES, isWritten } from "./modules.js";
import { isType } from "./types.js";

const K = ts.SyntaxKind;
const NAMES = "Array|BigInt|Boolean|Error|Function|Iterator|JSON|Math|Number|Object|String|Symbol";
const NAME = new RegExp(`^(${NAMES})$`);
const GLOBAL = /^(globalThis|global|window|self)$/;
/** The names that these have by themselves. */
const OWN = new Set(NAMES.split("|").map((n) => globalThis[n]).filter(Boolean).flatMap((o) => [o, o.prototype ?? {}]).flatMap(Object.getOwnPropertyNames));
/** The names in `globalThis` that are searched for: these, and each function there that the proofs use, such as `parseInt`. */
let WHOLE;
/** What a file has to have in it before it is worth reading: one of these for something else than to call it or its methods, or as in `.filter(Boolean)`. */
let HINT;
function searchFor(used) {
  WHOLE = new Set([...NAMES.split("|"), ...used.filter((n) => typeof globalThis[n] === "function")]);
  const any = [...WHOLE].join("|");
  HINT = new RegExp(`(?<!\\.\\w+\\((?=\\w+\\)))\\b(${any})\\b(?!\\s*(\\(|<|\\??\\.\\s*\\w+\\s*\\())|\\b(globalThis|global|window|self)\\b(?!\\s*\\??\\.\\s*(?!(${any})\\b)\\w)|\\b(__proto__|stubGlobal|constructor\\s*\\.\\s*prototype)\\b`);
}
/** Functions that only look at the object that they get. */
const LOOKS = /^(Object|Reflect)\.(create|getPrototypeOf|getOwnPropertyNames|getOwnPropertyDescriptors?|getOwnPropertySymbols|ownKeys|keys|values|entries|hasOwn|has|get|is|isFrozen|freeze|seal|preventExtensions)$/;
// ponytail: a project that takes longer to search than this is only searched in part, and the results say so. An index of names would do.
const TIME = 1500;
/** What only tests load, going by the names that test runners look for. A folder called `test` or `spec` says nothing, because it can be a part of the product. */
const TESTS = /(^|[\\/])(__tests__|__mocks__|cypress)[\\/]|(\.(test|spec|e2e|e2e-spec|cy)|[-_]test)\.\w+$|(^|[\\/])((jest|vitest|tests?)[.-]?setup|setup[.-]?(jest|vitest|tests?))\.\w+$/i;

/** And going by what it imports. */
const RUNNERS = /\b(from|import|require)\s*\(?\s*["'](node:test|bun:test|vitest|jest|mocha|chai|cypress|ava|tap|sinon|@jest\/|@playwright\/test|@testing-library\/)/;

const bare = (n) => {
  while (ts.isParenthesizedExpression(n.parent) || ts.isAsExpression(n.parent) || ts.isNonNullExpression(n.parent) || ts.isSatisfiesExpression(n.parent) || ts.isTypeAssertionExpression(n.parent)) n = n.parent;
  return n;
};
/** The name in `o.name` or `o["name"]`, if it is written out. */
const member = (n) => (ts.isPropertyAccessExpression(n) ? n.name.text : textOf(n.argumentExpression));
/** A name that is written out, or a symbol of the language, which code uses without naming it. */
const textOf = (n) => (!n ? undefined : ts.isStringLiteralLike(n) || ts.isNumericLiteral(n) ? n.text : /^Symbol\.[a-z]\w*$/.test(n.getText()) ? `[${n.getText()}]` : undefined);
/** Which names matter in the prototype of this one. Every object would get what is new in the one of `Object`. */
const prototypeOf = (e) => (/^(\w+\.)?Object$/.test(e.getText()) ? { has: () => true } : OWN);
const isAccess = (n) => ts.isPropertyAccessExpression(n) || ts.isElementAccessExpression(n);
const access = (n) => isAccess(n.parent) && n.parent.expression === n;

/** `X.name`, where nothing in front stands for `globalThis`. */
const partOf = (of, name) => (of === undefined || name === undefined ? undefined : name.startsWith("[") || of === "" ? of + name : `${of}.${name}`);
/** Whether Node.js has it by itself. This process has replaced nothing. */
const exists = (full) => full.split(".").reduce((o, k) => o?.[k], globalThis) !== undefined;

/**
 * Every place in a file that can replace a built-in: `name` for the last part of it, and `full` for all of it, as in `Array.prototype.at`, if
 * that is known. `sure` if nothing shows that this doesn't happen in Node.js.
 */
function places(file) {
  const all = [];
  // Other names for one of the objects, such as `const proto = Array.prototype`, with the part of the file that they are for.
  const names = [];
  const named = (n) => names.filter((x) => x.name === n.text && x.scope.pos <= n.pos && n.end <= x.scope.end).reduce((a, b) => (a && a.scope.end - a.scope.pos < b.scope.end - b.scope.pos ? a : b), undefined);
  /** What an expression stands for: `Array.prototype`, or nothing at all for `globalThis`. */
  const baseOf = (n) => {
    const e = ts.skipOuterExpressions(n);
    if (ts.isIdentifier(e)) return named(e) ? named(e).base : GLOBAL.test(e.text) ? "" : WHOLE.has(e.text) ? e.text : undefined;
    if (ts.isArrayLiteralExpression(e)) return "[]";
    if (!isAccess(e)) return undefined;
    const of = baseOf(e.expression);
    if (of === "[]") return member(e) === "__proto__" ? "Array.prototype" : member(e) === "constructor" ? "Array" : undefined;
    return partOf(of, member(e));
  };
  /** Whether a condition only holds, or with `not` only fails, where `full` is missing. */
  const missing = (n, full, not = false) => {
    const e = ts.skipOuterExpressions(n);
    if (ts.isPrefixUnaryExpression(e) && e.operator === K.ExclamationToken) return missing(e.operand, full, !not);
    if (ts.isCallExpression(e)) return not && ts.isPropertyAccessExpression(e.expression) && ((e.expression.name.text === "hasOwnProperty" && partOf(baseOf(e.expression.expression), textOf(e.arguments[0])) === full) || (e.expression.getText() === "Object.hasOwn" && partOf(baseOf(e.arguments[0]), textOf(e.arguments[1])) === full));
    if (!ts.isBinaryExpression(e)) return not && baseOf(e) === full;
    const kind = e.operatorToken.kind;
    if (kind === K.AmpersandAmpersandToken || kind === K.BarBarToken) return (kind === K.AmpersandAmpersandToken) !== not ? missing(e.left, full, not) || missing(e.right, full, not) : missing(e.left, full, not) && missing(e.right, full, not);
    if (kind === K.InKeyword) return not && partOf(baseOf(e.right), textOf(e.left)) === full;
    const same = kind === K.EqualsEqualsEqualsToken || kind === K.EqualsEqualsToken;
    if (!same && kind !== K.ExclamationEqualsEqualsToken && kind !== K.ExclamationEqualsToken) return false;
    return [[e.left, e.right], [e.right, e.left]].some(([x, y]) => {
      [x, y] = [ts.skipOuterExpressions(x), ts.skipOuterExpressions(y)];
      if (ts.isTypeOfExpression(x)) return baseOf(x.expression) === full && (textOf(y) === "undefined" ? same !== not : textOf(y) === "function" && same === not);
      return baseOf(x) === full && /^(undefined|null|void 0)$/.test(y.getText()) && same !== not;
    });
  };
  const leaves = (s) => ts.isReturnStatement(s) || ts.isThrowStatement(s) || (ts.isBlock(s) && s.statements.length > 0 && leaves(s.statements.at(-1)));
  /** Whether the place only does something where the built-in is missing, which is not so in Node.js. */
  const guarded = (node, full) => {
    if (!exists(full)) return false;
    for (let n = node; n.parent; n = n.parent) {
      const p = n.parent;
      if (ts.isIfStatement(p) && n !== p.expression && missing(p.expression, full, n === p.elseStatement)) return true;
      if (ts.isConditionalExpression(p) && n !== p.condition && missing(p.condition, full, n === p.whenFalse)) return true;
      if (ts.isBinaryExpression(p)) {
        const kind = p.operatorToken.kind;
        if (p.right === n && (kind === K.AmpersandAmpersandToken || kind === K.BarBarToken || kind === K.QuestionQuestionToken) && missing(p.left, full, kind !== K.AmpersandAmpersandToken)) return true;
        if (p.left === n && baseOf(n) === full) {
          if (kind === K.BarBarEqualsToken || kind === K.QuestionQuestionEqualsToken) return true;
          // `Math.trunc = Math.trunc || f` and `Math.trunc = Math.trunc ? Math.trunc : f`
          const to = ts.skipOuterExpressions(p.right);
          if (kind === K.EqualsToken && ts.isBinaryExpression(to) && [K.BarBarToken, K.QuestionQuestionToken].includes(to.operatorToken.kind) && baseOf(to.left) === full) return true;
          if (kind === K.EqualsToken && ts.isConditionalExpression(to) && ((baseOf(to.whenTrue) === full && missing(to.condition, full, true)) || (baseOf(to.whenFalse) === full && missing(to.condition, full)))) return true;
        }
      }
      // `if (Array.prototype.at) return;` further up
      if (p.statements?.includes(n)) for (const s of p.statements.slice(0, p.statements.indexOf(n))) if (ts.isIfStatement(s) && leaves(s.thenStatement) && missing(s.expression, full, true)) return true;
    }
    return false;
  };
  // `of` says which names matter in an object, and whether handing it on does.
  const out = (name, node, of, base, mock = false) => {
    const full = partOf(base, name);
    if (name === undefined || name.startsWith("[") ? of !== WHOLE : of.has(name) || /^\d+$/.test(name)) all.push({ name: name?.startsWith("[") ? undefined : name, full, node, sure: full !== undefined && !mock && !guarded(node, full) });
  };
  const also = (id, scope, whole, of, base) => ts.isIdentifier(id) && names.push({ name: id.text, scope, whole, of, base });
  const object = (n, whole, of) => {
    const e = bare(n);
    const p = e.parent;
    const base = baseOf(e);
    if (access(e)) {
      const place = bare(p);
      const name = member(p);
      if (isWritten(place)) out(name, place, of, base);
      else if (name === "prototype") object(p, true, prototypeOf(e));
      else if (of === WHOLE && NAME.test(name)) object(p, false, OWN);
      else if (/^__define[GS]etter__$/.test(name) && ts.isCallExpression(place.parent)) out(textOf(place.parent.arguments[0]), p, of, base);
    } else if (ts.isCallExpression(p) && p.expression !== e) {
      const f = p.expression.getText();
      const [, what] = p.arguments;
      const made = ts.skipParentheses(p.expression);
      const mock = !/^(Object|Reflect)\./.test(f);
      // `(function (M) { ... })(Math)`
      if (ts.isFunctionLike(made)) made.parameters[p.arguments.indexOf(e)] && also(made.parameters[p.arguments.indexOf(e)].name, made, whole, of, base);
      else if (p.arguments[0] !== e || !WRITES.test(f)) whole && !LOOKS.test(f) && !/\.isPrototypeOf$/.test(f) && out(undefined, p, of);
      else if (what && ts.isObjectLiteralExpression(what) && !/setPrototypeOf$/.test(f)) for (const x of what.properties) out(x.name && (ts.isComputedPropertyName(x.name) ? textOf(x.name.expression) : x.name.text), x, of, base, mock);
      else out(/setPrototypeOf$/.test(f) ? undefined : textOf(what), p, of, base, mock);
    } else if (ts.isVariableDeclaration(p) && p.initializer === e) {
      const scope = ts.findAncestor(p, (x) => ts.isFunctionLike(x) || ts.isSourceFile(x) || (ts.isBlock(x) && (p.parent.flags & ts.NodeFlags.BlockScoped) !== 0));
      if (ts.isObjectBindingPattern(p.name)) for (const x of p.name.elements) (x.propertyName ?? x.name).text === "prototype" ? also(x.name, scope, true, prototypeOf(e), partOf(base, "prototype")) : of === WHOLE && NAME.test((x.propertyName ?? x.name).text) && also(x.name, scope, false, OWN, (x.propertyName ?? x.name).text);
      else also(p.name, scope, whole || of !== WHOLE, of, base);
    } else if (ts.isArrayLiteralExpression(p) && ts.isForOfStatement(p.parent) && ts.isVariableDeclarationList(p.parent.initializer)) also(p.parent.initializer.declarations[0].name, p.parent, whole, of);
    else if (whole && !(ts.isBinaryExpression(p) && !isWritten(e) && p.operatorToken.kind !== K.EqualsToken) && !ts.isExpressionStatement(p) && !ts.isTypeOfExpression(p) && !ts.isPrefixUnaryExpression(p) && !ts.isIfStatement(p)) out(undefined, p, of);
  };
  const visit = (n) => {
    if (isType(n) || ts.isImportDeclaration(n)) return;
    if (ts.isIdentifier(n) && !(ts.isPropertyAccessExpression(n.parent) && n.parent.name === n) && !(ts.isPropertyAssignment(n.parent) && n.parent.name === n) && !((ts.isVariableDeclaration(n.parent) || ts.isParameter(n.parent)) && n.parent.name === n)) {
      const other = named(n);
      if (other) other.of && object(n, other.whole, other.of);
      else if (GLOBAL.test(n.text)) object(n, false, WHOLE);
      else if (WHOLE.has(n.text) && isWritten(bare(n))) out(n.text, bare(n), WHOLE, "");
      else if (NAME.test(n.text)) object(n, false, OWN);
    }
    // The same name for something else inside.
    if (ts.isIdentifier(n) && (ts.isVariableDeclaration(n.parent) || ts.isParameter(n.parent) || ts.isBindingElement(n.parent)) && n.parent.name === n && names.some((x) => x.name === n.text)) {
      const scope = ts.findAncestor(n.parent, (x) => ts.isFunctionLike(x) || ts.isSourceFile(x) || ts.isBlock(x));
      if (!names.some((x) => x.name === n.text && x.scope === scope)) names.push({ name: n.text, scope });
    }
    // `[].__proto__` and `[].constructor.prototype`
    const from = isAccess(n) && ts.skipParentheses(n.expression);
    if (from && (member(n) === "__proto__" || (member(n) === "prototype" && isAccess(from) && member(from) === "constructor"))) object(n, false, OWN);
    if (ts.isCallExpression(n) && ts.isPropertyAccessExpression(n.expression) && n.expression.name.text === "stubGlobal" && textOf(n.arguments[0])) out(textOf(n.arguments[0]), n, WHOLE, "", true);
    // What `(function (M) { ... })(Math)` gets is known before what is in it.
    if (ts.isCallExpression(n)) [...n.arguments, n.expression].forEach(visit);
    else ts.forEachChild(n, visit);
  };
  visit(file);
  return all;
}

/**
 * Searches the package that a folder is in. Gives a place for each built-in that its code can replace, and whether it was too much to look at.
 * `proofs` are all folders with proof files, and `files` is what those load. Both come first, however long that takes. `used` are the built-ins that
 * the proofs use.
 */
export function searcher(proofs, files, used) {
  searchFor(used);
  const end = Date.now() + TIME;
  const done = new Map();
  const topOf = (folder) => {
    // A package.json above the repository, or in the home folder, belongs to something else.
    let top = folder;
    while (!["package.json", ".git"].some((f) => existsSync(join(top, f))) && top !== dirname(top)) top = dirname(top);
    return top === dirname(top) || top === homedir() ? folder : top;
  };
  return (folder) => {
    const top = topOf(folder);
    if (!done.has(top)) done.set(top, replacements(top, proofs.filter((f) => topOf(f) === top), files.map((f) => resolve(f)).filter((f) => f.startsWith(top + sep) && !f.includes(`${sep}node_modules${sep}`)), end));
    return done.get(top);
  };
}

function replacements(top, proofs, files, end) {
  const found = new Map();
  const seen = new Set();
  const look = (path) => {
    if (seen.has(path) || !/\.[cm]?[jt]sx?$/.test(path) || /\.d\.[cm]?ts$/.test(path)) return;
    seen.add(path);
    let text = "";
    try {
      text = readFileSync(path, "utf8");
    } catch {}
    if (!HINT.test(text)) return;
    const file = ts.createSourceFile(path, text, ts.ScriptTarget.Latest, true);
    const tests = TESTS.test(relative(top, path)) || RUNNERS.test(text);
    for (const { name, full, node, sure } of places(file)) {
      // `constructor` and an index are asked for by the others, whatever the code itself mentions.
      const what = name === undefined || /^(\d+|constructor)$/.test(name) ? undefined : name;
      const key = full ?? `?${what}`;
      // A place that is sure to do it comes first.
      if (!found.has(key) || (sure && !tests && !found.get(key).sure)) found.set(key, { what, full, sure: sure && !tests, file: path, line: file.getLineAndCharacterOfPosition(node.getStart()).line + 1 });
    }
  };
  files.forEach(look);
  const near = new Set(proofs);
  // A set goes on with what is added to it on the way, and has each folder once.
  const folders = new Set([...proofs, top]);
  for (const folder of folders) {
    let entries = [];
    try {
      entries = readdirSync(folder, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1));
    } catch {}
    for (const e of entries) {
      if (!near.has(folder) && Date.now() > end) return { found, cut: true };
      const path = join(folder, e.name);
      if (e.isDirectory() && !/^(\..*|node_modules|dist)$/.test(e.name) && path !== import.meta.dirname) folders.add(path);
      if (e.isFile()) look(path);
    }
  }
  return { found, cut: false };
}
