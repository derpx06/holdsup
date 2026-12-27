/** The text in quotes that can't look like something else, as in crates/engine/src/texts.rs. */
const quoted = (v) => {
  const plain = { "\n": "\\n", "\r": "\\r", "\t": "\\t", '"': '\\"', "\\": "\\\\" };
  // Marks on the letter before, letters and spaces that nobody can see, and the scripts from right to left.
  const odd = /[\p{C}\p{M}\p{Z}\u115f\u1160\u2800\u3164\uffa0\u0590-\u08ff\ufb1d-\ufdff\ufe70-\ufeff\u{10800}-\u{10fff}\u{1e800}-\u{1efff}]/u;
  const units = (c) => c.split("").map((u) => `\\u${u.charCodeAt(0).toString(16).padStart(4, "0")}`).join("");
  return `"${Array.from(v, (c) => plain[c] ?? (c !== " " && odd.test(c) ? units(c) : c)).join("")}"`;
};

/**
 * What the engine calls a text, number or boolean that is written out in a type. No two have the same name, so that `oneOf("5")` and `oneOf(5)`
 * are different promises. A text is called what it says, except where that could be one of the others, or a number in a result, or isn't Unicode.
 */
export const nameOf = (v) => (typeof v !== "string" ? `the ${typeof v} ${Object.is(v, -0) ? "-0" : v}` : /^(the number |the boolean |"|(NaN|-?Infinity|-0)$)/.test(v) || !v.isWellFormed() ? quoted(v) : v);
