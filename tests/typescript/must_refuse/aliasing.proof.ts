import { array, contract, int, object } from "holdsup";
import {
  assignedAlias, assignedElement, assignedObject, assignedParameter, changedByHelper, changesWhileLooping, innerPush, insideArray, insideObject, pops,
  pushesToParameter, returnedAlias, reverses, sameObject, secondName, shortens, sorts, writesField, writesParameter, writesPastTheEnd,
} from "./aliasing";

const x = int(0, 1_000_000);
const xs = array(int(0, 1000), { min: 2, max: 2 });

contract(assignedAlias, { inputs: { x }, ensures: { "is two": (r) => r === 2 } });
contract(assignedParameter, { inputs: { xs, x }, ensures: { "is two": (r) => r === 2 } });
contract(assignedObject, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(assignedElement, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(pushesToParameter, { inputs: { xs }, ensures: { "is three": (r) => r === 3 } });
contract(writesParameter, { inputs: { xs }, ensures: { "is two": (r) => r === 2 } });
contract(writesField, { inputs: { o: object({ n: x }) }, ensures: { "is one": (r) => r === 1 } });
contract(sorts, { inputs: { xs }, ensures: { "is two": (r) => r === 2 } });
contract(reverses, { inputs: { xs }, ensures: { "is two": (r) => r === 2 } });
contract(secondName, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(insideObject, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(insideArray, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(innerPush, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(changedByHelper, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(returnedAlias, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(changesWhileLooping, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(shortens, { inputs: { x }, ensures: { "is zero": (r) => r === 0 } });
contract(writesPastTheEnd, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(sameObject, { inputs: { x }, ensures: { "is false": (r) => r === false } });
contract(pops, { inputs: { x }, ensures: { "is zero": (r) => r === 0 } });
