import { bigint, contract, int, number } from "holdsup";
import {
  MAX, abs, add, average, cap, clamp, compound, divide, flags, gcd, isNaNTest, minusZero, notNumber, percentOff, round, sign, toInt, wrap,
} from "./numbers";

const x = number();

contract(clamp, { inputs: { x, lo: int(-100, 100), hi: int(-100, 100) }, requires: { ordered: ({ lo, hi }) => lo <= hi }, ensures: { "in range unless NaN": (r, { x, lo, hi }) => isNaN(x) || (r >= lo && r <= hi) } });
contract(isNaNTest, { inputs: { x }, ensures: { "same as Number.isNaN": (r, { x }) => r === Number.isNaN(x) } });
contract(minusZero, { inputs: { x }, ensures: { "same as Object.is": (r, { x }) => r === Object.is(x, -0) } });
contract(add, { inputs: { a: x, b: x }, ensures: { commutes: (r, { a, b }) => Object.is(r, b + a) } });
contract(percentOff, { inputs: { price: int(0, 1_000_000), off: int(0, 100) }, ensures: { "never negative": (r) => r >= 0, "at most the price": (r, { price }) => r <= price } });
contract(cap, { inputs: { x: int(0, 1_000_000) }, ensures: { "at most the limit": (r) => r <= MAX } });
contract(toInt, { inputs: { x }, ensures: { "is a 32-bit number": (r) => Number.isInteger(r) && r >= -2147483648 && r <= 2147483647 } });
contract(flags, { inputs: { x }, ensures: { "from 16 to 31": (r) => r >= 16 && r <= 31 } });
contract(divide, { inputs: { a: int(0, 1000), b: int(0, 1000) }, ensures: { "at most a": (r, { a }) => r <= a } });
contract(wrap, { inputs: { i: int(-1000, 1000), n: int(1, 1000) }, ensures: { "is an index": (r, { n }) => r >= 0 && r < n } });
contract(abs, { inputs: { x: bigint() }, ensures: { "not negative": (r) => r >= 0n } });
contract(gcd, { inputs: { a: bigint(0n, 30n), b: bigint(0n, 30n) }, ensures: { "divides both": (r, { a, b }) => r === 0n || (a % r === 0n && b % r === 0n) } });
contract(sign, { inputs: { x }, ensures: { "has the sign": (r, { x }) => isNaN(x) || r === Math.sign(x) } });
contract(compound, { inputs: { x: int(-1_000_000, 1_000_000) }, ensures: { "gives it back": (r, { x }) => r === x } });
contract(round, { inputs: { x: number(-1000, 1000) }, ensures: { "within a half": (r, { x }) => Math.abs(r - x) <= 0.5 } });
contract(average, { inputs: { a: number(0, 1e300), b: number(0, 1e300) }, ensures: { "is finite": (r) => Number.isFinite(r) } });
contract(notNumber, { inputs: { undefined: int(0, 1000), NaN: int(0, 1000) }, ensures: { "adds up": (r, { undefined, NaN }) => r + NaN === undefined } });
