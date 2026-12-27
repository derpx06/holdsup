import { array, contract, int, number, object, tuple } from "holdsup";
import { inside, moved, narrow, original, unknownLength } from "./spreads";

const x = int(0, 9);
const t = tuple(x, x);
contract(moved, { inputs: { p: object({ pos: t }), by: x }, ensures: { "only one": (r, { p, by }) => r.pos[0] === p.pos[0] + by && r.pos[1] === p.pos[1] } });
contract(original, { inputs: { t }, ensures: { "stays": (r, { t }) => r === t[0] } });
const n = object({ n: x });
contract(inside, { inputs: { t: tuple(n, n) }, ensures: { "9 or less": (r) => r <= 9 } });
contract(unknownLength, { inputs: { xs: array(x, { max: 3 }) }, ensures: { "9 or less": (r) => r <= 9 } });
contract(narrow, { inputs: { x: number(0, 1) }, ensures: { "1 or less": (r) => r <= 1 } });
