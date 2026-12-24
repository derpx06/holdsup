import { array, boolean, contract, int } from "holdsup";
import { after, afterBlock, again, both, given, hidden, inCase, item, kept, lifted, param, plain, rounds, twice } from "./older";

const n = int(0, 4);
const xs = array(int(0, 9), { max: 3 });

contract(twice, { inputs: { n }, ensures: { "at least 0": (r) => r >= 0 } });
contract(kept, { inputs: { n }, ensures: { "at least 0": (r) => r >= 0 } });
contract(after, { inputs: { n }, ensures: { "is n": (r, { n }) => r === n } });
contract(afterBlock, { inputs: { x: n }, ensures: { "at least 0": (r) => r >= 0 } });
contract(param, { inputs: { x: n }, ensures: { "at least 0": (r) => r >= 0 } });
contract(lifted, { inputs: { x: n }, ensures: { "at least 0": (r) => r >= 0 } });
contract(item, { inputs: { xs }, ensures: { "at least 0": (r) => r >= 0 } });
contract(inCase, { inputs: { n }, ensures: { "at least 0": (r) => r >= 0 } });
contract(rounds, { inputs: { xs }, ensures: { "at least 0": (r) => r >= 0 } });
contract(both, { inputs: { xs }, ensures: { "not too long": (r) => r.length < 9 } });
contract(hidden, { inputs: { xs }, ensures: { "not too long": (r) => r.length < 9 } });
contract(given, { inputs: { xs }, ensures: { "not too long": (r) => r.length < 9 } });
contract(again, { inputs: { xs }, ensures: { "at least 0": (r) => r >= 0 } });
contract(plain, { inputs: { on: boolean() }, ensures: { "not empty": (r) => r !== "" } });
