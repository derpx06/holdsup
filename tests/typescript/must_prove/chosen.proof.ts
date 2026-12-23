import { array, boolean, contract, int } from "holdsup";
import { before, counted, loop, made, sizes, total } from "./chosen";
const xs = array(int(0, 9), { max: 3 });
contract(total, { inputs: { xs, ys: xs, c: boolean() }, ensures: { "at most 27": (r) => r <= 27 } });
contract(loop, { inputs: { xs, ys: xs, c: boolean() }, ensures: { "at most 27": (r) => r <= 27 } });
contract(sizes, { inputs: { xs, ys: xs, c: boolean() }, ensures: { "all the same": (r) => r === 0 } });
contract(counted, { inputs: { xs, ys: xs, c: boolean() }, ensures: { "each twice": (r, { xs, ys, c }) => r === 2 * (c ? xs : ys).length } });
contract(before, { inputs: { x: int(0, 9), c: boolean() }, ensures: { "twice as much": (r, { x }) => r === 2 * x } });
contract(made, { inputs: { x: int(0, 9) }, ensures: { "two of them": (r, { x }) => r === 2 * x } });
