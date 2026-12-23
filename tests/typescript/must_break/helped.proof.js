import { array, contract, int } from "holdsup";
import { callsUntyped, gathers } from "./helped";

const x = int(0, 1_000_000);

contract(callsUntyped, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x, "ok: is at most x": (r, { x }) => r <= x } });
contract(gathers, { inputs: { xs: array(x, { max: 3 }) }, ensures: { "keeps all": (r, { xs }) => r.length === xs.length, "ok: adds none": (r, { xs }) => r.length <= xs.length } });
