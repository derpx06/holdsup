import { array, contract, int, object, oneOf, optional, texts } from "holdsup";
import {
  amount, capitalize, codes, cutBoth, doubled, everyA, extension, from, isHexColor, isUserName, itself, kindOf, label, last, letters, maskCard, minutes, notAfter,
  oneCharacter, order, places, rejoined, size, toNumber, trimmed, truncate, twice, whole, without,
  hideEmail, valueOf, lineEnd, sides, otherSpaces, upperOfDigits, beforeFive, taken, backToNumber, sevens, spreadLetters, firstWithoutNumber,
} from "./anytext";

const some = texts({ max: 6, first: " ", last: "~" });
const digit = (c: string) => c >= "0" && c <= "9";
contract(itself, { inputs: { s: texts({ max: 20 }) }, ensures: { "the same": (r, { s }) => r === s && r.length === s.length && r <= s && r >= s } });
// A character of two units is one step of a loop, and a half of one by itself is another.
contract(size, { inputs: { s: texts({ max: 5 }) }, ensures: { "not more characters than units": ([units, characters]) => characters <= units && units <= 2 * characters, "none for none": ([units, characters], { s }) => (units === 0) === (s === "") && (characters === 0) === (s === "") } });
contract(isUserName, {
  inputs: { s: texts({ max: 20 }) },
  ensures: { "long enough": (r, { s }) => !r || (s.length >= 3 && s.length <= 16), "no space": (r, { s }) => !r || !s.includes(" "), "no capital": (r, { s }) => !r || !(s[0]! >= "A" && s[0]! <= "Z") },
});
contract(maskCard, { inputs: { card: texts({ max: 19, first: "0", last: "9" }) }, ensures: { "as long": (r, { card }) => r.length === card.length, "the last four": (r, { card }) => r.endsWith(card.slice(-4)), "the rest is hidden": (r, { card }) => card.length < 5 || r[0] === "*" } });
contract(extension, { inputs: { file: texts({ max: 12 }) }, ensures: { "no point": (r) => !r.includes("."), "is the end": (r, { file }) => file.endsWith(r) } });
contract(minutes, { inputs: { time: texts({ max: 5, first: "0", last: ":" }) }, ensures: { "in a day": (r) => r >= -1 && r < 1440, "12:30": (r, { time }) => time !== "12:30" || r === 750 } });
contract(truncate, { inputs: { s: texts({ max: 20 }), max: int(1, 20) }, ensures: { "short enough": (r, { max }) => r.length <= max, "the same if it fits": (r, { s, max }) => s.length > max || r === s } });
contract(isHexColor, { inputs: { s: texts({ max: 9 }) }, ensures: { "7 long with a #": (r, { s }) => !r || (s.length === 7 && s.startsWith("#")) } });
contract(capitalize, { inputs: { s: texts({ max: 12, last: "\x7f" }) }, ensures: { "as long": (r, { s }) => r.length === s.length, "the rest stays": (r, { s }) => r.slice(1) === s.slice(1) } });
contract(rejoined, { inputs: { s: some }, ensures: { "the same": (r, { s }) => r === s } });
contract(letters, { inputs: { s: texts({ max: 6 }) }, ensures: { "one for each unit": (r, { s }) => r.length === s.length && r.every((c) => c.length === 1), "together it": (r, { s }) => r.join("") === s } });
contract(cutBoth, { inputs: { s: some, a: int(-2, 8), b: int(-2, 8) }, ensures: { "either way": ([x, y]) => x === y, "NaN and below are 0": ([x], { s, a, b }) => a > 0 || b < 6 || x === s } });
contract(order, { inputs: { a: texts({ max: 4 }), b: texts({ max: 4 }) }, ensures: { "0 for the same": (r, { a, b }) => (r === 0) === (a === b), "turned around": (r, { a, b }) => (r < 0) === b > a, "the empty one is first": (r, { a, b }) => a !== "" || b === "" || r === -1 } });
contract(notAfter, { inputs: { s: texts({ max: 4 }) }, ensures: { "always": (r) => r } });
contract(trimmed, {
  inputs: { s: texts({ max: 4 }) },
  ensures: {
    "no space around": ([r]) => r === "" || (!" \t\n\u00a0\ufeff\u2028\u3000\u200a".includes(r[0]!) && !" \t\n\u00a0\ufeff\u2028\u3000\u200a".includes(r.at(-1)!)),
    "in two steps": ([r, start, end], { s }) => start.trimEnd() === r && s.endsWith(start) && s.startsWith(end),
    "\\u200b and \\x85 stay": ([r], { s }) => !(s.startsWith("\u200b") || s.startsWith("\x85") || s.startsWith("\x1c")) || r[0] === s[0],
  },
});
contract(oneCharacter, { inputs: { code: int(0, 65535) }, ensures: { "has that code": (r, { code }) => r.length === 1 && r.charCodeAt(0) === code } });
contract(codes, { inputs: { s: texts({ max: 2, min: 1 }) }, ensures: { "a unit, and a character": ([unit, point], { s }) => unit <= 0xffff && (point === unit || (point! > 0xffff && point! <= 0x10ffff && s.length === 2)) } });
contract(twice, { inputs: { s: texts({ max: 3, first: "a", last: "c" }) }, ensures: { "aa and $": (r, { s }) => (s !== "ab" || r === "aa$") && (s !== "cb" || r === "c$") } });
contract(everyA, { inputs: { s: texts({ max: 6 }) }, ensures: { "no a": (r) => !r.includes("a"), "not shorter": (r, { s }) => r.length >= s.length && r.length <= 2 * s.length } });
contract(without, { inputs: { s: some, part: texts({ max: 2, first: " ", last: "~" }) }, ensures: { "shorter by it": (r, { s, part }) => r.length === (s.includes(part) ? s.length - part.length : s.length) } });
contract(places, { inputs: { s: some, part: texts({ max: 2, first: " ", last: "~" }) }, ensures: { "first and last": ([first, last, has], { s, part }) => first <= last && has === first >= 0 && (!has || s.slice(last, last + part.length) === part), "an empty one": ([first, last], { s, part }) => part !== "" || (first === 0 && last === s.length) } });
contract(from, { inputs: { s: some, n: int(-2, 8) }, ensures: { "not before": ([at], { n }) => at === -1 || at >= n, "if it is there": ([at, starts], { n }) => !starts || at === Math.max(n, 0) } });
contract(toNumber, { inputs: { s: texts({ max: 4, first: "+", last: ":" }) }, ensures: { "digits": (r, { s }) => s === "" || ![...s].every(digit) || (r >= 0 && r < 10_000 && Number.isInteger(r)), "nothing is 0": (r, { s }) => s !== "" || Object.is(r, 0), "-0": (r, { s }) => s !== "-0" || Object.is(r, -0), "no number": (r, { s }) => !s.includes(":") || Number.isNaN(r), "-5": (r, { s }) => s !== "-.5" || r === -0.5 } });
contract(amount, { inputs: { s: oneOf("0.1", "12.50", " 7 ", "1e3", "x") }, ensures: { "as JavaScript": (r, { s }) => Object.is(r, s === "0.1" ? 0.1 : s === "12.50" ? 12.5 : s === " 7 " ? 7 : s === "1e3" ? 1000 : NaN) } });
contract(whole, { inputs: { s: texts({ max: 4 }) }, ensures: { "whole or NaN": (r) => Number.isNaN(r) || (Number.isInteger(r) && r > -1000 && r < 10_000), "takes the start": (r, { s }) => s !== "12px" || r === 12, "none for a letter": (r, { s }) => !s.startsWith("a") || Number.isNaN(r) } });
contract(last, { inputs: { s: texts({ max: 5 }) }, ensures: { "one text": ([a, b, none]) => a === b && none === "", "missing": ([a], { s }) => (a === undefined) === (s === "") } });
contract(label, {
  inputs: { user: object({ name: texts({ max: 5, min: 1 }), tags: array(texts({ max: 3 }), { max: 2 }), nick: optional(texts({ max: 3 })) }) },
  ensures: { "the name first": (r, { user }) => r.startsWith(user.nick ?? user.name), "without tags": (r, { user }) => user.tags.length > 0 || r === (user.nick ?? user.name), "ends with )": (r, { user }) => user.tags.length === 0 || r.endsWith(")") },
});
contract(kindOf, { inputs: { s: texts({ max: 4, last: "\x7f" }) }, ensures: { "any case": (r, { s }) => s !== "YeS" || r === "yes", "no other": (r, { s }) => r === "other" || s.length <= 3 } });
contract(doubled, { inputs: { s: texts({ max: 4 }) }, ensures: { "twice as long": (r, { s }) => r.length === 2 * s.length } });
contract(hideEmail, { inputs: { email: texts({ max: 5, first: " ", last: "~" }) }, ensures: { "hidden": (r) => r.includes("***"), "one @ at most": (r) => r.indexOf("@") === r.lastIndexOf("@") } });
contract(valueOf, { inputs: { line: texts({ max: 5 }) }, ensures: { "none without =": (r, { line }) => line.includes("=") || r === "none", "no =": (r) => !r.includes("=") } });
contract(lineEnd, { inputs: { s: texts({ max: 2 }) }, ensures: { "white space": (r) => r.trim() === "" } });
contract(sides, { inputs: { s: texts({ max: 2 }), t: texts({ max: 2 }) }, ensures: { "one of them": ([before, not], { s }) => (s === "" ? !before && !not : before !== not) } });
const digits = int(0, 1_000_000);
contract(otherSpaces, { inputs: { x: digits }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(upperOfDigits, { inputs: { x: digits }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(beforeFive, { inputs: { x: digits }, ensures: { "a boolean": (r) => r === true || r === false } });
contract(taken, { inputs: { x: digits }, ensures: { "two": (r) => r === 2 } });
contract(backToNumber, { inputs: { x: int(0, 9999) }, ensures: { "twice": (r, { x }) => r === 2 * x } });
contract(sevens, { inputs: { x: digits }, ensures: { "at most 7": (r) => r <= 7 } });
contract(spreadLetters, { inputs: { x: digits }, ensures: { "at most 7": (r) => r <= 7 } });
contract(firstWithoutNumber, { inputs: { s: texts({ max: 9 }) }, ensures: { "the first": (r, { s }) => r === s.slice(0, 1) } });
