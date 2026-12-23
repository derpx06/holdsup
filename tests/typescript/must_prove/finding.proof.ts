import { array, contract, int, object, optional } from "holdsup";
import { at, atMissing, atOdd, counts, entries, entriesIndex, entriesLet, entriesLine, find, findIndex, findLine, findMissing, findTag, firstOf, last, table } from "./finding";

const xs = array(int(0, 9), { max: 3 });
const lines = array(object({ sku: int(0, 9), n: int(0, 9), tag: optional(int(0, 2)) }), { max: 3 });
const holes = array(optional(int(0, 9)), { max: 3 });

contract(find, { inputs: { xs, least: int(0, 9) }, ensures: { "the first one": (r, { xs, least }) => r === (xs[0]! > least ? xs[0] : xs[1]! > least ? xs[1] : xs[2]! > least ? xs[2] : -1) } });
contract(findLine, { inputs: { lines, sku: int(0, 9) }, ensures: { "none if it isn't there": (r, { lines, sku }) => lines.some((l) => l.sku === sku) || r === 0, "the first one": (r, { lines, sku }) => lines[0]?.sku !== sku || r === lines[0].n } });
contract(findTag, { inputs: { lines }, ensures: { "none or not 0": (r) => r !== 0, "the first one": (r, { lines }) => !lines[0]?.tag || r === lines[0].tag } });
contract(findMissing, { inputs: { xs: holes }, ensures: { "the second one": (r, { xs }) => r === (xs[1] === undefined ? 1 : 2) } });
contract(findIndex, { inputs: { xs, x: int(0, 9) }, ensures: { "where it is": (r, { xs, x }) => r === (xs[1] === x ? 1 : xs[2] === x ? 2 : -1) } });
contract(at, { inputs: { xs, i: int(-9, 9) }, ensures: { "from both ends": (r, { xs, i }) => r === (i < 0 ? xs[xs.length + i] : xs[i]) } });
contract(last, { inputs: { xs }, ensures: { "the last one": (r, { xs }) => r === (xs[xs.length - 1] ?? 0) } });
contract(atOdd, { inputs: { xs }, ensures: { "as whole numbers": (r, { xs }) => r === (xs[0] ?? 1) * 100 + (xs[xs.length - 1] ?? 1) * 10 + 1 } });
contract(atMissing, { inputs: { xs: holes, i: int(-4, 4) }, ensures: { "a hole or outside": (r, { xs, i }) => r === ((i < 0 ? xs[xs.length + i] : xs[i]) === undefined) } });
contract(entries, { inputs: { xs }, ensures: { "adds up": (r, { xs }) => { let n = 0; for (let i = 0; i < xs.length; i++) if (xs[i]! <= 5) n += i * 10 + xs[i]!; return r === n; } } });
contract(entriesLine, { inputs: { lines }, ensures: { "adds up": (r, { lines }) => r === (lines[1]?.n ?? 0) + 2 * (lines[2]?.n ?? 0) } });
contract(entriesIndex, { inputs: { xs }, ensures: { "adds up": (r, { xs }) => r === xs.length - 1 + xs.reduce((a, b) => a + b, 0) } });
contract(entriesLet, { inputs: { xs }, ensures: { "adds up": (r, { xs }) => r === (xs[0] ?? 0) + 2 * (xs[1] ?? 0) + 3 * (xs[2] ?? 0) } });
contract(table, { inputs: { x: int(0, 100) }, ensures: { "a step": (r, { x }) => r === (x <= 10 ? 10 : x <= 20 ? 20 : 30) } });
contract(counts, { inputs: { xs }, ensures: { "before the change": (r, { xs }) => r === xs.filter((x) => x <= 5).length + xs.filter((x) => x > 5).length * 10 } });
contract(firstOf, { inputs: { xs }, ensures: { "before the change": (r, { xs }) => r === (xs.length ? xs[0]! + 1 : 0) * 100 + (xs.length > 1 ? xs[1]! + 1 : 7) } });
