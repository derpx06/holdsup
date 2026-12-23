import { array, contract, int } from "holdsup";
import {
  callsItself, callsTooEarly, changesOuter, fromIndex, gathers, givesOwn, growsWhileMapping, inBlock, keepsTheArray, returnsOwn, sharedCase,
  withThis,
} from "./callbacks";

const x = int(0, 1_000_000);
const xs = array(int(0, 10), { max: 2 });

contract(changesOuter, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(givesOwn, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(returnsOwn, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(keepsTheArray, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(growsWhileMapping, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(gathers, { inputs: { xs }, ensures: { "as long": (r, { xs }) => r === xs.length } });
contract(callsTooEarly, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(sharedCase, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(inBlock, { inputs: { x }, ensures: { "is one more": (r, { x }) => r === x + 1 } });
contract(callsItself, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(withThis, { inputs: { xs }, ensures: { "as long": (r, { xs }) => r.length === xs.length } });
contract(fromIndex, { inputs: { xs }, ensures: { "is true or false": (r) => r || !r } });
