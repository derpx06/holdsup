import { array, contract, int, nullable, object, optional } from "holdsup";
import { asFlag, asNumber, each, eachIndex, guarded, later, notVoid, sums, sumsBy, through, truthy, twice } from "./values";

const x = int(0, 1_000_000);
const xs = array(x, { max: 3 });

contract(twice, { inputs: { p: x }, ensures: { "is zero": (r) => r === 0, "ok: is the difference": (r, { p }) => r === p - 3 } });
contract(later, { inputs: { x }, ensures: { "is the first value": (r) => r === 1 } });
contract(each, { inputs: { xs }, ensures: { "counts all": (r, { xs }) => r === xs.length, "ok: at most all": (r, { xs }) => r <= xs.length } });
contract(eachIndex, { inputs: { xs }, ensures: { "is the length": (r, { xs }) => r === xs.length, "ok: is the last index": (r, { xs }) => r === xs.length - 1 } });
contract(sums, { inputs: { xs }, ensures: { "is not 12345": (r) => r !== 12345 } });
contract(sumsBy, { inputs: { xs: array(object({ n: x }), { max: 2 }) }, ensures: { "is the first": (r, { xs }) => r === (xs[0]?.n ?? 0) } });
contract(guarded, { inputs: { x: optional(x) }, ensures: { "is true for every number": (r, { x }) => r === (x === undefined ? 0 : 1) } });
contract(truthy, { inputs: { xs: array(nullable(x), { max: 2 }) }, ensures: { "keeps zero": (r, { xs }) => { let n = 0; for (const x of xs) if (x !== null) n++; return r === n; } } });
contract(asNumber, { inputs: { x: optional(x) }, ensures: { "is a number": (r) => !Number.isNaN(r) } });
contract(asFlag, { inputs: { x }, ensures: { "one is true": (r, { x }) => r === (x === 1) } });
contract(notVoid, { inputs: { x }, ensures: { "void is undefined": (r) => r } });
contract(through, { inputs: { xs, d: x }, ensures: { "is the first": (r, { xs, d }) => r === (xs[0] ?? d) } });
