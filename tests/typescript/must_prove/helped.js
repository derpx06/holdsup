// Functions without types, which take those of what they are given.
function helper(x) {
  return x;
}
export function callsUntyped(x) {
  return helper(x);
}
export function twoTypes(x) {
  return x;
}
/** @param {any} x */
export function saysAny(x) {
  return x;
}
export function oddText(x) {
  return x;
}
/** @param {number} x */
export function untypedResult(x) {
  /** @type {any} */
  const y = x;
  return y;
}
/** @param {number[]} xs @param {number} n */
export function chunks(xs, n) {
  const out = [];
  for (let i = 0; i < xs.length; i += n) out.push(xs.slice(i, i + n));
  return out;
}
export function doubled(xs) {
  const out = [];
  for (const x of xs) out.push(x * 2);
  return out;
}
