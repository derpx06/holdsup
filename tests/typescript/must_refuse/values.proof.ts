import { boolean, contract, int, object, optional } from "holdsup";
import { asLie2, cond, extra, guardElse, own, own2, own3, rec, shadow } from "./values";

const x = int(0, 9);

contract(shadow, { inputs: { x }, ensures: { "is right": (r, { x }) => r === 1 + x } });
contract(guardElse, { inputs: { x: optional(x) }, ensures: { "is right": (r, { x }) => r === (x === undefined ? 2 : x === 7 ? 3 : 1) } });
contract(rec, { inputs: { x }, ensures: { "is right": (r, { x }) => r === x } });
contract(asLie2, { inputs: { x: optional(x) }, ensures: { "is right": (r, { x }) => r === x } });
contract(cond, { inputs: { x, b: boolean() }, ensures: { "is right": (r, { x }) => r > x - 2 } });
contract(own, { inputs: { x }, ensures: { "is right": (r) => r === 1 } });
contract(own2, { inputs: { x }, ensures: { "is right": (r) => r === 1 } });
contract(own3, { inputs: { x }, ensures: { "is right": (r) => r === 1 } });
contract(extra, { inputs: { x }, ensures: { "is right": (r, { x }) => r === x } });
