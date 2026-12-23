import { contract, int, optional } from "holdsup";
import near, { rate } from "./declared.js";

const x = int(0, 1_000_000);

contract(near, { inputs: { a: x, b: x }, ensures: { "only if they are the same": (r, { a, b }) => r === (a === b) } });
contract(near, { inputs: { a: x, b: x, tolerance: optional(x) }, ensures: { "always near itself": (r, { a, b }) => a !== b || r } });
contract(rate, { inputs: { x }, ensures: { "is seven times x": (r, { x }) => r === 7 * x } });
