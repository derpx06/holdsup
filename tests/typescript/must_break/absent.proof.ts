import { array, contract, int, nullable, optional } from "holdsup";
import { both, byDefault, kind, loose, noDefault, pick, same, strict, text } from "./absent";

const x = int(0, 1_000_000);

contract(both, { inputs: { x: nullable(x) }, ensures: { "is never 12345 for a number": (r, { x }) => r === (x ?? 0), "ok: is x or 12345": (r, { x }) => r === 12345 || r === x } });
contract(both, { inputs: { x }, ensures: { "is less": (r) => r !== 12345 } });
contract(kind, { inputs: { x: nullable(x) }, ensures: { "null is undefined": (r) => r !== 1, "ok: is not undefined": (r) => r !== 2 } });
contract(kind, { inputs: { x: optional(x) }, ensures: { "undefined is a value": (r) => r !== 2, "ok: is not null": (r) => r !== 1 } });
contract(loose, { inputs: { x: nullable(x) }, ensures: { "null is not undefined": (r) => !r } });
contract(loose, { inputs: { x: optional(x) }, ensures: { "undefined is not null": (r) => !r } });
contract(strict, { inputs: { x: nullable(x) }, ensures: { "null is missing": (r, { x }) => r === (x !== null), "ok: is there": (r) => r } });
contract(pick, { inputs: { xs: array(nullable(x), { max: 2 }), i: int(0, 2) }, ensures: { "past the end is null": (r) => r !== 1, "null is past the end": (r) => r !== 2, "never a number": (r) => r !== 3 } });
contract(byDefault, { inputs: { x: nullable(x) }, ensures: { "null takes the default": (r, { x }) => r === (x ?? 12345) } });
contract(byDefault, { inputs: { x: optional(x) }, ensures: { "is x": (r, { x }) => r === (x ?? 0) } });
contract(noDefault, { inputs: { x: optional(x) }, ensures: { "is there": (r) => !r } });
contract(text, { inputs: { x: nullable(x) }, ensures: { "null has a type of its own": (r, { x }) => (r === "number") === (x === null) } });
contract(same, { inputs: { a: optional(x), b: nullable(x) }, ensures: { "null is undefined": (r, { a, b }) => r === (a == b), "never the same": (r) => !r } });
