import { array, boolean, contract, int, optional } from "holdsup";
import { through, twoKinds } from "./generics";

const x = int(0, 1_000_000);

contract(twoKinds, { inputs: { x: optional(x), b: boolean() }, ensures: { "at most one": (r) => r <= 1 } });
contract(through, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
