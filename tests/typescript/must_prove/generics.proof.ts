import { array, boolean, contract, int, oneOf, optional } from "holdsup";
import { absent, byKey, generic, kinds, lastOr, near, oneOfTwo } from "./generics";

const x = int(0, 1_000_000);

contract(generic, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(kinds, { inputs: { x, b: boolean(), k: oneOf("a", "b") }, ensures: { "is true": (r) => r } });
contract(lastOr, { inputs: { xs: array(x, { max: 3 }), other: x }, ensures: { "is right": (r, { xs, other }) => r === (xs[xs.length - 1] ?? other) } });
contract(absent, { inputs: { x: optional(x) }, ensures: { "is right": (r, { x }) => r === (x === undefined) } });
contract(oneOfTwo, { inputs: { x, b: boolean() }, ensures: { "is x or nothing": (r, { x, b }) => r === (b ? x : -1) } });
contract(near, { inputs: { x }, ensures: { "only zero": (r, { x }) => r === (x === 0) } });
contract(byKey, { inputs: { x: int(-9, 9) }, ensures: { "is x": (r, { x }) => r === x } });
