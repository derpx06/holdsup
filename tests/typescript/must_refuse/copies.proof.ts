import { contract, int, object, optional, tuple } from "holdsup";
import { addsPair, addsPairLiteral, addsPairMaybe, lazy, objOpt, objs2, order, twiceIndex } from "./copies";

const x = int(0, 9);

contract(twiceIndex, { inputs: { x }, ensures: { "is right": (r, { x }) => r === 101 + x } });
contract(order, { inputs: { x }, ensures: { "is right": (r, { x }) => r === x + 5 } });
contract(lazy, { inputs: { x }, ensures: { "is right": (r, { x }) => r === (x > 3 ? 7 : 0) } });
contract(objs2, { inputs: { o: object({ a: x, b: x }), x }, ensures: { "is right": (r, { o }) => r.a === o.a && r.b === o.b } });
contract(objOpt, { inputs: { o: object({ a: optional(x) }) }, ensures: { "is right": (r, { o }) => r.a === (o.a ?? 1) } });
contract(addsPair, { inputs: { x: int(0, 10_000_000) }, ensures: { "counts it": (r, { x }) => r === Math.max(0, 1 - Math.abs(x * 3 + 5 - 22962968)) } });
contract(addsPairLiteral, { inputs: { x: int(0, 10_000_000) }, ensures: { "counts it": (r, { x }) => r === Math.max(0, 1 - Math.abs(x * 3 + 5 - 22962968)) } });
contract(addsPairMaybe, { inputs: { x: int(0, 9), p: optional(tuple(int(0, 10_000_000), int(0, 1))) }, ensures: { "counts it": (r, { p }) => r === (p === undefined ? 0 : Math.max(0, 1 - Math.abs(p[0] * 3 + 5 - 22962968))) } });
