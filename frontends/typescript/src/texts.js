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

/** How many items an array built by the code can hold before the result is only bounded. */
export const CAPACITY = 32;
/** How long a text can be before the result is only bounded. */
export const TEXT_SIZE = 128;
/** What a list says to be shown as a text, wherever the engine shows it to people. */
export const UTF16 = "utf-16";
export const TEXT_VIR = { array: { elem: "int", max: TEXT_SIZE, text: UTF16 } };
const TEXTS = { array: { elem: TEXT_VIR, max: CAPACITY } };
/** Whole numbers with more digits than this are not written out. */
export const DIGITS = 16;

/** A text with these units. */
export const units = (items) => ({ array: items, elem: "int", max: TEXT_SIZE });
const codes = (s) => Array.from({ length: s.length }, (_, i) => int(s.charCodeAt(i)));
export const written = (s) => units(codes(s));

/** `a && b && ...`. Written as a tree, because the core only reads JSON up to some depth. */
const all = (es, how = "and") => (es.length < 2 ? (es[0] ?? { bool: how === "and" }) : { [how]: [all(es.slice(0, es.length >> 1), how), all(es.slice(es.length >> 1), how)] });
const same = (a, b) => op("int.eq", a, b);
const sub = (a, b) => op("int.sub", a, b);
const cond = (c, a, b) => ({ cond: [c, a, b] });
/** The unit `c` is in one of these ranges. */
const oneOf = (c, ranges) => all(ranges.map(([a, b]) => (a === b ? same(c, int(a)) : { and: [le(int(a), c), le(c, int(b))] })), "or");
/** Exactly what JavaScript calls white space or the end of a line, which is what `trim` and `Number` leave out. */
export const WHITE = [[9, 13], [32, 32], [160, 160], [5760, 5760], [8192, 8202], [8232, 8233], [8239, 8239], [8287, 8287], [12288, 12288], [65279, 65279]];
const [DIGIT, UPPER, LOWER] = [[[48, 57]], [[65, 90]], [[97, 122]]];
/** `n`, but at least 0 and at most `most`. Written like this, the core knows that too, and so how many rounds a loop has at most. */
const within = (n, most) => op("f64.to_int", op("f64.js_max", { f64: "0x0000000000000000" }, op("f64.js_min", op("int.to_f64", n), op("int.to_f64", most))));
/** The two units of a character above U+FFFF stand in `xs` at `i`. */
export const pair = (xs, i) => ({ and: [lt(add(i, int(1)), len(xs)), { and: [oneOf(at(xs, i), [[0xd800, 0xdbff]]), oneOf(at(xs, add(i, int(1))), [[0xdc00, 0xdfff]])] }] });
/** The character of `xs` that starts at `i`, as `for (const c of xs)` gives it: two units if they belong together, and any other unit by itself. */
export const character = (xs, i) => cond(pair(xs, i), units([at(xs, i), at(xs, add(i, int(1)))]), units([at(xs, i)]));
/** The text `s`, which is known, stands in `xs` from `i` on. */
const here = (xs, s, i) => ({ and: [{ and: [le(int(0), i), le(add(i, int(s.length)), len(xs))] }, all(codes(s).map((c, k) => op("int.eq", at(xs, add(i, int(k))), c)))] });
/** `xs` is the text `s`, which is known. */
export const isText = (xs, s) => ({ and: [op("int.eq", len(xs), int(s.length)), all(codes(s).map((c, k) => op("int.eq", at(xs, int(k)), c)))] });
export const startsWith = (xs, s) => here(xs, s, int(0));
export const endsWith = (xs, s) => here(xs, s, op("int.sub", len(xs), int(s.length)));
/** `xs < s` and `s < xs` for a text `s` that is known: by the first unit that differs, and otherwise the longer one is behind. */
export const below = (xs, s, i = 0) => (i === s.length ? { bool: false } : { or: [le(len(xs), int(i)), { or: [lt(at(xs, int(i)), int(s.charCodeAt(i))), { and: [same(at(xs, int(i)), int(s.charCodeAt(i))), below(xs, s, i + 1)] }] }] });
export const above = (xs, s, i = 0) => (i === s.length ? lt(int(i), len(xs)) : { and: [lt(int(i), len(xs)), { or: [lt(int(s.charCodeAt(i)), at(xs, int(i))), { and: [same(at(xs, int(i)), int(s.charCodeAt(i))), above(xs, s, i + 1)] }] }] });

const [xs, ys, i, n] = ["xs", "ys", "i", "n"].map(name);
const out = { let: "out", type: TEXT_VIR, value: units([]) };
const push = (value) => ({ push: "out", value });
/** `for (let i = 0; i < end; i++) each(i)`, with 8 of them in each round. `each` gives statements. */
const loop = (end, each) => [
  { let: "i", type: "int", value: int(0) },
  { while: lt(i, end), body: Array.from({ length: 8 }, (_, k) => (k ? add(i, int(k)) : i)).map((i) => ({ if: lt(i, end), then: each(i), else: [] })), step: [{ set: "i", value: add(i, int(8)) }] },
];
/** A loop where `step` moves `i` on by itself. It starts by looking whether there is anything left. */
const walk = (step) => [{ let: "i", type: "int", value: int(0) }, { while: lt(i, len(xs)), body: Array(8).fill(step), step: [] }];
const when = (test, ...then) => ({ if: test, then, else: [] });
const set = (to, value) => ({ set: to, value });
/** The first of these whose test holds: `[test, ...statements]`. */
const choose = ([test, ...then], ...rest) => (test.bool === true ? then : [{ if: test, then, else: rest.length ? choose(...rest) : [] }]);
/** An empty list of texts. */
const none = { let: "out", type: TEXTS, value: { array: [], elem: TEXT_VIR, max: CAPACITY } };
const NAN = { f64: "0x7ff8000000000000" };
const FORMS = "`Number` of a text is only supported for digits with a sign and a point, and this one could be written in another way, such as `1e5`, `0x1f` or `Infinity`. Check for that first, or allow fewer characters";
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
  slice: () => text([["xs", TEXT_VIR], ["from", "int"], ["to", "int"]], out, ...loop(within(sub(name("to"), name("from")), len(xs)), (i) => [push(at(xs, add(name("from"), i)))]), { return: name("out") }),
  // What `xs` needs to be `n` units long: `ys` as often as it fits, and the start of it. Nothing if `xs` is long enough, or `ys` is empty.
  filler: () => text([["xs", TEXT_VIR], ["n", "int"], ["ys", TEXT_VIR]], out, { if: op("int.eq", len(ys), int(0)), then: [{ return: name("out") }], else: [] }, ...loop(within(sub(n, len(xs)), int(TEXT_SIZE + 1)), (i) => [push(at(ys, op("int.floormod", i, len(ys))))]), { return: name("out") }),
  // `ys` stands in `xs` from the place `n` on.
  stands: () => ({
    params: [["xs", TEXT_VIR], ["ys", TEXT_VIR], ["n", "int"]],
    result: "bool",
    body: [{ if: { and: [le(int(0), n), le(add(n, len(ys)), len(xs))] }, then: [], else: [{ return: { bool: false } }] }, ...loop(len(ys), (i) => [{ if: op("int.eq", at(xs, add(n, i)), at(ys, i)), then: [], else: [{ return: { bool: false } }] }]), { return: { bool: true } }],
  }),
  // `xs < ys`, by the units.
  before: () => ({
    params: [["xs", TEXT_VIR], ["ys", TEXT_VIR]],
    result: "bool",
    body: [...loop(cond(lt(len(xs), len(ys)), len(xs), len(ys)), (i) => [when(lt(at(xs, i), at(ys, i)), { return: { bool: true } }), when(lt(at(ys, i), at(xs, i)), { return: { bool: false } })]), { return: lt(len(xs), len(ys)) }],
  }),
  // `[...xs]`. A unit that belongs to the one before it was in that character already. Going on by one each time keeps `i` a known number.
  characters: () => {
    const second = (i) => ({ and: [lt(int(0), i), pair(xs, sub(i, int(1)))] });
    return { params: [["xs", TEXT_VIR]], result: TEXTS, body: [none, ...loop(len(xs), (i) => [when(not(second(i)), { push: "out", value: character(xs, i) })]), { return: name("out") }] };
  },
  // `Number(xs)`, as long as it is certain what that is. `state` is 0 before the number, 1 behind its sign, 2 behind a digit, 3 behind a point without a digit
  // before it, 4 behind any other point or a digit after one, and 5 in the white space at the end. The number is `total / scale`.
  number: () => {
    const [state, total, scale, point, minus] = ["state", "total", "scale", "point", "minus"].map(name);
    const is = (...all) => oneOf(state, all.map((s) => [s, s]));
    const nan = { return: NAN };
    const step = (c) => {
      const digit = [
        when(is(5), nan),
        when(point, set("scale", op("int.mul", scale, int(10)))),
        set("total", add(op("int.mul", total, int(10)), sub(c, int(48)))),
        // Both are exact numbers up to here, and so one division of them is rounded as JavaScript rounds the whole.
        when({ or: [lt(int(2 ** 53), total), lt(int(10n ** 22n), scale)] }, { gap: "`Number` of a text with this many digits is not supported yet" }),
        set("state", cond(is(0, 1, 2), int(2), int(4))),
      ];
      const other = choose(
        [oneOf(c, WHITE), when(is(1, 3), nan), when(is(2, 4), set("state", int(5)))],
        [oneOf(c, [[43, 43], [45, 45]]), when(not(is(0)), nan), set("minus", same(c, int(45))), set("state", int(1))],
        [same(c, int(46)), when(is(3, 4, 5), nan), set("point", { bool: true }), set("state", cond(is(2), int(4), int(3)))],
        // `1e5`, `0x1f`, `0b1`, `0o7` and `Infinity`
        [{ and: [is(2, 4), oneOf(c, [[69, 69], [101, 101]])] }, { gap: FORMS }],
        [{ and: [{ and: [is(2), same(total, int(0))] }, oneOf(c, [[66, 66], [79, 79], [88, 88], [98, 98], [111, 111], [120, 120]])] }, { gap: FORMS }],
        [{ and: [is(0, 1), same(c, int(73))] }, { gap: FORMS }],
        [{ bool: true }, nan],
      );
      return [{ if: oneOf(c, DIGIT), then: digit, else: other }];
    };
    const start = [["state", "int", int(0)], ["total", "int", int(0)], ["scale", "int", int(1)], ["point", "bool", { bool: false }], ["minus", "bool", { bool: false }]].map(([n, type, value]) => ({ let: n, type, value }));
    const value = cond(point, op("f64.div", op("int.to_f64", total), op("int.to_f64", scale)), op("int.to_f64", total));
    return { params: [["xs", TEXT_VIR]], result: "f64", body: [...start, ...loop(len(xs), (i) => step(at(xs, i))), when(is(1, 3), nan), { return: cond(minus, op("f64.neg", value), value) }] };
  },
};

/** `xs + s` for a text `s` that is known. */
export const append = (s) => text([["xs", TEXT_VIR]], { let: "out", type: TEXT_VIR, value: xs }, ...codes(s).map(push), { return: name("out") });
/** The first place from `n` on where `s` stands in `xs`, or -1. `s` is known, or else it is `ys`. With `last`, it is the last place of all. */
export const find = (s, last) => (call) => {
  const found = (p) => (s === undefined ? call("stands", xs, ys, p) : here(xs, s, p));
  // It can start at the end of `xs`, if it is empty.
  const places = sub(add(len(xs), int(1)), s === undefined ? len(ys) : int(s.length));
  const body = last
    ? [{ let: "place", type: "int", value: int(-1) }, ...loop(places, (i) => [when(found(i), set("place", i))]), { return: name("place") }]
    : [...loop(sub(places, n), (i) => [when(found(add(n, i)), { return: add(n, i) })]), { return: int(-1) }];
  return { params: [["xs", TEXT_VIR], ...(s === undefined ? [["ys", TEXT_VIR]] : []), ...(last ? [] : [["n", "int"]])], result: "int", body };
};
/** `xs` with `t` in place of each `s`, which isn't empty. One of them that isn't known is `ys` or `new`. */
export const replaceAll = (s, t) => (call) => {
  const put = t === undefined ? [set("out", call("concat", name("out"), name("new")))] : codes(t).map(push);
  const found = s === undefined ? call("stands", xs, ys, i) : here(xs, s, i);
  const step = when(lt(i, len(xs)), { if: found, then: [...put, set("i", add(i, s === undefined ? len(ys) : int(s.length)))], else: [push(at(xs, i)), set("i", add(i, int(1)))] });
  const each = s?.length === 1 ? loop(len(xs), (i) => [{ if: here(xs, s, i), then: put, else: [push(at(xs, i))] }]) : walk(step);
  return text([["xs", TEXT_VIR], ...(s === undefined ? [["ys", TEXT_VIR]] : []), ...(t === undefined ? [["new", TEXT_VIR]] : [])], out, ...each, { return: name("out") });
};
/** `xs.split(s)` for a text `s` that is known. */
export const split = (s) => () => {
  const word = name("word");
  const cut = [{ push: "out", value: word }, set("word", units([]))];
  const keep = (i) => ({ push: "word", value: at(xs, i) });
  const single = s.length === 1 && loop(len(xs), (i) => [{ if: here(xs, s, i), then: cut, else: [keep(i)] }]);
  const step = when(lt(i, len(xs)), { if: here(xs, s, i), then: [...cut, set("i", add(i, int(s.length)))], else: [keep(i), set("i", add(i, int(1)))] });
  const body = s === "" ? loop(len(xs), (i) => [{ push: "out", value: units([at(xs, i)]) }]) : [{ let: "word", type: TEXT_VIR, value: units([]) }, ...(single || walk(step)), { push: "out", value: word }];
  return { params: [["xs", TEXT_VIR]], result: TEXTS, body: [none, ...body, { return: name("out") }] };
};
/** `trim`, `trimStart` or `trimEnd`. `low` is the first unit that stays, and `high` the place behind the last one. */
export const trim = (method) => (call) => {
  const [low, high] = [name("low"), name("high")];
  const stays = (i) => [...(method === "trimEnd" ? [] : [when(lt(i, low), set("low", i))]), ...(method === "trimStart" ? [] : [set("high", add(i, int(1)))])];
  const start = [{ let: "low", type: "int", value: method === "trimEnd" ? int(0) : len(xs) }, { let: "high", type: "int", value: method === "trimStart" ? len(xs) : int(0) }];
  return text([["xs", TEXT_VIR]], ...start, ...loop(len(xs), (i) => [when(not(oneOf(at(xs, i), WHITE)), ...stays(i))]), { return: cond(lt(low, high), call("slice", xs, low, high), units([])) });
};
/** `toUpperCase` or `toLowerCase`, for ASCII. */
export const inCase = (method) => () => {
  const [from, by] = method === "toUpperCase" ? [LOWER, -32] : [UPPER, 32];
  const why = `\`.${method}()\` is only supported for ASCII texts, because the other letters depend on the version of Unicode. If the range is \`texts({ max: 20 })\`, add \`last: "\\x7f"\``;
  const each = (i) => [when(lt(int(127), at(xs, i)), { gap: why }), when(oneOf(at(xs, i), from), { set_index: "out", index: i, value: add(at(xs, i), int(by)) })];
  return text([["xs", TEXT_VIR]], { let: "out", type: TEXT_VIR, value: xs }, ...loop(len(xs), each), { return: name("out") });
};
/** `parseInt(xs, 10)`, or without the 10 if `free`. `state` is 0 before the number, 1 behind its sign and 2 behind a digit. */
export const parseWhole = (free) => () => {
  const [state, total, minus] = ["state", "total", "minus"].map(name);
  const done = { return: cond(minus, op("f64.neg", op("int.to_f64", total)), op("int.to_f64", total)) };
  const nan = { return: NAN };
  const digit = (c) => [
    set("total", add(op("int.mul", total, int(10)), sub(c, int(48)))),
    when(lt(int(2 ** 53), total), { gap: "`parseInt` of a text with this many digits is not supported yet" }),
    set("state", int(2)),
  ];
  const other = (c) => choose(
    ...(free ? [[{ and: [{ and: [same(state, int(2)), same(total, int(0))] }, oneOf(c, [[88, 88], [120, 120]])] }, { gap: "`parseInt` of a text such as `0x1f` is not supported yet. Write `parseInt(s, 10)`" }]] : []),
    [same(state, int(2)), done],
    [same(state, int(1)), nan],
    [oneOf(c, WHITE)],
    [oneOf(c, [[43, 43], [45, 45]]), set("minus", same(c, int(45))), set("state", int(1))],
    [{ bool: true }, nan],
  );
  const start = [["state", "int", int(0)], ["total", "int", int(0)], ["minus", "bool", { bool: false }]].map(([n, type, value]) => ({ let: n, type, value }));
  return { params: [["xs", TEXT_VIR]], result: "f64", body: [...start, ...loop(len(xs), (i) => [{ if: oneOf(at(xs, i), DIGIT), then: digit(at(xs, i)), else: other(at(xs, i)) }]), when(same(state, int(2)), done), nan] };
};
