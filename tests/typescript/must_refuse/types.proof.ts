import { boolean, contract, int, object, optional, tuple } from "holdsup";
import {
  accessor, assertion, buildsText, digitNames, doubleAssertion, expectedError, hiddenAny, ignoredError, inherited,
  method, neverSet, numberOfList, oldAssertion, regexp, symbol, trustsOtherPredicate, trustsPredicate, usesChangedEnum, usesMeasuredEnum, usesPowerEnum, usesZeroEnum, wrongType,
} from "./types";

const x = int(0, 1_000_000);

contract(usesMeasuredEnum, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(usesZeroEnum, { inputs: { x }, ensures: { "minus infinity": (r) => r === -Infinity } });
contract(usesPowerEnum, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(usesChangedEnum, { inputs: { x }, ensures: { "one more": (r, { x }) => r === x + 1 } });
contract(numberOfList, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(hiddenAny, { inputs: { x }, ensures: { "is more": (r, { x }) => r > x } });
contract(assertion, { inputs: { x: optional(x) }, ensures: { "is a number": (r) => r >= 0 } });
contract(oldAssertion, { inputs: { x: optional(x) }, ensures: { "is a number": (r) => r >= 0 } });
contract(doubleAssertion, { inputs: { x }, ensures: { "is true or false": (r) => r || !r } });
contract(trustsPredicate, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(trustsOtherPredicate, { inputs: { x: optional(x) }, ensures: { "is a number": (r) => r >= 0 } });
contract(ignoredError, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(expectedError, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(buildsText, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(regexp, { inputs: { x }, ensures: { "is true or false": (r) => r || !r } });
contract(accessor, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(method, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(symbol, { inputs: { x }, ensures: { "is there": (r) => r !== undefined } });
contract(inherited, { inputs: { x }, ensures: { "is true": (r) => r } });
contract(wrongType, { inputs: { x }, ensures: { "is zero": (r) => r === 0 } });
contract(neverSet, { inputs: { k: int(1, 1000), n: x }, ensures: { "is true": (r) => r } });
contract(digitNames, { inputs: { x }, ensures: { "is x": (r, { x }) => r["0"] === x } });
