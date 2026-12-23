import { contract, int, optional } from "holdsup";
import { step } from "./script.js";

contract(step, { inputs: { x: int(0, 1_000_000), by: optional(int(1, 10)) }, ensures: { "goes up": (r, { x }) => r > x } });
