import { contract, int } from "holdsup";
import {
  boundCall, callsStatic, closesOverLet, countsArguments, defaultCallsItself, even, factorial, fromTable, later, many,
  restParameter, useCurrent, usesClass, usesThis,
  roundInFunction, roundInObject, roundInCast, roundTakenApart, roundInShorthand, roundInDefault, roundBehindAnother,
} from "./functions";

const x = int(0, 5);

contract(later, { inputs: { x }, ensures: { "is there": (r) => r !== undefined } });
contract(many, { inputs: { x }, ensures: { "is there": (r) => r !== undefined } });
contract(closesOverLet, { inputs: { x }, ensures: { "is a number": (r) => r >= 0 } });
contract(factorial, { inputs: { n: x }, ensures: { "is a number": (r) => r >= 0 } });
contract(even, { inputs: { n: x }, ensures: { "is right": (r, { n }) => r === (n % 2 === 0) } });
contract(defaultCallsItself, { inputs: { x }, ensures: { "is a number": (r) => r >= 0 } });
contract(restParameter, { inputs: { x }, ensures: { "is a number": (r) => r >= 0 } });
contract(countsArguments, { inputs: { x }, ensures: { "is a number": (r) => r >= 0 } });
contract(usesThis, { inputs: { x }, ensures: { "is a number": (r) => r >= 0 } });
contract(fromTable, { inputs: { x }, ensures: { "is a number": (r) => r >= 0 } });
contract(useCurrent, { inputs: { x }, ensures: { "is a number": (r) => r >= 0 } });
contract(usesClass, { inputs: { x }, ensures: { "is a number": (r) => r >= 0 } });
contract(callsStatic, { inputs: { x }, ensures: { "is a number": (r) => r >= 0 } });
contract(boundCall, { inputs: { x }, ensures: { "is a number": (r) => r >= 0 } });
contract(roundInFunction, { inputs: { n: int(0, 10_000_000) }, ensures: { "always 0": (r) => r === 0 } });
contract(roundInObject, { inputs: { n: int(0, 10_000_000) }, ensures: { "always 0": (r) => r === 0 } });
contract(roundInCast, { inputs: { n: int(0, 10_000_000) }, ensures: { "always 0": (r) => r === 0 } });
contract(roundTakenApart, { inputs: { n: int(0, 10_000_000) }, ensures: { "always 0": (r) => r === 0 } });
contract(roundInShorthand, { inputs: { n: int(0, 10_000_000) }, ensures: { "always 0": (r) => r === 0 } });
contract(roundInDefault, { inputs: { n: int(0, 10_000_000) }, ensures: { "always 0": (r) => r === 0 } });
contract(roundBehindAnother, { inputs: { n: int(0, 10_000_000) }, ensures: { "always 0": (r) => r === 0 } });
