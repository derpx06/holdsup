// No types here: the ranges in the contract give them.
export function untyped(x) {
  return x;
}
export default function ascending(a, b) {
  return a == null || b == null ? NaN : a < b ? -1 : a > b ? 1 : a >= b ? 0 : NaN;
}
export const next = x => x + 1;
/** The text of a comment is not a type.
 * @param lines - what was bought
 * @param rate the tax */
export function total(lines, [rate], { round }, extra = 1) {
  const sum = lines.reduce((sum, { qty, price }) => sum + qty * price, 0) * rate + extra;
  return round ? Math.round(sum) : sum;
}
export function callsNext(x) {
  return next(x) + ascending(x, 0);
}
