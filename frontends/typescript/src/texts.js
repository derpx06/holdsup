// The functions that texts need, written in VIR.
//
// A text is a list of numbers: `{"array": {"elem": "int", "max": 128}}`. Here they are UTF-16 code units, as JavaScript counts them. The functions
// only compare, copy and count these numbers, and `digits` only writes ASCII. So the same code is right for the code points of Python and the bytes
// of Go, and only what a language calls the length, or a place in the text, differs.
//
// A text that gets longer than `max` meets the capacity limit of `push`, so it is never cut off. Each round of a loop does 8 units, so
// that 16 rounds are enough for all of them. The numbers of units are small, so sums of them can't be a problem.

const op = (name, ...args) => ({ op: name, args });
const int = (i) => ({ int: String(i) });
const name = (n) => ({ var: n });
const add = (a, b) => op("int.add", a, b);
const lt = (a, b) => op("int.lt", a, b);
const le = (a, b) => op("int.le", a, b);
const not = (e) => op("bool.not", e);
const len = (xs) => ({ len: xs });
const at = (xs, i) => ({ index: i, of: xs });

/** How long a text can be before the result is only bounded. */
export const TEXT_SIZE = 128;
export const TEXT_VIR = { array: { elem: "int", max: TEXT_SIZE } };
/** Whole numbers with more digits than this are not written out. */
export const DIGITS = 16;

/** A text with these units. */
export const units = (items) => ({ array: items, elem: "int", max: TEXT_SIZE });
const codes = (s) => Array.from({ length: s.length }, (_, i) => int(s.charCodeAt(i)));
export const written = (s) => units(codes(s));

/** `a && b && ...`. Written as a tree, because the core only reads JSON up to some depth. */
const all = (es) => (es.length < 2 ? (es[0] ?? { bool: true }) : { and: [all(es.slice(0, es.length >> 1)), all(es.slice(es.length >> 1))] });
/** The text `s`, which is known, stands in `xs` from `i` on. */
const here = (xs, s, i) => ({ and: [{ and: [le(int(0), i), le(add(i, int(s.length)), len(xs))] }, all(codes(s).map((c, k) => op("int.eq", at(xs, add(i, int(k))), c)))] });
/** `xs` is the text `s`, which is known. */
export const isText = (xs, s) => ({ and: [op("int.eq", len(xs), int(s.length)), all(codes(s).map((c, k) => op("int.eq", at(xs, int(k)), c)))] });
export const startsWith = (xs, s) => here(xs, s, int(0));
export const endsWith = (xs, s) => here(xs, s, op("int.sub", len(xs), int(s.length)));

const [xs, ys, i, n] = ["xs", "ys", "i", "n"].map(name);
const out = { let: "out", type: TEXT_VIR, value: units([]) };
const push = (value) => ({ push: "out", value });
/** `for (let i = 0; i < end; i++) each(i)`, with 8 of them in each round. `each` gives statements. */
const loop = (end, each) => [
  { let: "i", type: "int", value: int(0) },
  { while: lt(i, end), body: Array.from({ length: 8 }, (_, k) => (k ? add(i, int(k)) : i)).map((i) => ({ if: lt(i, end), then: each(i), else: [] })), step: [{ set: "i", value: add(i, int(8)) }] },
];
const copy = (from) => loop(len(from), (i) => [push(at(from, i))]);
const text = (params, ...body) => ({ params, result: TEXT_VIR, body });

/** Each of these is one VIR function for all of the code that needs it. */
export const FUNCTIONS = {
  // The digits of a whole number, with a `-` in front of a negative one: `str(n)`, `strconv.Itoa(n)`.
  digits: () => {
    const m = name("m");
    const write = (count) => Array.from({ length: count }, (_, k) => {
      const rest = k === count - 1 ? m : op("int.floordiv", m, int(10n ** BigInt(count - 1 - k)));
      return add(int(48), k ? op("int.floormod", rest, int(10)) : rest);
    });
    const long = Array.from({ length: DIGITS }, (_, k) => ({ if: lt(m, int(10n ** BigInt(k + 1))), then: [{ if: lt(n, int(0)), then: [{ return: units([int(45), ...write(k + 1)]) }], else: [{ return: units(write(k + 1)) }] }], else: [] }));
    return text([["n", "int"]], { let: "m", type: "int", value: { cond: [lt(n, int(0)), op("int.neg", n), n] } }, ...long, { gap: `a whole number with more than ${DIGITS} digits is not written out yet` });
  },
  // `xs + ys`
  concat: () => text([["xs", TEXT_VIR], ["ys", TEXT_VIR]], { let: "out", type: TEXT_VIR, value: xs }, ...copy(ys), { return: name("out") }),
  // The units from `from` up to `to`, which are places in `xs`. Nothing if they are the wrong way round.
  slice: () => text([["xs", TEXT_VIR], ["from", "int"], ["to", "int"]], out, ...loop(op("int.sub", name("to"), name("from")), (i) => [push(at(xs, add(name("from"), i)))]), { return: name("out") }),
  // What `xs` needs to be `n` units long: `ys` as often as it fits, and the start of it. Nothing if `xs` is long enough, or `ys` is empty.
  filler: () => text([["xs", TEXT_VIR], ["n", "int"], ["ys", TEXT_VIR]], out, { if: op("int.eq", len(ys), int(0)), then: [{ return: name("out") }], else: [] }, ...loop(op("int.sub", n, len(xs)), (i) => [push(at(ys, op("int.floormod", i, len(ys))))]), { return: name("out") }),
  // `ys` stands in `xs` from the place `n` on.
  stands: () => ({
    params: [["xs", TEXT_VIR], ["ys", TEXT_VIR], ["n", "int"]],
    result: "bool",
    body: [{ if: { and: [le(int(0), n), le(add(n, len(ys)), len(xs))] }, then: [], else: [{ return: { bool: false } }] }, ...loop(len(ys), (i) => [{ if: op("int.eq", at(xs, add(n, i)), at(ys, i)), then: [], else: [{ return: { bool: false } }] }]), { return: { bool: true } }],
  }),
};

/** `xs + s` for a text `s` that is known. */
export const append = (s) => text([["xs", TEXT_VIR]], { let: "out", type: TEXT_VIR, value: xs }, ...codes(s).map(push), { return: name("out") });
/** The first place where the known text `s` stands in `xs`, or -1. */
export const find = (s) => ({
  params: [["xs", TEXT_VIR]],
  result: "int",
  // It can start at the end of `xs`, if it is empty.
  body: [...loop(op("int.sub", add(len(xs), int(1)), int(s.length)), (i) => [{ if: here(xs, s, i), then: [{ return: i }], else: [] }]), { return: int(-1) }],
});
