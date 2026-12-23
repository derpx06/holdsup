import { array, contract, int } from "holdsup";
import { first, fractionIndex, missingIsNaNWhenConverted, missingIsNotNaN, negativeIndex, pushedTogether } from "./missing";

const x = int(0, 1_000_000);
const xs = array(int(0, 1000), { max: 5 });

contract(missingIsNotNaN, { inputs: { x }, ensures: { "true once": (r, { x }) => r === (x === 12345), "ok: never true": (r) => !r } });
contract(missingIsNaNWhenConverted, { inputs: { x }, ensures: { "never true": (r) => !r, "ok: true once": (r, { x }) => r === (x === 12345) } });
contract(pushedTogether, { inputs: { x }, ensures: { "is two": (r) => r === 2, "ok: one or two": (r) => r === 1 || r === 2 } });
contract(first, { inputs: { xs }, ensures: { "is a number": (r) => r > 0, "ok: unless empty": (r, { xs }) => xs.length === 0 || r > 0 } });
contract(negativeIndex, { inputs: { xs }, ensures: { "is a number": (r) => r >= 0, "ok: NaN if empty": (r, { xs }) => (xs.length === 0) === isNaN(r) } });
contract(fractionIndex, { inputs: { xs }, ensures: { "is there": (r) => r >= 0 } });
