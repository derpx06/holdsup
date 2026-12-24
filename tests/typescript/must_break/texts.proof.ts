import { array, bigint, contract, int, object, oneOf, optional } from "holdsup";
import {
  badge, big, clock, cut, ends, filled, filledBehind, firstTexts, fixed, has, item, known, letter, lines, long, minus, missing, named, noText, often, own,
  percent, place, rest, sameTexts, share, square, together, untyped, without, word,
} from "./texts";

const n = int(0, 1_000_000);
const xs = array(int(0, 99), { max: 3 });
contract(percent, { inputs: { n }, ensures: { "never 765432%": (r) => r !== "765432%", "at most 7 long": (r) => r.length <= 7, "ok: at most 8": (r) => r.length <= 8 } });
contract(clock, { inputs: { seconds: int(0, 5999) }, ensures: { "at least 4 long": (r) => r.length >= 4, "ok: has a colon": (r) => r.includes(":") } });
contract(share, { inputs: { part: int(0, 1000), all: int(0, 1000) }, requires: { "a part": ({ part, all }) => part <= all }, ensures: { "100% only for all": (r, { part, all }) => r !== "100%" || part === all, "ok: ends with %": (r) => r.endsWith("%") } });
contract(badge, { inputs: { count: n }, ensures: { "never many": (r) => r !== "many", "ok: many for more": (r, { count }) => (r === "many") === count > 765_432 } });
contract(known, { inputs: { kind: oneOf("low", "7"), n }, ensures: { "always false": (r) => !r, "ok: 7": (r, { kind, n }) => r === (kind === "7" && n === 7) } });
contract(sameTexts, { inputs: { a: int(1, 999), b: int(1, 999) }, ensures: { "only for equal numbers": (r, { a, b }) => !r || a === b, "ok: for equal ones": (r, { a, b }) => r || a !== b } });
contract(cut, { inputs: { n: int(0, 9_999), from: int(-5, 5) }, ensures: { "never empty": (r) => r !== "", "ok: not longer": (r, { n }) => r.length <= String(n).length } });
contract(filled, { inputs: { n }, ensures: { "always starts with a": (r) => r.startsWith("a"), "never aba": (r) => !r.startsWith("abab765"), "ok: 7 long": (r) => r.length === 7 } });
contract(often, { inputs: { n }, ensures: { "at most 6 long": (r) => r.length <= 6, "never empty": (r) => r !== "", "ok: an even length": (r) => r.length % 2 === 0 } });
contract(untyped, { inputs: { n }, ensures: { "at most 5 long": (r) => r.length <= 5, "never large": (r) => r !== "large", "ok: never empty": (r) => r !== "" } });
contract(filledBehind, { inputs: { n }, ensures: { "6 long": (r) => r.length === 6, "ok: 6 or 7": (r) => r.length === 6 || r.length === 7 } });
contract(noText, { inputs: { n }, ensures: { "4 long": (r) => r.length >= 4, "ok: the number": (r, { n }) => r === String(n) } });
contract(letter, { inputs: { n: int(10_000, 99_999), i: int(-1, 5) }, ensures: { "always one": (r) => r.length === 1, "ok: at most one": (r) => r.length <= 1 } });
contract(item, { inputs: { n: int(10_000, 99_999), i: int(-1, 5) }, ensures: { "always there": (r) => r !== undefined, "ok: not empty": (r) => r !== "" } });
contract(has, { inputs: { n }, ensures: { "never": (r) => !r, "ok: for 17654": (r, { n }) => n !== 17_654 || r } });
contract(place, { inputs: { n }, ensures: { "never at 4": (r) => r !== 4, "ok: -1 to 5": (r) => r >= -1 && r <= 5 } });
contract(ends, { inputs: { n: int(0, 99_999) }, ensures: { "never": (r) => !r, "ok: by its last digits": (r, { n }) => r === (n % 10_000 === 4321) } });
contract(minus, { inputs: { n: int(-1_000_000, 1_000_000) }, ensures: { "at most 7 long": (r) => r.length <= 7, "ok: at most 8": (r) => r.length <= 8 } });
contract(word, { inputs: { kind: oneOf("Ab", "cD", "ef") }, ensures: { "never EF": (r) => r !== "EF", "ok: one of three": (r) => r === "AB" || r === "CD" || r === "EF" } });
contract(together, { inputs: { n: int(0, 99) }, ensures: { "even length": (r) => r.length % 2 === 0, "ok: at most 5": (r) => r.length <= 5 } });
contract(lines, { inputs: { xs }, ensures: { "never empty": (r) => r !== "", "never 1, 2, 3": (r) => r !== "1, 2, 3", "ok: at most 10": (r) => r.length <= 10 } });
contract(missing, { inputs: { n: optional(int(0, 9)) }, ensures: { "one long": (r) => r.length === 1, "ok: undefined": (r, { n }) => (r === "undefined") === (n === undefined) } });
contract(fixed, { inputs: { n }, ensures: { "never 765432.0": (r) => r !== "765432.0", "ok: ends with .0": (r) => r.endsWith(".0") } });
contract(big, { inputs: { n: bigint(0n, 9_999_999_999n) }, ensures: { "never 7654321": (r) => r !== "7654321", "ok: at most 10": (r) => r.length <= 10 } });
contract(long, { inputs: { n: int(0, 9) }, ensures: { "at most 17": (r) => r.length <= 17, "ok: two each": (r, { n }) => r.length === 2 * n } });
contract(firstTexts, { inputs: { n }, ensures: { "never 765": ([a]) => a !== "765", "ok: then a": ([, a]) => a === "a" } });
contract(named, { inputs: { n }, ensures: { "never #765": (r) => r.id !== "#765", "ok: #n": (r) => r.id === `#${r.n}` } });
contract(square, { inputs: { n }, ensures: { "never 585888": (r) => r !== 765 * 765, "ok: n * n": (r, { n }) => r === n * n } });
contract(rest, { inputs: { list: xs }, ensures: { "one less": (r, { list }) => r === list.length - 1, "ok: never below 0": (r) => r >= 0 } });
contract(own, { inputs: { list: xs }, ensures: { "the same": (r, { list }) => r.every((x, i) => x === list[i]), "ok: as long": (r, { list }) => r.length === list.length } });
contract(without, { inputs: { all: object({ a: n, b: n }) }, ensures: { "never 765": (r) => r.b !== 765, "ok: b": (r, { all }) => r.b === all.b } });
