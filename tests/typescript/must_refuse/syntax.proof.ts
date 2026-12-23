import { array, bigint, contract, int, object } from "holdsup";
import {
  bigBits, breaksInside, catches, cleansUp, comma, computedName, defaultWithCase, deletes, fallsThrough, forIn, hole,
  instance, label, restOfPattern, 
  throwsFromHelper, usesVar, voidOperator,
} from "./syntax";

const x = int(0, 5);

contract(usesVar, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(label, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(catches, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(cleansUp, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(forIn, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(defaultWithCase, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(deletes, { inputs: { x }, ensures: { "is zero": (r) => r === 0 } });
contract(comma, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(instance, { inputs: { x }, ensures: { "is true": (r) => r } });
contract(hole, { inputs: { x }, ensures: { "is three": (r) => r === 3 } });
contract(fallsThrough, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(breaksInside, { inputs: { x }, ensures: { "is zero": (r) => r === 0 } });
contract(restOfPattern, { inputs: { o: object({ a: x, b: x }) }, ensures: { "not negative": (r) => r >= 0 } });
contract(voidOperator, { inputs: { x }, ensures: { "is absent": (r) => r === undefined } });
contract(bigBits, { inputs: { x: bigint(0n, 5n) }, ensures: { "not negative": (r) => r >= 0n } });
contract(computedName, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(throwsFromHelper, { inputs: { x }, mayThrow: () => true, ensures: { "never returns": () => false } });
