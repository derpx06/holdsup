import { array, contract, int, object, optional } from "holdsup";
import { chainEach, skipped } from "./chains";

const x = int(0, 1_000_000);
const o = object({ a: object({ b: x }), xs: array(x, { max: 2 }), g: object({ c: optional(object({ d: x })) }) });

contract(chainEach, { inputs: { o: optional(o) }, ensures: { "is right": (r, { o }) => r === (o === undefined || o.xs.length === 0 ? 5 : 6) } });
contract(skipped, { inputs: { o: optional(array(x, { max: 2 })) }, ensures: { "not negative": (r) => r >= 0 } });
