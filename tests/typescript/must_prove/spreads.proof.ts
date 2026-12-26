import { contract, int, object, oneOf, texts, tuple } from "holdsup";
import { around, both, copy, doubledIsBehind, given, hash, leading, listed, sorted, taken, takenMore, third } from "./spreads";

const x = int(0, 9);
const t = tuple(x, x);
const p = object({ name: oneOf("a", "b"), pos: t });
contract(copy, { inputs: { p }, ensures: { "the same": (r, { p }) => r.name === p.name && r.pos.length === 2 && r.pos[0] === p.pos[0] && r.pos[1] === p.pos[1] } });
contract(third, { inputs: { t }, ensures: { "behind it": (r, { t }) => r[0] === t[0] && r[1] === t[1] && r[2] === 1 } });
contract(around, { inputs: { t, s: oneOf("a", "b") }, ensures: { "in order": (r, { t, s }) => r[0] === s && r[1] === t[0] && r[2] === t[1] && r[3] === s } });
contract(both, { inputs: { t, u: tuple(x) }, ensures: { "in order": (r, { t, u }) => r[0] === u[0] && r[1] === t[0] && r[2] === t[1] } });
contract(taken, { inputs: { t }, ensures: { "in order": (r, { t }) => r === t[0] * 10 + t[1] } });
contract(takenMore, { inputs: { t }, ensures: { "in order": (r, { t }) => r === t[1] * 10 + 7 } });
contract(listed, { inputs: { t }, ensures: { "all": (r, { t }) => r.length === 2 && r[1] === t[1] } });
contract(given, { inputs: { t }, ensures: { "the last": (r, { t }) => r === t[1] } });
contract(leading, { inputs: { x: int(0, 2 ** 32 - 1) }, ensures: { "half of them": (r, { x }) => r <= 15 === x >= 65536, "the highest bit": (r, { x }) => (r === 0) === x >= 2147483648 } });
contract(hash, { inputs: { x: int(0, 65535) }, ensures: { "wraps": (r, { x }) => r === ((217 + x) * 31) } });
contract(sorted, { inputs: { s: texts({ max: 3 }) }, ensures: { "as long": (r, { s }) => r.length === s.length } });
contract(doubledIsBehind, { inputs: { s: oneOf("Ab", "12", "-7", " 3", "1.5", "x") }, ensures: { "always": (r) => r } });
