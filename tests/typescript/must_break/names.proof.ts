import { array, boolean, contract, int, object, optional } from "holdsup";
import { counted, dotted, indexed, marked } from "./names";

const x = int(0, 1_000_000);
const n = int(0, 100_000_000);

contract(dotted, { inputs: { p: object({ a: object({ b: x }), "a.b": x }), n }, ensures: { "is positive": (r) => r > 0 } });
contract(indexed, { inputs: { p: object({ xs: array(x, { max: 2 }), "xs[0]": x }), n }, ensures: { "is positive": (r) => r > 0 } });
contract(counted, { inputs: { p: object({ xs: array(x, { max: 2 }), "xs.length": int(0, 2) }), n }, ensures: { "is positive": (r) => r > 0 } });
contract(marked, { inputs: { p: object({ x: optional(boolean()), "x?": boolean() }), n }, ensures: { "is positive": (r) => r > 0 } });
