import { array, boolean, contract, int, object, oneOf, optional } from "holdsup";
import { binary, button, classes, count, label, later, mirrored, most, objects, read, short, some, squares, told, total, usesVar, weighed } from "./older";

const x = int(-9, 9);
const n = int(0, 4);
const xs = array(int(0, 9), { max: 3 });

contract(usesVar, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(total, { inputs: { x }, ensures: { "is right": (r, { x }) => r === (x > 4 ? 2 * x - 8 : 3 * x + 3) } });
contract(squares, { inputs: { n }, ensures: { "is right": (r, { n }) => r === [0, 0, 1, 5, 14][n] } });
contract(later, { inputs: { x }, ensures: { "is right": (r, { x }) => r === (x > 3 ? 1 : 2) } });
contract(read, { inputs: { n }, ensures: { "sees the change": (r, { n }) => r === n + 2 } });
contract(weighed, { inputs: { xs }, ensures: { "is right": (r, { xs }) => r === (xs[1] ?? 0) + 2 * (xs[2] ?? 0) } });
contract(binary, { inputs: { n: int(0, 7) }, ensures: { "is right": (r, { n }) => r === (n > 3 ? "1" : "") + (n > 1 ? (n % 4 > 1 ? "1" : "0") : "") + (n > 0 ? String(n % 2) : "") } });
contract(most, { inputs: { xs }, ensures: { "is right": (r, { xs }) => (xs.length > 2 ? xs.every((x) => x <= r) && xs.includes(r) : r === xs.length) } });
contract(classes, { inputs: { on: boolean(), off: boolean() }, ensures: { "is right": (r, { on, off }) => r === (on ? (off ? "a b c" : "a b") : off ? "a c d" : "a") } });
contract(button, { inputs: { on: boolean(), n: int(0, 9) }, ensures: { "is right": (r, { on, n }) => r === "btn" + (n > 5 ? ` ${n}` : "") + (on ? " on" + (n > 5 ? ` ${n}` : "") : "") } });
contract(count, { inputs: { x: int(0, 9) }, ensures: { "is right": (r, { x }) => r === (x > 5 ? 3 : x > 3 ? 2 : x > 0 ? 1 : 0) } });
contract(objects, { inputs: { on: boolean(), k: n }, ensures: { "is right": (r, { on, k }) => r === (on ? 1 : 0) + (k > 2 ? 1 : 0) } });
contract(told, { inputs: { on: boolean(), b: optional(boolean()) }, ensures: { "is right": (r, { on, b }) => r === (on && b === undefined ? 1 : on && b === true ? 2 : 3) } });
contract(label, { inputs: { s: oneOf("x", "y") }, ensures: { "is right": (r, { s }) => r === (s === "x" ? "left" : "right") } });
contract(short, { inputs: { on: boolean() }, ensures: { "is right": (r, { on }) => r === (on ? "l" : "r") } });
contract(mirrored, { inputs: { r: object({ x: int(1, 9), y: n }) }, ensures: { "is right": (m, { r }) => m.x === -r.x && m.y === r.y } });
contract(some, { inputs: { r: object({ x: optional(n), y: optional(n) }) }, ensures: { "is right": (s, { r }) => s === (r.x === undefined ? 1 : r.x) + (r.y === undefined ? 2 : r.y) } });
