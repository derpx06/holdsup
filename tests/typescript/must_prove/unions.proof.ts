import { array, boolean, contract, int, nullable, object, oneOf, optional, union } from "holdsup";
import { across, bit, made, odd, written, divide, flag, left, leftToo, level, mixed, nested, orZero, over, run, shape, shut, sizeOf, step, taken, total, untyped, way } from "./unions";
const n = int(0, 100);
const state = union(object({ s: oneOf("idle") }), object({ s: oneOf("busy"), left: n }), object({ s: oneOf("done"), ok: boolean() }));
const event = union(object({ type: oneOf("start"), work: n }), object({ type: oneOf("tick") }), object({ type: oneOf("stop"), force: boolean() }));
contract(step, {
  inputs: { state, event },
  ensures: {
    "force always stops": (r, { event }) => !(event.type === "stop" && event.force) || r.s === "idle",
    "a tick leaves less": (r, { state, event }) => event.type !== "tick" || state.s !== "busy" || r.s === "done" || (r.s === "busy" && r.left === state.left - 1),
    "idle stays idle without a start": (r, { state, event }) => state.s !== "idle" || event.type === "start" || r.s === "idle",
    "done has no count": (r) => r.s !== "done" || !("left" in r),
  },
});
contract(left, { inputs: { state }, ensures: { "not negative": (r) => r >= 0, "is the count": (r, { state }) => state.s !== "busy" || r === state.left } });
contract(leftToo, { inputs: { state }, ensures: { "is the same": (r, { state }) => r === left(state) } });
contract(divide, { inputs: { a: n, b: n }, ensures: { "says why": (r, { b }) => r.ok || (r.error === "zero") === (b === 0), "at least one": (r) => !r.ok || r.value >= 1 } });
contract(orZero, {
  inputs: { r: union(object({ ok: oneOf(true), value: n }), object({ ok: oneOf(false), error: oneOf("zero", "low") })) },
  ensures: { "is the value": (x, { r }) => x === (r.ok ? r.value : 0) },
});
contract(untyped, { inputs: { go: boolean(), n }, ensures: { "has one of them": (r, { go, n }) => (go ? r.s === "busy" && r.n === n && r.why === undefined : r.s === "idle" && r.why === true) } });
contract(shape, { inputs: { x: union(object({ width: n }), object({ radius: n })) }, ensures: { "is right": (r, { x }) => r === ("width" in x ? x.width : 2 * x.radius) } });
contract(total, { inputs: { events: array(event, { max: 2 }) }, ensures: { "at most 200": (r) => r <= 200 && r >= 0 } });
contract(run, { inputs: { events: array(event, { max: 2 }) }, ensures: { "is done only after a start": (r, { events }) => r.s !== "done" || events[0]?.type === "start" } });
contract(sizeOf, { inputs: { n: union(object({ kind: oneOf("a"), size: optional(n) }), object({ kind: oneOf("b"), size: nullable(n) }), object({ kind: oneOf("c") })) }, ensures: { "tells c apart": (r, { n }) => (r === -1) === (n.kind === "c") } });
contract(taken, { inputs: { e: event }, ensures: { "is its rank": (r, { e }) => r === (e.type === "start" ? 2 : e.type === "tick" ? 1 : 0) } });
contract(mixed, { inputs: { x: n }, ensures: { "is it": (r, { x }) => r === x } });
contract(shut, { inputs: { x: object({ s: oneOf("busy"), left: n }) }, ensures: { "is what is left": (r, { x }) => r === x.left } });
const three = oneOf(3);
contract(level, { inputs: { x: union(object({ level: oneOf(1), a: n }), object({ level: oneOf(2), b: n }), object({ level: three, flag: oneOf(true), c: n }), object({ level: three, flag: oneOf(false) })) }, ensures: { "at most 100": (r) => r >= 0 && r <= 100 } });
contract(over, { inputs: { x: union(object({ kind: oneOf("a"), n }), object({ kind: oneOf("b") })) }, ensures: { "is seven without one": (r, { x }) => r === (x.kind === "a" ? x.n : 7) } });
contract(nested, { inputs: { x: object({ at: nullable(union(object({ x: n }), object({ y: n }))), n }) }, ensures: { "is right": (r, { x }) => r === (x.at === null ? x.n : "x" in x.at ? x.at.x : x.at.y) } });
contract(across, { inputs: { a: object({ x: n }), b: object({ x: n, y: n }) }, ensures: { "is small": (r) => r <= 200 } });
contract(bit, { inputs: { b: boolean(), v: int(0, 9) }, ensures: { "is the bit": (r, { b }) => (r.k === 1) === b, "is not both": (r) => r.k === 0 || r.k === 1 } });
contract(flag, { inputs: { b: boolean(), n: int(0, 9) }, ensures: { "is there": (r, { b }) => (r.v === null) !== b } });
contract(way, { inputs: { name: oneOf("up", "down"), by: int(0, 9) }, ensures: { "is that way": (r, { name, by }) => r.to === (by === 0 ? "still" : name) } });
const texts = oneOf("5", "true", "the number 5", "\"");
const odds = union(object({ is: oneOf("5"), n }), object({ is: oneOf(5), m: n }), object({ is: oneOf(true), k: n }));
contract(written, { inputs: { x: texts, n: int(0, 9) }, ensures: { "is the text": (r, { x, n }) => r.was === (n > 5 ? "no" : x), "is one of two": (r, { x }) => r.same === (x === "5" || x === "the number 5") } });
contract(odd, { inputs: { x: odds }, ensures: { "is by its kind": (r, { x }) => ("n" in x ? r === x.n : "m" in x ? r === x.m + 100 : r === x.k + 200) } });
contract(made, { inputs: { n: int(0, 9) }, ensures: { "has its kind": (r, { n }) => "n" in r ? n < 3 && r.is === "5" : "m" in r ? n >= 3 && n < 6 && r.is === 5 : n >= 6 && r.is } });
