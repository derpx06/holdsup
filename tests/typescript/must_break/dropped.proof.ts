import { contract, int } from "holdsup";
import {
  absentResult, besideComma, caseBesideDefault, comparedWithNull, comparedWithUndefined, fallback, fieldBesideType, lengthOfTuple, negatedObject, objectAsCondition,
  sameLetter, statement, unusedArgument, widenedString,
} from "./dropped";

const x = int(0, 1_000_000);

contract(comparedWithUndefined, { inputs: { x }, ensures: { "ok: is false": (r) => r === false } });
contract(comparedWithNull, { inputs: { x }, ensures: { "ok: is false": (r) => r === false } });
contract(objectAsCondition, { inputs: { x }, ensures: { "ok: is one": (r) => r === 1 } });
contract(negatedObject, { inputs: { x }, ensures: { "ok: is false": (r) => r === false } });
contract(lengthOfTuple, { inputs: { x }, ensures: { "ok: is two": (r) => r === 2 } });
contract(widenedString, { inputs: { x }, ensures: { "ok: is a": (r) => r === "a" } });
contract(sameLetter, { inputs: { x }, ensures: { "ok: is true": (r) => r } });
contract(absentResult, { inputs: { x }, ensures: { "ok: is absent": (r) => r === undefined } });
contract(fallback, { inputs: { x }, ensures: { "ok: is one": (r) => r === 1 } });
contract(caseBesideDefault, { inputs: { x }, ensures: { "ok: is one": (r) => r === 1 } });
contract(unusedArgument, { inputs: { x }, ensures: { "ok: is one": (r) => r === 1 } });
contract(statement, { inputs: { x }, ensures: { "ok: is one": (r) => r === 1 } });
contract(fieldBesideType, { inputs: { x }, ensures: { "ok: is x": (r, { x }) => r === x } });
contract(besideComma, { inputs: { x }, ensures: { "ok: is three": (r) => r === 3 } });
