import { array, bigint, boolean, contract, int, nullable, number, object, oneOf, optional } from "holdsup";
import { byKind, cube, hasFirst, inRange, kindOf, kinds, power } from "./kinds";

const x = int(0, 1_000_000);
const any = number();
const whole = int(-1000, 1000);

contract(kindOf, { inputs: { x }, ensures: { "is true": (r) => r } });
contract(kinds, { inputs: { b: boolean(), i: bigint(), s: oneOf("a", "b"), n: nullable(x), xs: array(x, { max: 2 }), o: object({ a: x }) }, ensures: { "is true": (r) => r } });
contract(inRange, { inputs: { number: x, start: x, end: optional(x) }, ensures: { "is right": (r, { number, start, end }) => typeof end === "number" || r === number < start } });
contract(byKind, { inputs: { x: optional(x) }, ensures: { "tells them apart": (r, { x }) => r === (x === undefined ? 2 : 1) } });
contract(hasFirst, { inputs: { xs: array(x, { max: 2 }) }, ensures: { "unless empty": (r, { xs }) => r === xs.length > 0 } });
contract(power, { inputs: { x: any, y: any }, requires: { "to the zeroth": ({ y }) => y === 0 }, ensures: { "is one, even for NaN": (r) => r === 1 } });
contract(power, { inputs: { x: any, y: any }, requires: { "one side is NaN": ({ x, y }) => y !== 0 && (Number.isNaN(x) || Number.isNaN(y)) }, ensures: { "is NaN": (r) => Number.isNaN(r) } });
contract(power, { inputs: { x: any, y: whole }, requires: { "of zero": ({ x, y }) => x === 0 && y !== 0 }, ensures: { "keeps the sign for odd powers": (r, { x, y }) => Object.is(r, y > 0 ? (y % 2 === 0 ? 0 : x) : y % 2 === 0 ? Infinity : 1 / x) } });
contract(power, { inputs: { x: any, y: any }, requires: { "to infinity": ({ x, y }) => y === Infinity && !Number.isNaN(x) }, ensures: { "is NaN for one": (r, { x }) => Number.isNaN(r) === (Math.abs(x) === 1), "vanishes below one": (r, { x }) => Math.abs(x) >= 1 || Object.is(r, 0) } });
contract(power, { inputs: { x: number(-1e9, -1e-9), y: number(0.1, 0.9) }, ensures: { "is NaN": (r) => Number.isNaN(r) } });
contract(cube, { inputs: { x: bigint() }, ensures: { "is exact": (r, { x }) => r - x * x * x === 1000000000000000000n } });
