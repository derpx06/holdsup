import { array, contract, int, nullable, object, optional } from "holdsup";
import { callIt, chain, chainLength, index, noChain } from "./chains";

const x = int(0, 1_000_000);
const o = optional(object({ a: object({ b: x }), xs: array(x, { max: 2 }) }));

contract(chain, { inputs: { o }, ensures: { "is never 12345 for an object": (r, { o }) => o === undefined || r !== 12345, "never uses the other": (r) => r !== 12345, "ok: is b": (r, { o }) => r === (o === undefined ? 12345 : o.a.b) } });
contract(chainLength, { inputs: { o }, ensures: { "at most two": (r) => r <= 2, "ok: at most five": (r) => r <= 5 } });
contract(noChain, { inputs: { o }, ensures: { "ok: is b": (r, { o }) => o === undefined || r === o.a.b } });
contract(index, { inputs: { xs: nullable(array(x, { max: 2 })), i: int(0, 2) }, ensures: { "is never 12345": (r) => r !== 12345 } });
contract(callIt, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x, "ok: at most x": (r, { x }) => r <= x } });
