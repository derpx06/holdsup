// The types that the translator works with, and how they map to VIR.
//
// { k: "f64" | "int" | "bool" | "undefined" | "null" }
// { k: "option", of, absent: "undefined" | "null", gone }
//   With `gone`, which only a field of an object has, there is no such field if it is absent. Without it, the field can also be there with `undefined` in it.
// { k: "array", of }
// { k: "record", fields: [[name, type]], tuple }
// { k: "enum", values: [string] }      a union of string literals
// { k: "text" }                       any other string, as the list of its UTF-16 code units, see texts.js
// { k: "only", value }                 one boolean or number, as in `ok: true`. It is only the type of a part, and reading it gives a "bool" or "f64"
// { k: "union", variants: [[name, record]] }   objects that can always be told apart, as `union` makes them
// { k: "never" }                       TypeScript says that no value gets here
// { k: "function", id }                one known function, of those that the translator keeps in `values`
//
// What can be both `undefined` and `null` is an option of an option, with `undefined` on the outside.

import ts from "typescript";
import { nameOf } from "./names.js";
import { CAPACITY, TEXT_VIR } from "./texts.js";

export class Refuse extends Error {
  constructor(node, reason) {
    super(reason);
    this.node = node;
  }
}

export const F64 = { k: "f64" };
export const INT = { k: "int" };
export const BOOL = { k: "bool" };
export const UNDEFINED = { k: "undefined" };
export const NULL = { k: "null" };
export const NEVER = { k: "never" };
export const TEXT = { k: "text" };
export const only = (value) => ({ k: "only", value });
/** `of`, or `absent`. Something that is `undefined` by itself can't be this as well: the two would be one value in JavaScript, and two here. */
export const option = (of, absent, gone = false) => {
  if (parts(of)[absent]) throw new Refuse(undefined, `something that is always \`${absent}\` is not supported here, because holdsup could take it for a value that is there`);
  return { k: "option", of, absent, ...(gone && { gone }) };
};
/** The type that a field has for who reads it. */
export const readType = (t) => (t.gone ? option(t.of, t.absent) : t);

/** What a type is when it is not absent, if anything, and the ways in which it can be absent: `true`, or "gone". */
export function parts(t) {
  if (t.k === "undefined" || t.k === "null") return { [t.k]: true };
  return t.k === "option" ? { ...parts(t.of), [t.absent]: t.gone ? "gone" : true } : { core: t };
}

/** The type with these parts. There is only one way to write it. */
export function whole({ core, undefined: missing, null: empty }) {
  if (!core && !(missing && empty)) return missing ? UNDEFINED : NULL;
  const t = core && empty ? option(core, "null") : (core ?? NULL);
  return missing ? option(t, "undefined", missing === "gone") : t;
}

export { CAPACITY };

export function sameType(a, b) {
  if (a.k !== b.k) return false;
  switch (a.k) {
    case "option":
      return a.absent === b.absent && !a.gone === !b.gone && sameType(a.of, b.of);
    case "array":
      return sameType(a.of, b.of);
    case "record":
      return a.fields.length === b.fields.length && a.fields.every(([n, t], i) => n === b.fields[i][0] && sameType(t, b.fields[i][1]));
    case "enum":
      return a.values.length === b.values.length && a.values.every((v, i) => v === b.values[i]);
    case "only":
      return Object.is(a.value, b.value);
    case "union":
      return a.variants.length === b.variants.length && a.variants.every(([n, t], i) => n === b.variants[i][0] && sameType(t, b.variants[i][1]));
    case "function":
      return a.id === b.id;
    default:
      return true;
  }
}

/** The kinds of objects that a value can be. */
export const records = (t) => (t.k === "union" ? t.variants.map((v) => v[1]) : [t]);

/** Whether no value, in JavaScript or as the engine writes it down, can be of both types. */
function apart(a, b) {
  const [x, y] = [parts(a), parts(b)];
  if ((x.undefined || x.null) && (y.undefined || y.null)) return false;
  if (!x.core || !y.core) return true;
  const [s, t] = [x.core, y.core];
  if (s.k === "union" || t.k === "union") return records(s).every((p) => records(t).every((q) => apart(p, q)));
  if (s.k === "only" && t.k === "only") return s.value !== t.value;
  if (s.k === "enum" && t.k === "enum") return !s.values.some((v) => t.values.includes(v));
  if (s.k === "record" && t.k === "record" && !s.tuple && !t.tuple) {
    const [f, g] = [new Map(s.fields), new Map(t.fields)];
    return [...new Set([...f.keys(), ...g.keys()])].some((n) => (f.has(n) && g.has(n) ? apart(f.get(n), g.get(n)) : !parts(f.get(n) ?? g.get(n)).undefined));
  }
  // The engine writes a text as a list of numbers.
  const listed = (t) => t.k === "array" || t.tuple;
  if ((s.k === "text" && listed(t)) || (t.k === "text" && listed(s))) return false;
  const kind = (t) => (t.k === "only" ? typeof t.value : { f64: "number", int: "number", bool: "boolean", enum: "string", text: "string" }[t.k] ?? (t.k === "array" || t.tuple ? "array" : t.k));
  return kind(s) !== kind(t);
}

/** The type of what is one of these kinds of objects. The names of the kinds and their order only depend on what is in them. */
export function union(types, node) {
  const all = types.flatMap(records).filter((t, i, all) => all.findIndex((u) => sameType(t, u)) === i);
  if (all.length === 1) return all[0];
  if (!all.every((t) => t.k === "record" && !t.tuple && !hasFunction(t))) throw new Refuse(node, "a union of different kinds of values is not supported yet");
  const alike = all.findIndex((t, i) => all.slice(0, i).some((u) => !apart(t, u)));
  if (alike > 0) throw new Refuse(node, `a union in which \`${show(all[alike])}\` can't always be told from the others is not supported yet`);
  const different = (names) => names.every((n, i) => n !== undefined && names.indexOf(n) === i) && names;
  // Named by a field that says which kind it is, or by what they have.
  const tag = (t, name) => {
    const f = t.fields.find((f) => f[0] === name)?.[1];
    return f?.k === "only" ? String(f.value) : f?.values?.length === 1 ? f.values[0] : undefined;
  };
  const tagged = all[0].fields.map(([name]) => different(all.map((t) => tag(t, name)))).find(Boolean);
  const names = tagged ?? (different(all.map((t) => t.fields.map((f) => f[0]).join(", "))) || different(all.map(show)));
  if (!names) throw new Refuse(node, "a union of objects whose names look alike is not supported");
  return { k: "union", variants: names.map((n, i) => [n, all[i]]).sort(([a], [b]) => (a < b ? -1 : 1)) };
}

export function toVir(t) {
  switch (t.k) {
    case "undefined":
    case "null":
      return { unit: t.k };
    case "never":
    case "function":
      return "unit";
    case "option":
      return { option: toVir(t.of), absent: t.gone ? "missing" : t.absent };
    case "text":
      return TEXT_VIR;
    case "array":
      if (t.of.k === "undefined") throw new Refuse(undefined, "a list of `undefined` is not supported");
      return { array: { elem: toVir(t.of), max: CAPACITY } };
    case "record":
      return { record: t.fields.map(([n, f]) => [n, toVir(f)]) };
    case "enum":
      return { union: t.values.map((v) => [nameOf(v), "unit"]) };
    case "only":
      return { union: [[nameOf(t.value), "unit"]] };
    case "union":
      return { union: t.variants.map(([n, r]) => [n, toVir(r)]) };
    default:
      return t.k;
  }
}

/** Whether a node is only a type, which is gone when the code runs. `f(TABLE)` in `extends f(TABLE)` and in `f(TABLE)<T>` is not, although it is a TypeNode. */
export const isType = (n) => ts.isInterfaceDeclaration(n) || ts.isTypeAliasDeclaration(n) || (ts.isTypeNode(n) && !(ts.isExpressionWithTypeArguments(n) && n.parent.token !== ts.SyntaxKind.ImplementsKeyword));

/** Whether a value of this type is shared by reference in JavaScript. */
export function isReference(t) {
  return t.k === "array" || t.k === "record" || t.k === "union" || (t.k === "option" && isReference(t.of));
}

/** Whether a function is, or is somewhere inside, a value of this type. */
export function hasFunction(t) {
  return t.k === "function" || (!!t.of && hasFunction(t.of)) || (t.fields ?? t.variants ?? []).some((f) => hasFunction(f[1]));
}

export function show(t) {
  switch (t.k) {
    case "f64":
      return "number";
    case "int":
      return "bigint";
    case "bool":
      return "boolean";
    case "text":
      return "string";
    case "option":
      return `${show(t.of)} | ${t.absent}`;
    case "array":
      return ["option", "union"].includes(t.of.k) || t.of.values?.length > 1 ? `(${show(t.of)})[]` : `${show(t.of)}[]`;
    case "record":
      return t.tuple ? `[${t.fields.map((f) => show(f[1])).join(", ")}]` : `{ ${t.fields.map(([n, f]) => (f.gone ? `${n}?: ${show(f.of)}` : `${n}: ${show(f)}`)).join("; ")} }`;
    case "enum":
      return t.values.map((v) => JSON.stringify(v)).join(" | ");
    case "only":
      return Object.is(t.value, -0) ? "-0" : String(t.value);
    case "union":
      return t.variants.map((v) => show(v[1])).join(" | ");
    case "function":
      return "a function";
    default:
      return t.k;
  }
}

/** Refuses a field name that doesn't behave like a plain one. */
export function checkName(name, node) {
  if (name in {}) throw new Refuse(node, `a field named \`${name}\` is not supported, because every object already has one`);
  if (/^\d+$/.test(name)) throw new Refuse(node, "an object with numbers as field names is not supported yet");
  return wellFormed(name, node);
}

/** Half of a surrogate pair is a string to JavaScript, but it can't be written down as JSON. */
export function wellFormed(text, node) {
  if (!text.isWellFormed()) throw new Refuse(node, "a string with half a character in it is not supported");
  return text;
}

/**
 * The translator's type for a TypeScript type. Refuses anything it can't represent exactly. `given` has what type parameters stand for. It can
 * also have a type for "string". Without one, a string is refused, because the type of a value often says more: which few texts it can be.
 */
export function fromTs(checker, type, node, given = new Map(), depth = 0) {
  const F = ts.TypeFlags;
  const refuse = (what) => {
    throw new Refuse(node, `${what} is not supported yet`);
  };
  if (depth > 8) refuse("a deeply nested or recursive type");
  if (type.flags & F.TypeParameter && given.has(type.symbol)) return given.get(type.symbol);
  if (type.flags & F.Any) {
    const name = ts.isTypeNode(node) ? "" : (ts.isIdentifier(node) ? node : node.name)?.getText();
    const what = ts.isTypeNode(node) ? `the type \`${node.getText()}\` has \`any\` in it` : `${name ? `\`${name}\`` : "this"} has type \`any\``;
    throw new Refuse(node, `${what}, so its values are unknown. Give it a type`);
  }
  if (type.flags & F.Unknown) refuse("a value of type `unknown`");
  if (type.flags & F.Never && !depth) return NEVER;
  if (depth && type.flags & F.BooleanLiteral) return only(checker.typeToString(type) === "true");
  if (depth && type.flags & F.NumberLiteral && !(type.flags & F.EnumLiteral)) return only(type.value);
  if (type.flags & F.BooleanLike) return BOOL;
  if (type.flags & F.NumberLike) return F64;
  if (type.flags & F.BigIntLike) return INT;
  if (type.flags & (F.Undefined | F.Void)) return UNDEFINED;
  if (type.flags & F.Null) return NULL;
  if (type.isStringLiteral()) return { k: "enum", values: [wellFormed(type.value, node)] };
  if (type.flags & F.StringLike) return given.get("string") ?? refuse("a general string");
  if (type.isUnion()) {
    const absent = type.types.filter((t) => t.flags & (F.Undefined | F.Null));
    const rest = type.types.filter((t) => !absent.includes(t));
    if (absent.length > 0) {
      const of = rest.length ? parts(fromParts(checker, rest, node, given, depth)) : {};
      for (const t of absent) of[t.flags & F.Null ? "null" : "undefined"] = true;
      return whole(of);
    }
    return fromParts(checker, rest, node, given, depth);
  }
  if (type.flags & F.Object) {
    const inner = (t) => fromTs(checker, t, node, given, depth + 1);
    if (checker.isTupleType(type)) {
      const target = type.target;
      if (target.elementFlags.some((f) => f !== ts.ElementFlags.Required)) refuse("a tuple with optional or rest items");
      const fields = checker.getTypeArguments(type).map((t, i) => [String(i), inner(t)]);
      if (fields.length === 0) refuse("an empty tuple");
      return { k: "record", tuple: true, fields };
    }
    if (checker.isArrayType(type)) return { k: "array", of: inner(checker.getTypeArguments(type)[0]) };
    if (type.getCallSignatures().length || type.getConstructSignatures().length) refuse("a function used as a value");
    if (type.isClass() || (type.symbol?.flags ?? 0) & ts.SymbolFlags.Class) refuse("a class instance");
    if (checker.getIndexInfosOfType(type).length) refuse("an object used as a dictionary");
    const plain = [ts.SyntaxKind.PropertySignature, ts.SyntaxKind.PropertyAssignment, ts.SyntaxKind.ShorthandPropertyAssignment];
    const fields = checker.getPropertiesOfType(type).flatMap((p) => {
      checkName(p.name, node);
      const decls = p.getDeclarations() ?? [];
      // The fields of `Record<"a" | "b", T>` are written down nowhere.
      const listed = !decls.length && type.objectFlags & ts.ObjectFlags.Mapped;
      if (!(decls.length || listed) || !decls.every((d) => plain.includes(d.kind)) || decls.some((d) => d.getSourceFile().hasNoDefaultLib)) {
        refuse(`the type \`${checker.typeToString(type)}\``);
      }
      const own = checker.getTypeOfSymbolAtLocation(p, node);
      const optional = p.flags & ts.SymbolFlags.Optional;
      if (optional && own.flags & F.Never) return [];
      const t = fromTs(checker, own, node, given, depth + 1);
      // `x?: undefined` says that there is no `x`. An object that has one with `undefined` in it is refused as a value of this type.
      if (optional && t.k === "undefined") return [];
      // Only with `exactOptionalPropertyTypes` does the type of `x?: number` not have `undefined` in it.
      return [[p.name, optional && !parts(t).undefined ? option(t, "undefined", true) : t]];
    });
    // The order of declaration can differ between two spellings of one type.
    fields.sort(([a], [b]) => (a < b ? -1 : 1));
    return { k: "record", tuple: false, fields };
  }
  return refuse(`the type \`${checker.typeToString(type)}\``);
}

function fromParts(checker, parts, node, given, depth) {
  const F = ts.TypeFlags;
  if (parts.length === 1) return fromTs(checker, parts[0], node, given, depth);
  if (parts.length > 1 && parts.every((t) => t.flags & F.BooleanLike)) return BOOL;
  if (parts.length > 1 && parts.every((t) => t.flags & F.NumberLike)) return F64;
  if (parts.length > 1 && parts.every((t) => t.isStringLiteral())) return { k: "enum", values: parts.map((t) => wellFormed(t.value, node)).sort() };
  if (parts.every((t) => t.flags & F.StringLike) && given.has("string")) return given.get("string");
  return union(parts.map((t) => fromTs(checker, t, node, given, depth)), node);
}
