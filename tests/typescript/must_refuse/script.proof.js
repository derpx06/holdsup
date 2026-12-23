import { boolean, contract, int, oneOf, optional } from "holdsup";
import { cast, wrongForItsRange } from "./script";

const x = int(0, 1_000_000);

contract(wrongForItsRange, { inputs: { x }, ensures: { "is absent": (r) => r === undefined } });
contract(cast, { inputs: { x: optional(x) }, ensures: { "is there": (r) => r !== undefined } });
