import { boolean, contract, int, nullable, number, object, oneOf, optional } from "holdsup";
import { chain, checked, cost, either, firstSet, fourTimes, limitOf, named, nullish, safe, truthy, withDefault } from "./again";

const x = int(0, 1_000_000);
const user = object({ age: int(0, 120), limit: optional(int(0, 100)) });

contract(cost, { inputs: { kind: oneOf("air", "sea", "road"), kg: number(0, 1000) }, ensures: { "costs something": (r) => r >= 1 } });
contract(limitOf, { inputs: { user: nullable(user) }, ensures: { "at most a hundred": (r) => r >= 0 && r <= 100, "nothing for nobody": (r, { user }) => user !== null || r === 0 } });
contract(checked, { inputs: { age: x }, mayThrow: ({ age }) => age < 18, ensures: { "is an adult": (r) => r >= 18 } });
contract(either, { inputs: { a: boolean(), b: boolean() }, ensures: { "is xor": (r, { a, b }) => r === ((a || b) && !(a && b)) } });
contract(truthy, { inputs: { x: optional(number()) }, ensures: { "zero, NaN and nothing are false": (r, { x }) => r === (x !== undefined && x !== 0 && !isNaN(x)) } });
contract(nullish, { inputs: { x: optional(x) }, ensures: { "tells them apart": (r, { x }) => (r === -1) === (x === undefined) } });
contract(withDefault, { inputs: { x }, ensures: { "is more": (r, { x }) => r > x } });
contract(named, { inputs: { kind: oneOf("", "air") }, ensures: { "empty is false": (r, { kind }) => (r === 0) === (kind === "") } });
contract(fourTimes, { inputs: { x }, ensures: { "is four times x": (r, { x }) => r === 4 * x } });
contract(chain, { inputs: { user: optional(user) }, ensures: { "no user has no limit": (r, { user }) => user !== undefined || r } });
contract(safe, { inputs: { a: optional(x), b: optional(x) }, ensures: { "nothing equals nothing": (r, { a, b }) => a !== undefined || b !== undefined || r } });
contract(firstSet, { inputs: { a: optional(x), b: optional(x) }, ensures: { "is positive": (r) => r > 0 } });
