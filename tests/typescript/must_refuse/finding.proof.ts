import { array, contract, int, optional } from "holdsup";
import { apartInside, atItem, entriesChanged, entriesDefault, entriesWhole, findItem, findKeeps, square } from "./finding";

const x = int(0, 9);
const xs = array(x, { max: 3 });

contract(entriesChanged, { inputs: { x }, ensures: { rule: (r, { x }) => r === x + 5 } });
contract(entriesWhole, { inputs: { xs }, ensures: { rule: (r) => r >= 0 } });
contract(entriesDefault, { inputs: { xs: array(optional(x), { max: 3 }) }, ensures: { rule: (r) => r >= 0 } });
contract(findKeeps, { inputs: { x }, ensures: { rule: (r) => r === 3 } });
contract(findItem, { inputs: { x }, ensures: { rule: (r) => r === 5 } });
contract(atItem, { inputs: { x }, ensures: { rule: (r) => r === 5 } });
contract(apartInside, { inputs: { x }, ensures: { rule: (r) => r === 5 } });
contract(square, { inputs: { x: int(2, 9) }, ensures: { rule: (r, { x }) => r === x * x } });
