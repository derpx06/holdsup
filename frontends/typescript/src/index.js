// The library that `*.proof.ts` files import. Importing a proof file records its contracts here, for the runner.
// The checker reads the same files as text, and never trusts these values.

const domain = (kind, more = {}) => ({ kind, ...more });

export const int = (min, max) => domain("int", { min, max });
export const number = (min, max) => domain("number", { min, max });
export const bigint = (min, max) => domain("bigint", { min, max });
export const boolean = () => domain("boolean");
export const oneOf = (...values) => domain("oneOf", { values });
export const texts = ({ min = 0, max, first, last }) => domain("texts", { min, max, first, last });
export const array = (item, { min = 0, max }) => domain("array", { item, min, max });
export const tuple = (...items) => domain("tuple", { items });
export const object = (fields) => domain("object", { fields });
export const union = (...items) => domain("union", { items });
export const optional = (item) => domain("optional", { item });
export const nullable = (item) => domain("nullable", { item });

// Shared through a global, because a project can end up with two copies of this module.
const key = Symbol.for("holdsup.contracts");
export const recorded = (globalThis[key] ??= []);

export function contract(fn, spec) {
  recorded.push({ fn, spec });
}
