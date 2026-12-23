import { boolean, contract, int, number, optional } from "holdsup";
import count, { clamp, overloaded } from "./overloads";

const x = int(0, 1_000_000);

contract(clamp, { inputs: { value: number(), bound1: x }, ensures: { "at most the maximum": (r, { bound1 }) => Number.isNaN(r) || r <= bound1 } });
contract(clamp, { inputs: { value: x, bound1: x, bound2: optional(x) }, ensures: { "is one of them": (r, { value, bound1, bound2 }) => r === value || r === bound1 || r === bound2 } });
contract(overloaded, { inputs: { x }, ensures: { "is a number": (r) => r >= 0 } });
contract(count, { inputs: { x, strict: optional(boolean()) }, ensures: { "is x or one more": (r, { x }) => r - x === 0 || r - x === 1 } });
