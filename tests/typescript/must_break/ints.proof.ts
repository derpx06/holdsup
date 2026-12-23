import { bigint, contract, int, number } from "holdsup";
import { absInt, bit, divide, halve, hash, isPowerOfTwo, low, middle, swap, truncate, twice, unsigned, wrap } from "./ints";

const i32 = int(-2147483648, 2147483647);
const n31 = int(0, 2147483647);

contract(middle, { inputs: { a: n31, b: n31 }, ensures: { "not negative": (r) => r >= 0 } });
contract(hash, { inputs: { a: n31, b: int(0, 65535) }, ensures: { "not negative": (r) => r >= 0, "ok: is a whole number": (r) => Number.isInteger(r) } });
contract(absInt, { inputs: { x: i32 }, ensures: { "not negative": (r) => r >= 0 } });
contract(bit, { inputs: { n: int(0, 64) }, ensures: { "is positive": (r) => r > 0, "ok: isn't zero": (r) => r !== 0 } });
contract(low, { inputs: { x: i32 }, ensures: { "same as %": (r, { x }) => r === x % 256, "ok: is a byte": (r) => r >= 0 && r <= 255 } });
contract(truncate, { inputs: { x: number(-1e10, 1e10) }, ensures: { "same as trunc": (r, { x }) => r === Math.trunc(x) } });
contract(twice, { inputs: { x: int(0, 4294967296) }, ensures: { "changes nothing": (r, { x }) => r === x } });
contract(unsigned, { inputs: { x: i32 }, ensures: { "changes nothing": (r, { x }) => r === x, "ok: not negative": (r) => r >= 0 } });
contract(halve, { inputs: { x: i32 }, ensures: { "same as dividing": (r, { x }) => r === Math.trunc(x / 2), "ok: same as floor": (r, { x }) => r === Math.floor(x / 2) } });
contract(swap, { inputs: { a: int(0, 4294967295), b: int(0, 100) }, ensures: { "gives b": (r, { a, b }) => r === b && a < 2147483648 } });
contract(divide, { inputs: { a: bigint(), b: bigint() }, ensures: { "ok: smaller than a": (r, { a }) => (a >= 0n ? r <= a && r >= -a : r >= a && r <= -a) } });
contract(wrap, { inputs: { i: int(0, 100), n: int(0, 100) }, ensures: { "below n": (r, { n }) => r < n } });
contract(isPowerOfTwo, { inputs: { x: i32 }, ensures: { "isn't zero": (r, { x }) => !r || x > 0 } });
