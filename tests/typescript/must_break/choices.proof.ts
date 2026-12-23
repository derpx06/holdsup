import { boolean, contract, int, nullable, object, oneOf, optional } from "holdsup";
import { both, grade, guard, limitOf, limitOr, orNull, price, takesDefault } from "./choices";

const user = object({ age: int(0, 120), limit: optional(int(0, 100)), plan: oneOf("free", "pro") });

contract(limitOr, { inputs: { user }, ensures: { "keeps the limit": (r, { user }) => user.limit === undefined || r === user.limit } });
contract(limitOf, { inputs: { user: optional(user) }, ensures: { "at least one": (r) => r >= 1, "ok: ten without a user": (r, { user }) => user !== undefined || r === 10 } });
contract(price, { inputs: { kind: oneOf("air", "sea", "road"), kg: int(0, 100_000) }, ensures: { "not negative": (r) => r >= 0, "ok: unless by road": (r, { kind }) => kind === "road" || r >= 0 } });
contract(orNull, { inputs: { x: nullable(int(-1000, 1000)) }, ensures: { "tells them apart": (r, { x }) => (r === -1) === (x === null) } });
contract(takesDefault, { inputs: { x: int(0, 1_000_000), by: optional(int(0, 5)) }, ensures: { "at least x": (r, { x }) => r >= x } });
contract(both, { inputs: { a: boolean(), b: boolean() }, ensures: { "is xor": (r, { a, b }) => r === (a !== b) } });
contract(grade, { inputs: { score: int(0, 100) }, ensures: { "half is high": (r, { score }) => (r === "high") === (score >= 50) } });
contract(guard, { inputs: { x: int(-1_000_000, 1_000_000) }, mayThrow: ({ x }) => x < -1, ensures: { "ok: gives it back": (r, { x }) => r === x } });
