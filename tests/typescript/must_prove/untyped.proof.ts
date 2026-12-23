import { array, boolean, contract, int, number, object, tuple } from "holdsup";
import ascending, { callsNext, next, total, untyped } from "./untyped.js";

const x = int(0, 1_000_000);

contract(untyped, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(ascending, {
  inputs: { a: number(), b: number() },
  ensures: { "has the sign": (r, { a, b }) => (r === -1) === a < b && (r === 1) === a > b, "is NaN when either is": (r, { a, b }) => Number.isNaN(r) === (Number.isNaN(a) || Number.isNaN(b)) },
});
contract(next, { inputs: { x }, ensures: { "is more": (r, { x }) => r === x + 1 } });
contract(total, { inputs: { lines: array(object({ qty: int(0, 9), price: int(0, 9) }), { max: 2 }), rates: tuple(int(1, 3)), o: object({ round: boolean() }) }, ensures: { "at least one": (r) => r >= 1 } });
contract(callsNext, { inputs: { x }, ensures: { "goes up": (r, { x }) => r > x } });
