import epsilon, { RATE } from "./declared_constants.js";

/**
 * @param {number} a
 * @param {number} b
 * @param {number} [tolerance]
 * @returns {boolean}
 */
export default function near(a, b, tolerance = epsilon) {
  return Math.abs(a - b) <= tolerance;
}
export function rate(x) {
  return x * RATE;
}
