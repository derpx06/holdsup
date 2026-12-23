import { array, boolean, contract, int, object, oneOf, optional, union } from "holdsup";
import { byText, bySecondName, computed, empty, inside, isIn, kept, ofParameter, over, overLater, overMaybe, rest, restItems, sortsWhatItGot, spreadsKind, spreadsText, unlessSo } from "./fields";

const n = int(0, 9);
const o = object({ a: optional(n), b: n });
const xs = array(n, { max: 3 });

contract(over, { inputs: { o }, ensures: { "the first one stays": (r, { o }) => r === (o.a ?? 5), "or it doesn't": (r, { o }) => r === (o.a ?? -1) } });
contract(overMaybe, { inputs: { o: optional(o) }, ensures: { "the first one stays": (r, { o }) => r === (o?.a ?? 5) } });
contract(isIn, { inputs: { o }, ensures: { "if it has a value": (r, { o }) => r === (o.a !== undefined), "always": (r) => r } });
contract(rest, { inputs: { o }, ensures: { "is b or 1": (r, { o }) => r === 1 || r === o.b } });
contract(restItems, { inputs: { xs }, ensures: { "one less": (r, { xs }) => r === Math.max(0, xs.length - 1) } });
contract(computed, { inputs: { o }, ensures: { "is b": (r, { o }) => r === o.b } });
contract(empty, { inputs: { o: object({ a: optional(n), b: int(0, 1000000) }) }, ensures: { "is 1": (r) => r === 1 } });
contract(spreadsKind, { inputs: { k: optional(union(object({ kind: oneOf("a"), n }), object({ kind: oneOf("b") }))) }, ensures: { "is there": (r) => r >= 0 } });
contract(spreadsText, { inputs: { s: oneOf("ab", "") }, ensures: { "is 1": (r) => r === 1 } });
contract(inside, { inputs: { xs }, ensures: { "the first one": (r, { xs }) => r === (xs.length > 0 ? xs[0] : 0) } });
contract(ofParameter, { inputs: { xs }, ensures: { "the least": (r, { xs }) => xs.every((x) => r <= x) } });
contract(bySecondName, { inputs: { xs }, ensures: { "the first one": (r, { xs }) => r === (xs.length > 0 ? xs[0] : 0) } });
contract(kept, { inputs: { xs }, ensures: { "as many": (r, { xs }) => r === xs.length } });
contract(byText, { inputs: { xs }, ensures: { "the least": (r, { xs }) => xs.every((x) => r <= x) } });
contract(unlessSo, { inputs: { xs, c: boolean() }, ensures: { "the first one": (r, { xs }) => r === (xs.length > 0 ? xs[0] : 0) } });
contract(overLater, { inputs: { o: object({ a: optional(n), b: int(0, 1000000) }) }, ensures: { "is there": (r) => r >= 0 } });
contract(sortsWhatItGot, { inputs: { xs }, ensures: { "as many": (r, { xs }) => r.length === xs.length } });
