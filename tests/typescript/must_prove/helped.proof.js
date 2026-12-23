import { array, boolean, contract, int, oneOf } from "holdsup";
import { callsUntyped, chunks, doubled, oddText, saysAny, twoTypes, untypedResult } from "./helped";

const x = int(0, 1_000_000);

contract(callsUntyped, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(twoTypes, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(twoTypes, { inputs: { x: boolean() }, ensures: { "is x": (r, { x }) => r === x } });
contract(saysAny, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(oddText, { inputs: { x: oneOf("*/ (", "b") }, ensures: { "is x": (r, { x }) => r === x } });
contract(untypedResult, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
const xs = array(int(0, 9), { max: 4 });
contract(chunks, { inputs: { xs, n: int(1, 3) }, ensures: { "covers all": (r, { xs, n }) => r.length === Math.ceil(xs.length / n), "in order": (r, { xs, n }) => r.every((c, i) => c.every((x, j) => x === xs[i * n + j])) } });
contract(doubled, { inputs: { xs }, ensures: { "is twice": (r, { xs }) => r.length === xs.length && r.every((y, i) => y === xs[i] * 2) } });
