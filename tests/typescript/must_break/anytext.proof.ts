import { contract, int, texts } from "holdsup";
import {
  cutFrom, domain, escaped, filled, first, fromCode, inOrder, itself, last, loud, number, oneStep, padded, parts, point, reversed, reversedByCharacter,
  second, shortened, slug, startsAt, tidy, whole, withoutTags, words,
  notBefore, valueOf,
} from "./anytext";

const plain = texts({ max: 6, first: " ", last: "~" });
contract(itself, { inputs: { s: texts({ max: 3 }) }, ensures: { "never half a character": (r) => !(r.charCodeAt(0) >= 0xd800 && r.charCodeAt(0) < 0xe000), "a character is a unit": (r) => [...r].length === r.length, "not 3 long": (r) => r.length < 3, "nothing above U+FFFE": (r) => !r.includes("\uffff"), "no quote": (r) => !r.includes('"') } });
// It takes a character of two units apart.
contract(reversed, { inputs: { s: texts({ max: 3 }) }, ensures: { "the same characters": (r, { s }) => [...r].length === [...s].length } });
contract(reversedByCharacter, { inputs: { s: texts({ max: 3 }) }, ensures: { "the last unit first": (r, { s }) => s === "" || r[0] === s[s.length - 1] } });
contract(tidy, { inputs: { s: texts({ max: 3 }) }, ensures: { "the same": (r, { s }) => r === s, "no \\u200b": (r) => !r.startsWith("\u200b"), "\\ufeff stays": (r, { s }) => !s.startsWith("\ufeff") || r.startsWith("\ufeff"), "no space inside": (r) => !r.includes(" ") } });
contract(number, { inputs: { s: texts({ max: 3, first: " ", last: "9" }) }, ensures: { "NaN for nothing": (r, { s }) => s !== "" || Number.isNaN(r), "never -0": (r) => !Object.is(r, -0), "whole": (r) => Number.isNaN(r) || Number.isInteger(r), "a digit first": (r, { s }) => Number.isNaN(r) || s === "" || (s[0]! >= "0" && s[0]! <= "9") } });
contract(whole, { inputs: { s: texts({ max: 3 }) }, ensures: { "never -0": (r) => !Object.is(r, -0), "only digits": (r, { s }) => Number.isNaN(r) || s === String(r) } });
contract(shortened, { inputs: { s: plain, limit: int(0, 4) }, ensures: { "short enough": (r, { limit }) => r.length <= limit } });
contract(last, { inputs: { s: texts({ max: 3 }) }, ensures: { "there is one": (r) => r !== undefined, "a whole character": (r) => r === undefined || r.codePointAt(0)! < 0xd800 || r.codePointAt(0)! > 0xdfff } });
contract(parts, { inputs: { line: plain }, ensures: { "none for nothing": (r, { line }) => line !== "" || r.length === 0, "none is empty": (r) => r.every((x) => x !== "") } });
contract(words, { inputs: { line: plain }, ensures: { "none is empty": (r) => r.every((x) => x !== "") } });
contract(second, { inputs: { line: plain }, ensures: { "ok: is in it": (r, { line }) => line.includes(r) } });
contract(withoutTags, { inputs: { s: texts({ max: 6, first: "<", last: "b" }) }, ensures: { "none left": (r) => !r.includes("<b>") } });
contract(filled, { inputs: { s: texts({ max: 3, first: " ", last: "~" }), by: texts({ max: 1 }) }, ensures: { "as written": (r, { s, by }) => by === "" || !s.startsWith("%") || r.startsWith("$&") } });
contract(inOrder, { inputs: { a: texts({ max: 2, last: "\x7f" }), b: texts({ max: 2, last: "\x7f" }) }, ensures: { "as with capitals": (r, { a, b }) => r === a <= b } });
contract(cutFrom, { inputs: { s: plain, from: int(-1, 7), to: int(-1, 7) }, ensures: { "as slice": (r, { s, from, to }) => r === s.slice(from, to) } });
contract(first, { inputs: { s: texts({ max: 2 }) }, ensures: { "1 long": (r) => r.length === 1 } });
contract(oneStep, { inputs: { s: texts({ max: 3 }) }, ensures: { "as many as units": (r, { s }) => r === s.length } });
contract(point, { inputs: { s: texts({ max: 2 }) }, ensures: { "at most U+FFFF": (r) => r <= 0xffff, "as charCodeAt": (r, { s }) => s === "" || r === s.charCodeAt(0) } });
contract(padded, { inputs: { s: texts({ max: 5, first: "0", last: "9" }) }, ensures: { "4 long": (r) => r.length === 4 } });
contract(domain, { inputs: { email: texts({ max: 5, first: "@", last: "b" }) }, ensures: { "no @": (r) => !r.includes("@"), "shorter": (r, { email }) => r.length < email.length || email === "" } });
contract(escaped, { inputs: { s: texts({ max: 6, first: "'", last: "z" }) }, ensures: { "an even number": (r) => !r.endsWith("'") || r.endsWith("''") } });
contract(fromCode, { inputs: { n: int(0, 1000) }, ensures: { "a letter": (r) => r >= "A" && r <= "z", "not empty": (r) => r.trim() !== "" } });
contract(loud, { inputs: { s: texts({ max: 3, last: "\x7f" }) }, ensures: { "only capitals": (r) => r === "" || (r[0]! >= "A" && r[0]! <= "Z") } });
contract(startsAt, { inputs: { s: texts({ max: 3 }), n: int(-1, 5) }, ensures: { "n": (r, { n }) => r === Math.max(0, n) } });
contract(slug, { inputs: { s: plain }, ensures: { "no space": (r) => !r.includes(" ") } });
contract(valueOf, { inputs: { line: texts({ max: 5 }) }, ensures: { "never none": (r) => r !== "none", "always none": (r) => r === "none", "not empty": (r) => r !== "" } });
contract(notBefore, { inputs: { s: texts({ max: 2 }) }, ensures: { "from m on": (r, { s }) => !r || s[0]! >= "m" } });
