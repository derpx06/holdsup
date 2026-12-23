import { array, contract, int, nullable, object, optional } from "holdsup";
import { abs, asLie, asNum, bools, each, eachIn, eachNested, eachPush, guard, later, lies, loopVar, mapped, maxBy, maxOf, nested, sums, sums2, twice } from "./values";

const x = int(0, 9);
const xs = array(int(0, 4), { max: 3 });
const os = array(object({ n: int(0, 4) }), { max: 3 });

contract(twice, { inputs: { p: x }, ensures: { "is right": (r, { p }) => r === p * 10 + 3 } });
contract(nested, { inputs: { x, y: x }, ensures: { "is right": (r, { x, y }) => r === x - y } });
contract(later, { inputs: { x }, ensures: { "is right": (r, { x }) => r === 5 + x } });
contract(mapped, { inputs: { xs, k: x }, ensures: { "is right": (r, { xs, k }) => r.length === xs.length && r.every((b, i) => b === (xs[i]! + i > k)) } });
contract(sums, { inputs: { xs }, ensures: { "is right": (r, { xs }) => { let t = 0; for (const x of xs) t += x; return r === t; } } });
contract(sums2, { inputs: { xs: os }, ensures: { "is right": (r, { xs }) => { let t = 0; for (const x of xs) t += x.n; return r === t; } } });
contract(maxOf, { inputs: { xs }, ensures: { "is right": (r, { xs }) => r === undefined ? xs.length === 0 : xs.every((x) => x <= r) && xs.includes(r) } });
contract(maxBy, { inputs: { xs: os }, ensures: { "is right": (r, { xs }) => xs.every((x) => x.n >= r) } });
contract(each, { inputs: { xs }, ensures: { "is right": (r, { xs }) => { let n = 0, l = -1; for (let i = 0; i < xs.length; i++) if (xs[i] !== 2) { n += xs[i]!; l = i; } return r === n * 10 + l; } } });
contract(eachNested, { inputs: { xs }, ensures: { "is right": (r, { xs }) => { let n = 0; for (const x of xs) { for (const y of xs) if (y <= x) n++; if (x !== 1) n += 100; } return r === n; } } });
contract(eachIn, { inputs: { xs }, ensures: { "is right": (r, { xs }) => { let n = 0; for (const x of xs) { for (const y of xs) if (y !== x) n++; if (x === 3) return r === n; } return r === n; } } });
contract(eachPush, { inputs: { xs }, ensures: { "is right": (r, { xs }) => r.length === xs.length && r.every((y, i) => y === xs[i]! + 1) } });
contract(bools, { inputs: { xs: array(nullable(int(0, 4)), { max: 3 }) }, ensures: { "is right": (r, { xs }) => { let n = 0; for (const x of xs) if (x !== null && x !== 0) n++; return r === n; } } });
contract(abs, { inputs: { xs: array(int(-4, 4), { max: 3 }) }, ensures: { "is right": (r) => r.every((y) => y >= 0) } });
contract(lies, { inputs: { x }, ensures: { "is false": (r) => r === false } });
contract(guard, { inputs: { x: optional(x) }, ensures: { "is right": (r, { x }) => r === (x === undefined || x === 7 ? -1 : x + 1) } });
contract(asNum, { inputs: { x: optional(x) }, ensures: { "is right": (r, { x }) => x === undefined ? Number.isNaN(r) : r === x + 1 } });
contract(asLie, { inputs: { x }, ensures: { "is right": (r) => !r } });
contract(loopVar, { inputs: { xs }, ensures: { "is right": (r, { xs }) => { let t = 0; for (const x of xs) t = t * 10 + x; return r === t; } } });
