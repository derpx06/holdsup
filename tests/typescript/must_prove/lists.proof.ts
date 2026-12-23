import { array, contract, int, object, optional, tuple } from "holdsup";
import { counts, evens, firstOr, freshEachTime, indexOf, largest, lateValue, outside, sort3, sum, swap, total, untilZero } from "./lists";

const n = int(0, 100);
const xs = array(n, { max: 5 });

contract(sum, { inputs: { xs }, ensures: { bounded: (r, { xs }) => r >= 0 && r <= xs.length * 100 } });
contract(largest, { inputs: { xs }, mayThrow: ({ xs }) => xs.length === 0, ensures: { "at least each": (r, { xs }) => { for (const x of xs) if (x > r) return false; return true; }, "is one of them": (r, { xs }) => { for (const x of xs) if (x === r) return true; return false; } } });
contract(evens, { inputs: { xs }, ensures: { "no longer": (r, { xs }) => r.length <= xs.length, "all even": (r) => { for (const x of r) if (x % 2 !== 0) return false; return true; } } });
contract(indexOf, { inputs: { xs, x: n }, ensures: { "finds it": (r, { xs, x }) => r === -1 || xs[r] === x, "misses nothing": (r, { xs, x }) => { if (r !== -1) return true; for (const y of xs) if (y === x) return false; return true; } } });
contract(total, { inputs: { lines: array(object({ qty: n, price: n, off: optional(int(0, 5)) }), { max: 3 }) }, ensures: { "at least minus the discounts": (r, { lines }) => r >= -5 * lines.length } });
contract(swap, { inputs: { pair: tuple(int(0, 1_000_000), n) }, ensures: { "is the other way round": (r, { pair }) => r[0] === pair[1] && r[1] === pair[0] } });
contract(counts, { inputs: { xs }, ensures: { "adds up": (r, { xs }) => r.small + r.large === xs.length } });
contract(sort3, { inputs: { a: n, b: n, c: n }, ensures: { "in order": (r) => r[0] <= r[1] && r[1] <= r[2] } });
contract(firstOr, { inputs: { xs, other: n }, ensures: { "is a number": (r) => r >= 0 } });
contract(outside, { inputs: { xs }, ensures: { "is nothing": (r) => r } });
contract(freshEachTime, { inputs: { n: int(0, 1_000_000) }, ensures: { "is two": (r) => r === 2 } });
contract(lateValue, { inputs: { n: int(0, 1_000_000) }, ensures: { "one or two": (r) => r === 1 || r === 2 } });
contract(untilZero, { inputs: { n: int(0, 1000) }, ensures: { "at most ten": (r) => r >= 0 && r <= 10 } });
