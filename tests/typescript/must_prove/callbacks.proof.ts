import { array, contract, int, number, object, oneOf, optional } from "holdsup";
import { above, allBelow, anyAbove, byName, finds, innerFunction, isVowel, largest, maps, missing, ownCopy, part, places, readsLate, total } from "./callbacks";

const n = int(0, 100);
const xs = array(n, { max: 4 });
const x = int(0, 1_000_000);

contract(allBelow, { inputs: { xs, limit: n }, ensures: { "same as a loop": (r, { xs, limit }) => { for (const x of xs) if (x > limit) return !r; return r; } } });
contract(anyAbove, { inputs: { xs, limit: n }, ensures: { "the opposite": (r, inputs) => r === !inputs.xs.every((x) => x <= inputs.limit) } });
contract(above, { inputs: { xs, limit: n }, ensures: { "only those": (r, { limit }) => r.every((x) => x > limit), "all of those": (r, { xs, limit }) => xs.every((x) => x <= limit || r.includes(x)) } });
contract(places, { inputs: { xs }, ensures: { "one for each": (r, { xs }) => r.length === xs.length && r.every((y, i) => y === xs[i] * xs.length + i) } });
contract(largest, { inputs: { xs }, mayThrow: ({ xs }) => xs.length === 0, ensures: { "is one of them": (r, { xs }) => xs.includes(r) && !xs.some((x) => x > r) } });
contract(total, { inputs: { lines: array(object({ qty: n, price: n }), { max: 3 }) }, ensures: { "at least each": (r, { lines }) => lines.every(({ qty, price }) => r >= qty * price) } });
contract(finds, { inputs: { xs: array(number(), { max: 3 }), x: number() }, ensures: { "they differ for NaN": (r, { xs, x }) => r[0] === (r[1] !== -1 || (Number.isNaN(x) && xs.some((y) => Number.isNaN(y)))), "is the first": (r, { xs, x }) => r[1] < 1 || xs[0] !== x } });
contract(part, { inputs: { xs, from: number() }, ensures: { "no longer": (r, { xs }) => r.length <= xs.length } });
contract(part, { inputs: { xs, from: int(-9, 9), to: optional(int(-9, 9)) }, requires: { "from the front": ({ from }) => from === 0 }, ensures: { "is the start": (r, { xs, to }) => r.length === (to === undefined ? xs.length : to < 0 ? Math.max(xs.length + to, 0) : Math.min(to, xs.length)) && r.every((x, i) => x === xs[i]) } });
contract(byName, { inputs: { xs }, ensures: { "adds the position": (r, { xs }) => r.every((y, i) => y === xs[i] + i) } });
contract(missing, { inputs: { xs: array(optional(n), { max: 3 }) }, ensures: { "none or some": (r, { xs }) => r > 0 === xs.includes(undefined) } });
contract(isVowel, { inputs: { k: oneOf("a", "b", "e") }, ensures: { "is right": (r, { k }) => r === (k !== "b") } });
contract(innerFunction, { inputs: { x }, ensures: { "is twice x": (r, { x }) => r === 2 * x } });
contract(readsLate, { inputs: { x }, ensures: { "is one more": (r, { x }) => r === x + 1 } });
contract(ownCopy, { inputs: { xs }, ensures: { "is one": (r) => r === 1 } });
contract(maps, { inputs: { xs: array(x, { max: 2 }) }, ensures: { "at most two": (r) => r <= 2 } });
