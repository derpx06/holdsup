import { array, contract, int, number } from "holdsup";
import { allOfNone, byName, emptyReduce, indexOfNaN, lastOnes, order, readsLate, resultIsDropped, stopsEarly, throwsInside } from "./callbacks";

const xs = array(int(0, 1000), { max: 3 });

contract(allOfNone, { inputs: { xs }, ensures: { "not for an empty list": (r, { xs }) => xs.length > 0 || !r } });
contract(emptyReduce, { inputs: { xs }, ensures: { "ok: not negative": (r) => r >= 0 } });
contract(throwsInside, { inputs: { xs }, ensures: { "ok: as long": (r, { xs }) => r.length === xs.length } });
contract(stopsEarly, { inputs: { xs }, mayThrow: ({ xs }) => xs.includes(999), ensures: { "no item is 999": (_, { xs }) => !xs.includes(999), "ok: looks at the first": (r, { xs }) => xs[0] !== 1 || r } });
contract(indexOfNaN, { inputs: { xs: array(number(), { max: 2 }) }, ensures: { "is false": (r) => !r } });
contract(lastOnes, { inputs: { xs, n: int(0, 3) }, ensures: { "at most n": (r, { n }) => r.length <= n } });
contract(byName, { inputs: { xs }, ensures: { "adds five": (r, { xs }) => r.every((y, i) => y === xs[i] + 5) } });
contract(readsLate, { inputs: { x: int(0, 1_000_000) }, ensures: { "is one": (r) => r === 1 } });
contract(resultIsDropped, { inputs: { xs }, ensures: { "ok: is one": (r) => r === 1 } });
contract(order, { inputs: { xs }, ensures: { "is the plain sum": (r, { xs }) => r === xs.reduce((a, x) => a + x, 0) } });
