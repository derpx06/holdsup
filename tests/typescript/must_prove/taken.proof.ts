import { array, contract, int, nullable, number, object, optional, tuple } from "holdsup";
import { above, below, count, fromAnother, inside, isWhole, kinds, round } from "./taken";

const x = int(-9, 9);

contract(above, { inputs: { x: number() }, ensures: { "not below 0": (r, { x }) => r >= 0 || Number.isNaN(x) } });
contract(below, { inputs: { x }, ensures: { "not above 0": (r) => r <= 0 } });
contract(round, { inputs: { x }, ensures: { "about 3 times as much": (r, { x }) => r === x * Math.PI } });
contract(isWhole, { inputs: { x }, ensures: { always: (r) => r } });
contract(inside, { inputs: { xs: array(x, { max: 3 }) }, ensures: { "at least the length": (r, { xs }) => r >= xs.length } });
contract(fromAnother, { inputs: { x: number(-9, 9) }, ensures: { "whole and not below 0": (r) => r >= 0 && Number.isInteger(r) } });
contract(count, { inputs: { xs: nullable(array(x, { max: 3 })) }, ensures: { "the length, or -1": (r, { xs }) => r === (xs === null ? -1 : xs.length) } });
contract(kinds, { inputs: { pair: tuple(x, x), one: object({ a: x }), x: optional(x) }, ensures: { "only the pair is an array": (r) => r } });
