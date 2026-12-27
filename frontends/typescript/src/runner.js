// Runs the real functions for the checker. One JSON object per line each way; see protocol/PROTOCOL.md.

import { realpathSync, writeSync } from "node:fs";
import { dirname, relative } from "node:path";
import { randomUUID } from "node:crypto";
import { pathToFileURL } from "node:url";
import { register } from "tsx/esm/api";
import { register as registerRequire } from "tsx/cjs/api";
import Module, { registerHooks, syncBuiltinESMExports } from "node:module";
import { fileURLToPath } from "node:url";
import { nameOf } from "./names.js";

// The protocol owns standard output. Anything the code under test prints goes to standard error.
const reply = (o) => {
  let text = Buffer.from(JSON.stringify(o) + "\n");
  while (text.length > 0) text = text.subarray(writeSync(1, text));
};
process.stdout.write = process.stderr.write.bind(process.stderr);

// The translation relies on what these do, so the project may not replace them. Nothing of the project has run yet.
const iterator = Object.getPrototypeOf([][Symbol.iterator]());
const characters = Object.getPrototypeOf(""[Symbol.iterator]());
const builtins = Object.entries({
  "": globalThis, Math, Number, Object, BigInt, Array, String, JSON, "Object.prototype": Object.prototype, "Array.prototype": Array.prototype, "Number.prototype": Number.prototype,
  "BigInt.prototype": BigInt.prototype, "Boolean.prototype": Boolean.prototype, "String.prototype": String.prototype, "Function.prototype": Function.prototype, "Error.prototype": Error.prototype,
  "the iterator of arrays": iterator, "the iterator of strings": characters, "Iterator.prototype": Object.getPrototypeOf(iterator),
});
const USED = new Set(["Math", "Number", "Object", "BigInt", "Array", "Boolean", "String", "JSON", "Symbol", "isNaN", "isFinite", "parseInt", "Error", "TypeError", "RangeError", "SyntaxError", "ReferenceError", "EvalError", "URIError", "AggregateError"]);
/** What every built-in holds and inherits, by name. This and the comparison use nothing that the project can have replaced by then. */
const { ownKeys, getOwnPropertyDescriptor, getPrototypeOf } = Reflect;
const { is } = Object;
const snapshot = () => {
  const out = new Map();
  for (let i = 0; i < builtins.length; i++) {
    const of = builtins[i][0];
    const o = builtins[i][1];
    if (of) out.set(`the prototype of ${of}`, { value: getPrototypeOf(o) });
    const keys = ownKeys(o);
    for (let j = 0; j < keys.length; j++) {
      const k = keys[j];
      if (of || USED.has(k)) out.set(typeof k === "symbol" ? `${of}[${k.description}]` : of ? `${of}.${k}` : k, getOwnPropertyDescriptor(o, k));
    }
  }
  return out;
};
const original = snapshot();
/** Notices a write to `Math` or `Number` while the project loads, even one that is undone later: another file may have taken the function in between. */
const guards = Object.entries({ Math, Number }).flatMap(([name, o]) => ownKeys(o).map((k) => [o, k, getOwnPropertyDescriptor(o, k), undefined, `the built-in \`${name}.${String(k)}\``]).filter(([, , d]) => d.writable && d.configurable));
/** The same for `Object.defineProperty`, under any name that the project gives them. */
const shut = (o) => new Proxy(o, { defineProperty: (_, k, d) => (guards.forEach((g) => g[0] === o && g[1] === k && stop(g[4])), Reflect.defineProperty(o, k, d)) });
const shown = Object.entries({ Math, Number }).map(([name, o]) => [name, getOwnPropertyDescriptor(globalThis, name), { configurable: true, writable: true, value: shut(o) }]);
const guard = () => {
  for (const [name, , mine] of shown) Object.defineProperty(globalThis, name, mine);
  for (const g of guards) {
    const [o, k, { value, enumerable }, , what] = g;
    g[3] = { get: () => value, set: (v) => is(v, value) || stop(what), enumerable, configurable: true };
    Object.defineProperty(o, k, g[3]);
  }
};
const unguard = () => {
  for (const [name, d, mine] of shown) if (is(globalThis[name], mine.value)) Object.defineProperty(globalThis, name, d);
  for (const [o, k, d, mine] of guards) if (getOwnPropertyDescriptor(o, k)?.get === mine.get) Object.defineProperty(o, k, d);
};
const textOf = Function.prototype.toString;
/** Fails if the project changed any of them. A new name matters too: a loop calls `return`, `concat` asks for a symbol, and a missing item is looked up. */
function checkBuiltins(when, hint) {
  if (stopped) throw stopped;
  const now = snapshot();
  original.forEach((a, name) => {
    const b = now.get(name);
    if (!b || !is(a.value, b.value) || a.get !== b.get || a.set !== b.set) stop(`the built-in \`${name}\`${when ?? ""}`, hint);
  });
  now.forEach((_, name) => original.has(name) || stop(`the built-ins, by adding \`${name}\`${when ?? ""}`, hint));
}

/** Keeps `o[k]` as it is. */
function keep(o, k, what) {
  const value = o[k];
  Object.defineProperty(o, k, { enumerable: true, configurable: false, get: () => value, set: () => stop(what) });
}
// Thrown as text, because where in this file it happened helps nobody.
// It is kept, because the project may catch it.
let stopped;
const stop = (what, hint = "") => {
  stopped ??= `the project replaces ${what}, so nothing can be said about code that may use it${hint}`;
  throw stopped;
};

const recorded = (globalThis[Symbol.for("holdsup.contracts")] ??= []);
const contracts = new Map();
/** The types of what the functions return, by contract. */
let results = {};
/** Whether an optional field that is missing is not there, as `exactOptionalPropertyTypes` has it, or is there with `undefined` in it. */
let exact = false;

function decode(d, j) {
  switch (d.kind) {
    case "int":
    case "number":
      return typeof j === "string" ? (j === "-0" ? -0 : Number(j)) : j;
    case "bigint":
      return BigInt(j);
    case "texts":
      return String.fromCharCode(...j);
    case "array":
      return j.map((x) => decode(d.item, x));
    case "tuple":
      return d.items.map((item, i) => decode(item, j[i]));
    case "object":
      return Object.fromEntries(Object.entries(d.fields).filter(([k, f]) => !(exact && f.kind === "optional" && j[k] === null)).map(([k, f]) => [k, decode(f, j[k])]));
    case "oneOf":
      return d.values.find((v) => nameOf(v) === j);
    case "union": {
      const [item, ...more] = d.items.filter((d) => could(d, j.value));
      if (!item || more.length) throw new Error(`which part of the \`union\` is ${JSON.stringify(j.value)}?`);
      return decode(item, j.value);
    }
    case "optional":
      return j === null ? undefined : decode(d.item, j);
    case "nullable":
      return j === null ? null : decode(d.item, j);
    default:
      return j;
  }
}

/** Whether the engine can mean a value of this range. */
function could(d, j) {
  switch (d.kind) {
    case "int":
    case "number":
      return typeof j === "number" || ["NaN", "Infinity", "-Infinity", "-0"].includes(j);
    case "bigint":
      return typeof j === "number" || (typeof j === "string" && /^-?\d+$/.test(j));
    case "boolean":
      return typeof j === "boolean";
    case "oneOf":
      return d.values.some((v) => nameOf(v) === j);
    case "texts":
      return Array.isArray(j) && j.every((x) => Number.isInteger(x) && x >= 0 && x <= 0xffff);
    case "array":
      return Array.isArray(j) && j.every((x) => could(d.item, x));
    case "tuple":
      return Array.isArray(j) && j.length === d.items.length && d.items.every((item, i) => could(item, j[i]));
    case "object":
      return j !== null && typeof j === "object" && Object.keys(j).length === Object.keys(d.fields).length && Object.entries(d.fields).every(([k, f]) => k in j && could(f, j[k]));
    case "union":
      return !!j?.variant && d.items.some((item) => could(item, j.value));
    default:
      return j === null || could(d.item, j);
  }
}

/** Whether `v` has the type `t`, as `types.js` describes it. */
function has(v, t) {
  switch (t.k) {
    case "option":
      return v === (t.absent === "null" ? null : undefined) || has(v, t.of);
    case "null":
      return v === null;
    case "enum":
      return t.values.includes(v);
    case "text":
      return typeof v === "string";
    case "only":
      return is(v, t.value);
    case "array":
      return Array.isArray(v) && Array.from(v).every((x) => has(x, t.of));
    case "record":
      return Array.isArray(v) === t.tuple && v !== null && typeof v === "object" && Object.keys(v).every((k) => t.fields.some((f) => f[0] === k)) && t.fields.every(([n, f]) => has(v[n], f));
    case "union":
      return t.variants.some((r) => has(v, r[1]));
    default:
      return typeof v === { f64: "number", int: "bigint", bool: "boolean" }[t.k] || (v === undefined && t.k === "undefined");
  }
}

/** A result for the engine. Its type says what can't be seen: which kind of object it is, as the engine calls it. With `shown`, it is for people, and a text has its name. */
function encode(v, t, shown = false) {
  if (t?.k === "option") return v === null || v === undefined ? null : encode(v, t.of, shown);
  if (t?.k === "only" && is(v, t.value)) return nameOf(v);
  if (t?.k === "union") {
    const kind = t.variants.find((r) => has(v, r[1]));
    if (kind) return shown ? encode(v, kind[1], shown) : { variant: kind[0], value: encode(v, kind[1], shown) };
  }
  switch (typeof v) {
    case "number":
      return Object.is(v, -0) ? "-0" : Number.isFinite(v) ? v : String(v);
    case "bigint":
      return v >= -9007199254740992n && v <= 9007199254740992n ? Number(v) : String(v);
    case "undefined":
      return null;
    case "boolean":
      return v;
    case "string":
      return t?.k !== "text" || shown ? nameOf(v) : Array.from({ length: v.length }, (_, i) => v.charCodeAt(i));
    case "object":
      if (v === null) return null;
      // A hole reads as `undefined`, so visit every index.
      if (Array.isArray(v)) return Array.from(v, (x, i) => encode(x, t?.tuple ? t.fields[i]?.[1] : t?.of, shown));
      if ([Object.prototype, null].includes(Object.getPrototypeOf(v))) {
        return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, encode(x, t?.fields?.find((f) => f[0] === k)?.[1], shown)]));
      }
  }
  throw new Error(`a result of type ${typeof v} can't be compared`);
}

const readOnly = (what) => Object.fromEntries(["set", "defineProperty", "deleteProperty", "setPrototypeOf"].map((k) => [k, () => stop(what)]));

async function load(manifest) {
  results = manifest.results;
  exact = manifest.exact;
  const library = new URL("./index.js", import.meta.url).href;
  // tsx turns TypeScript into something Node can load, with the import rules that bundlers use, and the settings that
  // holdsup read. It finds the nearest ones by itself, and then takes a part of them that is missing more lightly.
  delete process.env.TSX_TSCONFIG_PATH;
  if (manifest.config) process.env.TSX_TSCONFIG_PATH = manifest.config;
  registerRequire();
  register();
  // The proof always means this copy of the library, even where the project has none installed.
  const path = (url) => (url?.startsWith("file:") ? fileURLToPath(url.split("?")[0]) : url);
  const real = (f) => (f?.startsWith("/") || /^[a-z]:/i.test(f) ? realpathSync(f) : f);
  const loaded = new Set();
  // What each file got for each name that it imports, and which names CommonJS files asked for.
  const got = new Map();
  const asked = new Set();
  const key = (file, name) => `${real(path(file))}\0${name}`;
  const seen = (from, name, url) => {
    loaded.add(path(url));
    if (from) (got.get(key(from, name)) ?? got.set(key(from, name), new Set()).get(key(from, name))).add(real(path(url)));
  };
  registerHooks({
    resolve: (name, context, next) => {
      if (name === "holdsup") return { url: library, shortCircuit: true };
      const found = next(name, context);
      seen(context.parentURL, name, found.url);
      return found;
    },
  });
  // Projects without `"type": "module"` go through `require`, which tsx resolves by itself.
  const plain = Module._resolveFilename;
  Module._resolveFilename = function (name, ...rest) {
    if (name === "holdsup") return fileURLToPath(library);
    const found = plain.call(this, name, ...rest);
    seen(rest[0]?.filename, name, found);
    return found;
  };
  // The exports of a CommonJS file are an ordinary object, where another file can put anything, even a function with the same text. So the
  // functions under contract are also taken from inside their file. And what others get from a file that holdsup read has to stay as it is.
  const read = new Set(manifest.read.map(real));
  const ran = new Set();
  const inside = new Map();
  const probe = `holdsup.${randomUUID()}`;
  globalThis[Symbol.for(probe)] = (file, all) => inside.set(file, [...(inside.get(file) ?? []), all]);
  const compile = Module.prototype._compile;
  Module.prototype._compile = function (text, name, ...rest) {
    const file = real(name);
    const names = new Set(Object.values(manifest.own).filter((o) => real(o.file) === file).map((o) => o.name));
    const more = names.size ? `\n;globalThis[Symbol.for("${probe}")](${JSON.stringify(file)}, { ${[...names].map((n) => `${n}: () => ${n}`).join(", ")} });` : "";
    ran.add(this);
    const out = compile.call(this, text + more, name, ...rest);
    // What the others get is only for reading. In most programs a write to it would work, but the way that TypeScript is run here hides it.
    if (read.has(file) && this.exports && typeof this.exports === "object") this.exports = new Proxy(this.exports, readOnly(`what ${file} exports`));
    if (read.has(file)) for (const [o, k] of [[this, "exports"], [Module._cache, name]]) if (o[k]) keep(o, k, `what ${file} exports`);
    return out;
  };
  const genuine = (file) => {
    if (file in Module._cache && !ran.has(Module._cache[file])) stop(`what ${file} exports`);
  };
  const plainLoad = Module._load;
  Module._load = function (name, parent, ...rest) {
    if (parent?.filename) asked.add(key(parent.filename, name));
    const out = plainLoad.call(this, name, parent, ...rest);
    read.forEach(genuine);
    return out;
  };
  for (const k of ["registerHooks", "register"]) Module[k] = () => stop("how Node.js loads files");
  syncBuiltinESMExports();
  for (const k of ["_load", "_resolveFilename", "_extensions", "_cache"]) keep(Module, k, "how Node.js loads files");
  for (const k of ["_compile", "require", "load"]) keep(Module.prototype, k, "how Node.js loads files");
  for (const k of Object.keys(Module._extensions)) keep(Module._extensions, k, "how Node.js loads files");
  for (const [file, ids] of Object.entries(manifest.files)) {
    const before = recorded.length;
    guard();
    await import(pathToFileURL(file).href);
    unguard();
    checkBuiltins(` when ${relative(process.cwd(), file)} is loaded`, ". All proof files of one run share one program, so check that one by itself, and the others without it");
    const found = recorded.slice(before);
    if (found.length !== ids.length) {
      throw `holdsup read ${ids.length} contract${ids.length === 1 ? "" : "s"} in ${relative(process.cwd(), file)}, but ${found.length} were declared when it ran. Each has to be a call of \`contract\` at the top level of the file`;
    }
    ids.forEach((id, i) => {
      const own = manifest.own[id];
      if (own && !(Reflect.apply(textOf, found[i].fn, []) === own.text && inside.get(real(own.file))?.some((all) => all[own.name]() === found[i].fn))) throw `the function in ${id} is not the one that holdsup read. Its file exports something else under that name`;
      contracts.set(id, found[i]);
    });
  }
  // `./price.js` can mean `price.ts` to TypeScript and `price.js` to the program.
  const other = manifest.read.find((f) => !loaded.has(f) && !loaded.has(realpathSync(f)));
  if (other) throw `holdsup read ${other}, but the program does not load that file. Is there another one with a similar name?`;
  // Both files can be loaded, each by someone else, so this looks at every import by itself.
  for (const [from, name, to] of manifest.imports) {
    let files = [...(got.get(key(from, name)) ?? [])];
    // CommonJS resolves a name once for each folder, and what the first file got is what the others get.
    if (!files.length && asked.has(key(from, name))) files = [...got].filter(([k]) => dirname(k.split("\0")[0]) === dirname(real(from)) && k.split("\0")[1] === name).flatMap(([, f]) => [...f]);
    const wrong = files.find((f) => f !== real(to));
    if (wrong || !files.length) throw `${from} imports \`${name}\`, which holdsup read as ${to}, but the program ${wrong ? `gets ${wrong}` : "does not import it there"}`;
  }
}

function call({ contract, inputs }) {
  checkBuiltins();
  if (recorded.length !== contracts.size) throw `another contract was declared after the proof files were loaded, by a timer or a promise. Each has to be a call of \`contract\` at the top level of a proof file`;
  const c = contracts.get(contract);
  if (!c) return { error: `no contract ${contract}` };
  const names = Object.keys(c.spec.inputs);
  // Fresh values each time, so that code which changes its inputs can't affect the rules.
  const fresh = () => Object.fromEntries(names.map((n) => [n, decode(c.spec.inputs[n], inputs[n])]));
  const answer = (rule, ...args) => {
    try {
      return rule(...args);
    } catch {
      return undefined;
    }
  };
  const holds = (...args) => answer(...args) === true;
  const allowed = Object.values(c.spec.requires ?? {}).every((r) => holds(r, fresh()));
  if (!allowed) return { allowed };
  const given = fresh();
  let result;
  try {
    result = c.fn(...names.map((n) => given[n]));
  } catch (e) {
    const threw = e instanceof Error ? `${e.name}: ${e.message}` : `threw ${String(e)}`;
    return { allowed, threw, may_fail: c.spec.mayThrow ? holds(c.spec.mayThrow, fresh()) : false };
  }
  const returned = encode(result, results[contract]);
  const answers = Object.entries(c.spec.ensures).map(([n, r]) => [n, answer(r, structuredClone(result), fresh())]);
  // The rules get copies, so they can't know whether the result is one of the inputs, or shares a part with them. If a rule gives another answer
  // for the same values when they do, it asks for that.
  const shares = ([n]) => {
    const both = [result, given];
    return answer(() => c.spec.ensures[n](...structuredClone(both))) !== answer(() => c.spec.ensures[n](...both.map((x) => structuredClone(x))));
  };
  const unsure = answers.filter((a) => typeof a[1] !== "boolean" || shares(a)).map(([n]) => n);
  return { allowed, returned, shown: encode(result, results[contract], true), rules: Object.fromEntries(answers.map(([n, a]) => [n, a === true])), unsure };
}

async function obey(line) {
  const request = JSON.parse(line);
  try {
    if (request.op === "load") {
      await load(request.manifest);
      reply({ ok: true });
    } else if (request.op === "call") {
      reply(call(request));
    } else {
      reply({ error: `unknown request ${request.op}` });
    }
  } catch (e) {
    reply({ error: e?.stack ?? String(e) });
  }
}

// `node:readline` would also end a line at U+2028 and U+2029, which can stand in JSON as they are.
let rest = "";
for await (const chunk of process.stdin.setEncoding("utf8")) {
  const lines = (rest + chunk).split("\n");
  rest = lines.pop();
  for (const line of lines) await obey(line);
}
