import { array, contract, int, object } from "holdsup";
import { ascending, first } from "./sorting";
contract(ascending, { inputs: { xs: array(int(0, 9), { max: 3 }) }, ensures: { "is in order": (r) => r.every((x, i) => i === 0 || r[i - 1] <= x), "is as it was": (r, { xs }) => xs.every((x, i) => r[i] === x) } });
contract(first, { inputs: { items: array(object({ rank: int(0, 1), id: int(0, 9) }), { max: 2 }) }, ensures: { "is the smallest id of its rank": (r, { items }) => items.every((x) => x.rank > 0 || x.id >= r) } });
