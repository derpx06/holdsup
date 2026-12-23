import { contract, int, number } from "holdsup";
import {
  addAll, addThenSubtract, cents, clampLow, isEven, max, middle, negate, next, percent, ratio, remainder, root, roundHalf, scale, signOf, square,
  third,
} from "./floats";

const x = number();
const small = number(-1000, 1000);

contract(addAll, { inputs: { a: small, b: small, c: small }, ensures: { "order doesn't matter": (r, { a, b, c }) => r === a + (b + c) } });
contract(addThenSubtract, { inputs: { a: small, b: small }, ensures: { "gives it back": (r, { a }) => r === a } });
contract(scale, { inputs: { x: number(0, 1000) }, ensures: { "gives it back": (r, { x }) => r === x } });
contract(percent, { inputs: { x: int(0, 1_000_000) }, ensures: { "is exact": (r, { x }) => r * 10 === x * 11, "ok: is more": (r, { x }) => r >= x } });
contract(clampLow, { inputs: { x }, ensures: { "at least zero": (r) => r >= 0, "ok: never below zero": (r) => !(r < 0) } });
contract(negate, { inputs: { x: int(-1000, 1000) }, ensures: { "same as subtracting": (r, { x }) => Object.is(r, 0 - x), "ok: equal to it": (r, { x }) => r === 0 - x } });
contract(roundHalf, { inputs: { x: small }, ensures: { "away from zero": (r, { x }) => r === Math.sign(x) * Math.floor(Math.abs(x) + 0.5) } });
contract(cents, { inputs: { x: number(0, 100) }, ensures: { "never less": (r, { x }) => r >= x } });
contract(next, { inputs: { x }, ensures: { "is more": (r, { x }) => r > x } });
contract(next, { inputs: { x: number(-1e300, 1e300) }, ensures: { "is more": (r, { x }) => r > x, "ok: is not less": (r, { x }) => r >= x } });
contract(next, { inputs: { x: int(0, 9007199254740992) }, ensures: { "is more": (r, { x }) => r > x } });
contract(middle, { inputs: { a: number(0, 1.7e308), b: number(0, 1.7e308) }, ensures: { "at most the larger": (r, { a, b }) => r <= Math.max(a, b) } });
contract(ratio, { inputs: { a: int(0, 1000), b: int(0, 1000) }, ensures: { "is a number": (r) => !Number.isNaN(r) } });
contract(ratio, { inputs: { a: int(-1000, 1000), b: int(1, 1000) }, ensures: { "times b": (r, { a, b }) => r * b === a } });
contract(square, { inputs: { x: number(1e-300, 1) }, ensures: { "is positive": (r) => r > 0, "ok: at least zero": (r) => r >= 0 } });
contract(max, { inputs: { a: x, b: x }, ensures: { "at least a": (r, { a }) => Number.isNaN(a) || r >= a } });
contract(max, { inputs: { a: x, b: x }, ensures: { "same as Math.max": (r, { a, b }) => Object.is(r, Math.max(a, b)) } });
contract(remainder, { inputs: { a: int(-1000, 1000), b: int(1, 1000) }, ensures: { "not negative": (r) => r >= 0, "ok: below b": (r, { b }) => r < b } });
contract(remainder, { inputs: { a: int(-1000, 1000), b: int(1, 1000) }, ensures: { "never minus zero": (r) => !Object.is(r, -0) } });
contract(root, { inputs: { x: int(0, 1_000_000) }, ensures: { "gives it back": (r, { x }) => r === x } });
contract(third, { inputs: { x: number(0, 1000) }, ensures: { "adds up": (r, { x }) => r === x } });
contract(isEven, { inputs: { x }, ensures: { "or the next is": (r, { x }) => r || (x + 1) % 2 === 0 } });
contract(signOf, { inputs: { x }, ensures: { "one of three": (r) => r === -1 || r === 0 || r === 1 } });
