import { contract, int } from "holdsup";
import { longSum, neighbour } from "./deep";

const x = int(0, 1_000_000);

contract(longSum, { inputs: { x }, ensures: { "at least x": (r, { x }) => r >= x } });
contract(neighbour, { inputs: { x }, ensures: { "ok: is x": (r, { x }) => r === x } });
