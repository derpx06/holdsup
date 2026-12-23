import { array, contract, int } from "holdsup";
import { apart, at, entries, find, findIndex } from "./finding";

const x = int(0, 1000000);
const xs = array(x, { max: 3 });

contract(find, { inputs: { xs }, ensures: { "never 54321": (r) => r !== 54321 } });
contract(findIndex, { inputs: { xs, x }, ensures: { "never the last one": (r) => r < 2 } });
contract(at, { inputs: { xs, i: int(-3, 3) }, ensures: { "never 12345": (r) => r !== 12345 } });
contract(entries, { inputs: { xs }, ensures: { "always 0": (r) => r === 0 } });
contract(apart, { inputs: { x }, ensures: { "always 3": (r) => r === 3 } });
