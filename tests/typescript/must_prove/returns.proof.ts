import { array, contract, int } from "holdsup";
import { assigns, counts, inside, pushes, sorts, sortsInParens } from "./returns";

const n = int(0, 1000000);
const xs = array(int(0, 9), { max: 3 });

contract(sorts, { inputs: { a: n, b: n }, ensures: { "the smaller one": (r, { a, b }) => r === Math.min(a, b) } });
contract(sortsInParens, { inputs: { a: n, b: n }, ensures: { "the smaller one": (r, { a, b }) => r === Math.min(a, b) } });
contract(pushes, { inputs: { xs }, ensures: { "one for each": (r, { xs }) => r.length === xs.length && r.every((x, i) => x === (xs[i]! > 5 ? xs[i] : 0)) } });
contract(assigns, { inputs: { xs }, ensures: { "the last one": (r, { xs }) => r === (xs[xs.length - 1] ?? -1) } });
contract(counts, { inputs: { xs }, ensures: { "how many": (r, { xs }) => r === xs.length } });
contract(inside, { inputs: { xs }, ensures: { "sorted if there is one": (r, { xs }) => r === (xs.length ? 1 : 3) } });
