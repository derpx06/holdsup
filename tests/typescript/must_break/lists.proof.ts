import { array, contract, int } from "holdsup";
import { average, countdown, cut, distinct, inserted, largest, pastTheEnd, replaceFirst, search, skips, sum } from "./lists";

const xs = array(int(-100, 100), { max: 5 });

contract(largest, { inputs: { xs }, ensures: { "is in the list": (r, { xs }) => { for (const x of xs) if (x === r) return true; return xs.length === 0; }, "ok: at least each": (r, { xs }) => { for (const x of xs) if (x > r) return false; return true; } } });
contract(sum, { inputs: { xs: array(int(0, 100), { max: 4 }) }, ensures: { "at least the first": (r, { xs }) => xs.length === 0 || r >= xs[0] } });
contract(pastTheEnd, { inputs: { xs }, ensures: { "is a number": (r) => !isNaN(r), "ok: is never one": (r) => isNaN(r) } });
contract(search, { inputs: { xs, x: int(-100, 100) }, requires: { sorted: ({ xs }) => { for (let i = 1; i < xs.length; i++) if (xs[i - 1] > xs[i]) return false; return true; } }, ensures: { "misses nothing": (r, { xs, x }) => { if (r !== -1) return true; for (const y of xs) if (y === x) return false; return true; }, "ok: is right": (r, { xs, x }) => r === -1 || xs[r] === x } });
contract(average, { inputs: { xs }, ensures: { "in range": (r) => r >= -100 && r <= 100 } });
contract(distinct, { inputs: { xs: array(int(0, 100), { max: 4 }) }, ensures: { "no repeats": (r) => { for (let i = 0; i < r.length; i++) for (let j = 0; j < i; j++) if (r[i] === r[j]) return false; return true; }, "ok: no longer": (r, { xs }) => r.length <= xs.length } });
contract(replaceFirst, { inputs: { xs }, ensures: { "is twice the length": (r, { xs }) => r === xs.length * 2, "ok: is the length": (r, { xs }) => r === xs.length } });
contract(countdown, { inputs: { n: int(-5, 10) }, ensures: { "takes n steps": (r, { n }) => r === n, "ok: unless n is small": (r, { n }) => (n > 0 ? r === n : r === 1) } });
contract(skips, { inputs: { xs }, ensures: { "counts what isn't zero": (r, { xs }) => { let n = 0; for (const x of xs) if (x !== 0) n++; return r === n; } } });
contract(inserted, { inputs: { list: xs, at: int(0, 6) }, ensures: { "at its place": (r, { at }) => r[at] === 7, "ok: one more": (r, { list }) => r.length === list.length + 1 } });
contract(cut, { inputs: { list: xs, from: int(-6, 6), count: int(0, 6) }, ensures: { "as many as it should": (r, { count }) => r.length === count, "never the last two": (r, { list }) => list.length < 5 || r.length !== 2 || r[1] !== list[4], "ok: at most": (r, { count }) => r.length <= count } });
