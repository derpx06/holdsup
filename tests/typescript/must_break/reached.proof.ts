import { array, contract, int } from "holdsup";
import { lastSmall, sum } from "./reached";

const xs = array(int(0, 1_000_000), { max: 3 });

contract(lastSmall, { inputs: { xs }, ensures: { "is always missing": (r) => r === -1, "ok: is one of two": (r) => r === -1 || r === 12345 } });
contract(sum, { inputs: { xs }, ensures: { "is two": (r) => r === 2, "ok: is two or NaN": (r) => r === 2 || Number.isNaN(r) } });
