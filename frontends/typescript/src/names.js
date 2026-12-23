/**
 * What the engine calls a text, number or boolean that is written out in a type. No two have the same name, so that `oneOf("5")` and `oneOf(5)`
 * are different promises. A text is called what it says, except where that could be one of the others.
 */
export const nameOf = (v) => (typeof v !== "string" ? `the ${typeof v} ${Object.is(v, -0) ? "-0" : v}` : ["the number ", "the boolean ", '"'].some((s) => v.startsWith(s)) ? JSON.stringify(v) : v);
