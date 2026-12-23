import { contract, int } from "holdsup";
import {
  clock, dice, environment, hypotenuse, logs, mathPow, power, readsLet, readsSharedObject, remembers, secondCallDiffers, sharedLength, sine, throughAlias,
  throughGlobal, usesMap,
} from "./state";

const x = int(0, 5);

contract(secondCallDiffers, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(readsLet, { inputs: { x }, ensures: { "at least five": (r) => r >= 5 } });
contract(readsSharedObject, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(remembers, { inputs: { x }, ensures: { "is positive": (r) => r > 0 } });
contract(sharedLength, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(clock, { inputs: { x }, ensures: { "is positive": (r) => r > 0 } });
contract(dice, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(sine, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(power, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(mathPow, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(hypotenuse, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(environment, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(usesMap, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(throughGlobal, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(throughAlias, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(logs, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
