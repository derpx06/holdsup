import { contract, int } from "holdsup";
import { believes, gathers, merged } from "./overloads";

const x = int(0, 1_000_000);

contract(gathers, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(believes, { inputs: { x }, ensures: { "is there": (r) => r !== undefined } });
contract(merged, { inputs: { x }, ensures: { "is more": (r, { x }) => r > x } });
