import { array, contract, int, nullable } from "holdsup";
import { fib, grows, narrowLie, nullIndex, table } from "./reached";

const x = int(0, 9);

contract(fib, { inputs: { f: x }, ensures: { "is not negative": (r) => r >= 0 } });
contract(grows, { inputs: { x }, ensures: { "is not negative": (r) => r >= 0 } });
contract(table, { inputs: { x }, ensures: { "is not negative": (r) => r >= 0 } });
contract(narrowLie, { inputs: { xs: array(x, { max: 3 }) }, ensures: { "is one": (r) => r === 1 } });
contract(nullIndex, { inputs: { x: nullable(x) }, ensures: { "is not negative": (r) => r >= 5 } });
