import { array, contract, int, number, object, optional } from "holdsup";
import { addsPair, addsPairs, inParens, around, cell, chained, change, defaults, falsy, filled, joined, largest, largestOfNone, oldAndNew, pushAll, squares, walks } from "./copies";

const x = int(0, 1_000_000);
const xs = array(x, { max: 3 });

contract(around, { inputs: { xs, y: x }, ensures: { "y comes first only": (r, { xs, y }) => xs.length > 0 || r[1] !== y, "ok: two more": (r, { xs }) => r.length === xs.length + 2 } });
contract(pushAll, { inputs: { xs }, ensures: { "ends with the last": (r, { xs }) => r[r.length - 1] === xs[xs.length - 1], "ok: ends with 8": (r) => r[r.length - 1] === 8 } });
contract(joined, { inputs: { xs, ys: xs }, ensures: { "starts with ys": (r, { ys }) => r[0] === ys[0], "ok: both": (r, { xs, ys }) => r.length === xs.length + ys.length } });
contract(change, { inputs: { o: object({ a: x, b: x }), x }, ensures: { "keeps b": (r, { o }) => r.b === o.b, "ok: keeps a": (r, { o }) => r.a === o.a } });
contract(filled, { inputs: { n: int(-1, 4) }, ensures: { "ok: has n": (r, { n }) => r.length === n } });
contract(filled, { inputs: { n: number(0, 4) }, ensures: { "ok: needs a whole number": (r, { n }) => r.length === n } });
contract(squares, { inputs: { n: number(-1, 4) }, ensures: { "has n": (r, { n }) => r.length === n, "ok: at most n": (r, { n }) => r.length <= Math.max(0, n) } });
contract(largest, { inputs: { xs }, ensures: { "is not 12345": (r) => r !== 12345 } });
contract(largestOfNone, { inputs: { xs }, ensures: { "is a number": (r) => r >= 0 } });
contract(walks, { inputs: { xs }, ensures: { "is the length": (r, { xs }) => r === xs.length + 1 } });
contract(chained, { inputs: { x }, ensures: { "are the same": (r) => r === 0, "ok: one apart": (r) => r === -1 } });
contract(oldAndNew, { inputs: { x }, ensures: { "one apart": (r) => r === 1 } });
contract(defaults, { inputs: { x: optional(x) }, ensures: { "is x or zero": (r, { x }) => r === (x ?? 0) } });
contract(falsy, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(cell, { inputs: { g: array(xs, { max: 2 }), i: int(0, 2), j: int(0, 3) }, ensures: { "ok: at least -1": (r) => r >= -1 } });
contract(inParens, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(addsPair, { inputs: { xs: array(int(0, 9), { max: 2 }), x: int(0, 10_000_000) }, ensures: { "is zero": (r) => r === 0 } });
contract(addsPairs, { inputs: { x: int(0, 10_000_000) }, ensures: { "is six": (r) => r === 6 } });
