import { array, contract, int, texts } from "holdsup";
import {
  against, anyCode, anyNumber, anyReplacement, before, behind, both, compared, encoded, entries, everyAny, everyNothing, fraction, hasHalf, hasUndefined, firstOf, inHex, intoIt, keyed, loosely, noNumber, letters, longNumber, loud, loudOne, matched, maybeHex, normal, quiet,
  replacedByFunction, replacedByPattern, splitBy, splitByPattern, splitSome, tested, times, tooMany, upTo, wellFormed,
} from "./anytext";

const s = texts({ max: 3 });
const word = texts({ max: 3, first: " ", last: "~" });
// Letters that aren't ASCII are allowed here.
contract(loud, { inputs: { s }, ensures: { "as long": (r, { s }) => r.length >= s.length } });
contract(quiet, { inputs: { s: texts({ max: 2, last: "\x80" }) }, ensures: { "as long": (r, { s }) => r.length === s.length } });
contract(loudOne, { inputs: { s }, ensures: { "at most 1": (r) => r.length <= 1 } });
contract(tested, { inputs: { s: word }, ensures: { "not empty": (r, { s }) => !r || s !== "" } });
contract(matched, { inputs: { s: word }, ensures: { "has an a": (r, { s }) => r === s.includes("a") } });
contract(replacedByPattern, { inputs: { s: word }, ensures: { "no a": (r) => !r.includes("a") } });
contract(splitByPattern, { inputs: { s: word }, ensures: { "some": (r) => r > 0 } });
contract(replacedByFunction, { inputs: { s: word }, ensures: { "not shorter": (r, { s }) => r.length >= s.length } });
contract(before, { inputs: { s: word }, ensures: { "not longer": (r) => r.length <= 5 } });
contract(behind, { inputs: { s: word }, ensures: { "not longer": (r) => r.length <= 5 } });
contract(anyReplacement, { inputs: { s: word, by: word }, ensures: { "not longer": (r) => r.length <= 9 } });
contract(everyNothing, { inputs: { s: word }, ensures: { "longer": (r, { s }) => r.length === 2 * s.length + 1 } });
contract(everyAny, { inputs: { s: word, part: word }, ensures: { "not longer": (r, { s, part }) => part === "" || r.length <= s.length } });
contract(splitBy, { inputs: { s: word, by: word }, ensures: { "some": (r) => r >= 0 } });
contract(splitSome, { inputs: { s: word }, ensures: { "at most 2": (r) => r <= 2 } });
contract(anyNumber, { inputs: { s: word }, ensures: { "never": (r) => r } });
contract(longNumber, { inputs: { s: texts({ max: 20, first: "0", last: "9" }) }, ensures: { "never": (r, { s }) => r || s.endsWith("123") } });
contract(inHex, { inputs: { s: word }, ensures: { "only a": (r, { s }) => r || s.includes("a") || s.includes("A") } });
contract(maybeHex, { inputs: { s: word }, ensures: { "only 10": (r, { s }) => r || s.includes("10") } });
contract(fraction, { inputs: { s: word }, ensures: { "only with a point": (r, { s }) => r || s.includes(".") } });
contract(normal, { inputs: { s }, ensures: { "the same": (r, { s }) => r === s || s > "\x7f" } });
contract(compared, { inputs: { a: word, b: word }, ensures: { "0 for the same": (r, { a, b }) => a !== b || r === 0 } });
contract(encoded, { inputs: { s: word }, ensures: { "not shorter": (r, { s }) => r.length >= s.length } });
contract(anyCode, { inputs: { n: int(65530, 65540) }, ensures: { "1 long": (r) => r.length === 1 } });
contract(both, { inputs: { n: int(0, 99) }, ensures: { "1 long": (r) => r.length === 1 } });
contract(keyed, { inputs: { s: word }, ensures: { "at most 2": (r) => r <= 2 } });
contract(against, { inputs: { s: word }, ensures: { "either": (r) => r === true || r === false } });
contract(times, { inputs: { s: word }, ensures: { "a number": (r) => typeof r === "number" } });
contract(wellFormed, { inputs: { s }, ensures: { "for ASCII": (r, { s }) => r || s > "\x7f" } });
contract(hasHalf, { inputs: { s }, ensures: { "not empty": (r, { s }) => !r || s !== "" } });
contract(tooMany, { inputs: { s: word, n: int(-1, 3) }, ensures: { "not longer": (r) => r.length <= 9 } });
contract(entries, { inputs: { s: word }, ensures: { "a number": (r) => r >= 0 } });
contract(intoIt, { inputs: { s: word }, ensures: { "x first": (r, { s }) => s === "" || r[0] === "x" } });
contract(firstOf, { inputs: { s: word }, ensures: { "short": (r) => r.length <= 1 } });
contract(loosely, { inputs: { s: word }, ensures: { "never": (r) => !r } });
contract(noNumber, { inputs: { s: word }, ensures: { "a letter is": (r, { s }) => s !== "a" || r } });
contract(hasUndefined, { inputs: { s: word }, ensures: { "the text undefined": (r, { s }) => s !== "" || r } });
contract(upTo, { inputs: { s: word, ns: array(int(0, 3), { max: 1 }) }, ensures: { "all without it": (r, { s, ns }) => ns.length === 1 || r === s } });
contract(letters, { inputs: { arg: word }, ensures: { "some": (r) => r !== "" } });
