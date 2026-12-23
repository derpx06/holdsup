import { array, boolean, contract, int, nullable, object, optional } from "holdsup";
import { chained, first, given, inCallback, inFunction, items, keeps, late, nullStays, sorts, sortsLast, there, when, whenAnd } from "./fields";

const n = int(-3, 9);
const some = object({ a: optional(n), b: n });
const xs = array(n, { max: 3 });

contract(given, { inputs: { o: some }, ensures: { "a is there": (r, { o }) => r === (o.a ?? 0) * 10 + o.b, "never the default": (r, { o }) => r !== 40 + o.b || o.a === 4 } });
contract(chained, { inputs: { o: object({ a: optional(n), b: optional(n) }) }, ensures: { "always one more": (r) => r === 1 } });
contract(nullStays, { inputs: { o: object({ a: nullable(n) }) }, ensures: { "null has the default": (r, { o }) => r === (o.a ?? 4) } });
contract(late, { inputs: { o: some }, ensures: { "ok: is a or b": (r, { o }) => r === (o.a ?? o.b) } });
contract(items, { inputs: { xs }, ensures: { "there are two": (r, { xs }) => xs.length > 1 || r === 0, "the second one is the first": (r, { xs }) => r === xs[0] * 101 || xs.length !== 2 } });
contract(when, { inputs: { c: boolean(), n }, ensures: { "a is there": (r, { n }) => r.a === n, "a is never there": (r) => r.a === undefined } });
contract(whenAnd, { inputs: { n }, ensures: { "a is there": (r, { n }) => r.a === n } });
contract(keeps, { inputs: { c: boolean(), n }, ensures: { "always n": (r, { n }) => r.n === n, "always 1": (r) => r.n === 1 } });
contract(first, { inputs: { c: boolean(), n }, ensures: { "the spread wins": (r, { c, n }) => r.n === (c ? 7 : n) } });
contract(there, { inputs: { c: boolean(), n }, ensures: { "always": (r) => r, "never": (r) => !r } });
contract(sorts, { inputs: { xs }, ensures: { "the first one": (r, { xs }) => r === (xs.length > 0 ? xs[0] : 0) } });
contract(sortsLast, { inputs: { xs }, ensures: { "as it was": (r, { xs }) => r.every((x, i) => x === xs[i]) } });
contract(inFunction, { inputs: { xs }, ensures: { "the same": (r) => r === 0 } });
contract(inCallback, { inputs: { xs }, ensures: { "the first one": (r, { xs }) => r === (xs.length > 0 ? xs[0] : 0) } });
