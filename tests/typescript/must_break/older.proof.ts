import { boolean, contract, int, object, oneOf } from "holdsup";
import { binary, classes, last, swapped } from "./older";

const n = int(0, 5);

contract(last, { inputs: { n }, ensures: { "at most 9": (r) => r < 10, "ok: at most 10": (r) => r <= 10 } });
contract(binary, { inputs: { n }, ensures: { "never 100": (r) => r !== "100", "ok: never 001": (r) => r !== "001" } });
contract(classes, { inputs: { on: boolean(), name: oneOf("", "b") }, ensures: { "with b if it is on": (r, { on }) => (r === "a b") === on, "ok: no space at the end": (r) => r === "a" || r === "a b" } });
contract(swapped, { inputs: { r: object({ x: n, y: n }) }, ensures: { "never below 0": (d) => d >= 0, "ok: at least -5": (d) => d >= -5 } });
