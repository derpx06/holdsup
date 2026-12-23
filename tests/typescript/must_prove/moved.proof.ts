import { array, boolean, contract, int, object, optional, tuple } from "holdsup";
import { anyResult, anything, assignsInside, branded, called, dictionary, direct, forEach, incrementsInside, kindOfFunction, logicalAssignment, looselyEqual, namedCallback, nullOrUndefined, optionalIndex, optionalPair, spreadsArray, spreadsObject, takesFunction, twoKindsOfValue, unknownValue, whichFunction, withOverloads } from "./moved";

const x = int(0, 1_000_000);
const xs = array(x, { max: 3 });

contract(whichFunction, { inputs: { xs }, ensures: { "is true": (r) => r } });
contract(forEach, { inputs: { xs }, ensures: { "not negative": (r) => r >= 0 } });
contract(takesFunction, { inputs: { x }, ensures: { "is a number": (r) => r >= 0 } });
contract(called, { inputs: { x }, ensures: { "is a number": (r) => r >= 0 } });
contract(direct, { inputs: { x }, ensures: { "is true": () => true } });
contract(withOverloads, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(namedCallback, { inputs: { xs: array(x, { max: 2 }) }, ensures: { "as long": (r, { xs }) => r.length === xs.length } });
contract(kindOfFunction, { inputs: { x }, ensures: { "is true": (r) => r } });
contract(anyResult, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(assignsInside, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(incrementsInside, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(logicalAssignment, { inputs: { x: optional(x) }, ensures: { "not negative": (r) => r >= 0 } });
contract(spreadsArray, { inputs: { x }, ensures: { "is two": (r) => r === 2 } });
contract(spreadsObject, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(looselyEqual, { inputs: { x }, ensures: { "is right": (r, { x }) => r === (x === 1) } });
contract(anything, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(unknownValue, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(twoKindsOfValue, { inputs: { x: boolean() }, ensures: { "not negative": (r) => r >= 0 } });
contract(dictionary, { inputs: { o: object({ a: x }) }, ensures: { "not negative": (r) => r >= 0 } });
contract(nullOrUndefined, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(optionalPair, { inputs: { x: tuple(x, x) }, ensures: { "not negative": (r) => r >= 0 } });
contract(branded, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(optionalIndex, { inputs: { xs: optional(array(x, { max: 2 })) }, ensures: { "not negative": (r) => r >= 0 } });
