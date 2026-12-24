import { array, bigint, boolean, contract, int, nullable, number, object, oneOf, optional } from "holdsup";
import {
  allButFirst, badge, big, built, capital, chosen, clock, compared, copyOf, cut, duration, filled, fixed, isoDate, letters, longest, masked, noFiller,
  notHalf, percent, places, plural, price, slug, square, squared, stars, sum, wide, without, words, zero,
} from "./texts";

const n = int(-1000, 1000);
contract(percent, {
  inputs: { n },
  ensures: { "ends with %": (r) => r.endsWith("%"), "at most 6 long": (r) => r.length <= 6, "starts with the number": (r, { n }) => r.startsWith(String(n)), "only 42 gives 42%": (r, { n }) => (r === "42%") === (n === 42) },
});
contract(clock, { inputs: { seconds: int(0, 5999) }, ensures: { "5 long": (r) => r.length === 5, "a colon in the middle": (r) => r[2] === ":" && r.charAt(2) === ":" && r.indexOf(":") === 2 } });
contract(isoDate, { inputs: { y: int(1, 9999), m: int(1, 12), d: int(1, 31) }, ensures: { "10 long": (r) => r.length === 10, "dashes": (r) => r[4] === "-" && r[7] === "-" } });
contract(plural, {
  inputs: { count: int(0, 1000), one: oneOf("item", "box"), many: optional(oneOf("items", "boxes")) },
  ensures: { "one item": (r, { count, one, many }) => count !== 1 || r === `1 ${one}`, "with an s": (r, { count, many }) => count === 1 || many !== undefined || r.endsWith("s") },
});
contract(badge, { inputs: { count: int(0, 1_000_000) }, ensures: { "at most 4 long": (r) => r.length <= 4, "none for 0": (r, { count }) => (r === "none") === (count === 0) } });
contract(slug, { inputs: { kind: oneOf("Blog Post", " News"), id: int(1, 999) }, ensures: { "no space": (r) => !r.includes(" "), "the id": (r, { id }) => r.endsWith(`-${id}`), "the kind": (r) => r.startsWith("news-") || r.startsWith("blog-post-") } });
contract(capital, { inputs: { word: oneOf("red", "green") }, ensures: { "Red or Green": (r, { word }) => r === (word === "red" ? "Red" : "Green") } });
contract(duration, { inputs: { seconds: int(0, 3599) }, ensures: { "never empty": (r) => r !== "" && !!r, "minutes": (r, { seconds }) => r.includes("m") === seconds >= 60, "no 0s": (r, { seconds }) => seconds === 0 || !r.endsWith(" 0s") } });
contract(built, { inputs: { n: int(0, 12) }, ensures: { "as long as its digits": (r, { n }) => r.length === n + Math.max(0, n - 10), "starts with 012": (r, { n }) => n !== 3 || r === "012" } });
contract(price, { inputs: { cents: int(-10_000, 10_000) }, ensures: { "two digits": (r) => r.charAt(r.length - 3) === ".", "a sign": (r, { cents }) => r.startsWith("-") === cents < 0, "never -0.00": (r) => r !== "-0.00" } });
contract(words, { inputs: { n: optional(int(0, 9)), ok: nullable(boolean()) }, ensures: { "names what is missing": (r, { n, ok }) => (n !== undefined || r.startsWith("undefined ")) && (ok !== null || r.endsWith(" null")), "true or false": (r, { ok }) => ok === null || r.endsWith(ok ? " true" : " false") } });
contract(fixed, { inputs: { n: int(-9, 9) }, ensures: { "two zeros": (r) => r.endsWith(".00"), "no -0": (r) => r !== "-0.00", "at most 5 long": (r) => r.length <= 5 } });
contract(big, { inputs: { n: bigint(-9_999_999_999_999_999n, 9_999_999_999_999_999n) }, ensures: { "at most 17 long": (r) => r.length <= 17, "a sign": (r, { n }) => r.startsWith("-") === n < 0n } });
contract(filled, { inputs: { n: int(0, 99), length: int(-2, 9) }, ensures: { "as long as it should be": (r, { n, length }) => r.length === Math.max(length, n < 10 ? 1 : 2), "a first": (r, { n, length }) => n < 10 || length < 4 || r.startsWith(`${n}ab`) } });
contract(noFiller, { inputs: { n: int(0, 99) }, ensures: { "changes nothing": (r, { n }) => r === `${n}${n}${n}` } });
contract(cut, { inputs: { n: int(10, 99), from: int(-7, 7), to: int(-7, 7) }, ensures: { "from the end": (r, { from, to }) => from !== -2 || to !== 5 || r === "bc", "nothing": (r, { from, to }) => r === "" || (from < 5 && to !== 0) } });
contract(places, { inputs: { n: int(0, 999) }, ensures: { "where they are": ([b, a, none, no], { n }) => b === String(n).length + 1 && a === 0 && none === 0 && no === -1 } });
contract(letters, { inputs: { n: int(10, 99), i: int(-1, 4) }, ensures: { "undefined or empty": ([a, b], { i }) => (a === undefined) === (i < 0 || i > 2) && (b === "") === (a === undefined), "x last": ([a], { i }) => i !== 2 || a === "x" } });
contract(compared, { inputs: { n: int(0, 99), kind: oneOf("7", "8", "none") }, ensures: { "the same digits": (r, { n, kind }) => r === (kind === "7" ? n === 7 : kind === "8" && n === 8) } });
contract(chosen, { inputs: { n }, ensures: { "by its digits": (r, { n }) => r === (n === 7 ? 1 : n === 8 ? 2 : 0) } });
contract(longest, { inputs: { n }, ensures: { "120 long": (r) => r.length === 120 } });
contract(notHalf, { inputs: { n: int(0, 9) }, ensures: { "2 long": (r) => r.length === 2, "é": (r) => r.startsWith("é") } });
contract(square, { inputs: { n: int(-94_906_265, 94_906_265) }, ensures: { "n * n": (r, { n }) => Object.is(r, n * n) } });
contract(squared, { inputs: { n }, ensures: { "twice n * n": (r, { n }) => r === 2 * n * n } });

const xs = array(int(0, 9), { max: 4 });
contract(copyOf, { inputs: { list: xs }, ensures: { "one more": (r, { list }) => r.length === list.length + 1 && list.every((x, i) => x === r[i]) } });
contract(allButFirst, { inputs: { list: xs }, ensures: { "one less": (r, { list }) => r.length === Math.max(0, list.length - 1), "the last one stays": (r, { list }) => list.length < 2 || r.at(-1) === list.at(-1) } });
contract(without, { inputs: { all: object({ a: int(0, 9), b: int(0, 9), c: optional(int(0, 9)) }) }, ensures: { "without a": (r, { all }) => !("a" in r) && r.b === all.b && r.c === all.c } });
contract(sum, { inputs: { both: object({ a: int(0, 9), b: int(0, 9) }) }, ensures: { "a + b": (r, { both }) => r === both.a + both.b } });
contract(stars, { inputs: { n: int(0, 9), by: oneOf("*", "ab", "") }, ensures: { "as often": (r, { n, by }) => r.length === n * by.length + 2, "the last ones": (r, { n, by }) => by !== "ab" || n !== 3 || r === "ababab33" } });
contract(masked, { inputs: { n: int(100, 9_999) }, ensures: { "as long": (r, { n }) => r.length === String(n).length, "a star first": (r) => r.startsWith("*"), "two digits last": (r) => !r.endsWith("*") && r[r.length - 2] !== "*" } });
contract(wide, { inputs: { n: int(-999, 999), digits: optional(int(0, 5)) }, ensures: { "wide enough": (r, { digits }) => r.length >= (digits ?? 2), "a sign": (r, { n }) => r.startsWith("-") === n < 0 } });
contract(zero, { inputs: { n: number(-0.5, 0.25) }, ensures: { "0 without a sign": ([a, b]) => a === "0" && b === "0.0", "the empty text is everywhere": ([, , c]) => c } });
