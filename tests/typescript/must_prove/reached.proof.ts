import { array, contract, int, nullable, object } from "holdsup";
import { lastSmall, narrowAdd, nullMath, objectLast, smallest } from "./reached";

const x = int(0, 9);

contract(lastSmall, { inputs: { xs: array(x, { max: 3 }) }, ensures: { "is right": (r, { xs }) => { let y = -1; for (const x of xs) if (x < 5) y = x; return r === y; } } });
contract(smallest, { inputs: { xs: array(x, { max: 3 }) }, ensures: { "is right": (r, { xs }) => xs.length === 0 ? r === -1 : xs.every((x) => r <= x) && xs.includes(r) } });
contract(objectLast, { inputs: { xs: array(object({ n: x }), { max: 3 }) }, ensures: { "is right": (r, { xs }) => r === (xs[xs.length - 1]?.n ?? -1) } });
contract(narrowAdd, { inputs: { xs: array(x, { max: 3 }) }, ensures: { "is right": (r, { xs }) => (xs.includes(7) ? Number.isNaN(r) : r === 2) } });
contract(nullMath, { inputs: { x: nullable(x) }, ensures: { "is right": (r, { x }) => r === (x === null || x === 0 ? -97 : -(x + 1) * 100) } });
