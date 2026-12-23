import { contract, int } from "holdsup";
import { one, untyped } from "./declared.js";

const x = int(0, 1_000_000);

contract(one, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(untyped, { inputs: { x }, ensures: { "is there": (r) => r !== undefined } });
