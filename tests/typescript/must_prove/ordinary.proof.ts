import { array, boolean, contract, int, nullable, oneOf, optional } from "holdsup";
import { Kind, Mode, backwards, days, defaultFirst, flagged, maybeFlag, other, rate, step, twiceBackwards, usesEnum } from "./ordinary";

const x = int(-1_000_000, 1_000_000);
const xs = array(int(0, 9), { max: 3 });
contract(defaultFirst, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(usesEnum, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(flagged, { inputs: { x, fast: boolean() }, ensures: { "one, two or three more": (r, { x, fast }) => r - x === (fast ? 1 : 0) + (x > 5 ? 2 : 0) } });
contract(maybeFlag, { inputs: { fast: optional(boolean()) }, ensures: { "undefined is no number": (r, { fast }) => Number.isNaN(r) === (fast === undefined) } });
contract(maybeFlag, { inputs: { fast: nullable(boolean()) }, ensures: { "null is zero": (r, { fast }) => r === (fast ? 1 : 0) } });
contract(rate, { inputs: { kind: int(0, 100) }, ensures: { "by its number": (r, { kind }) => r === (kind === 7 ? 1 : kind === 8 ? 15 : 0), "by its name": (r, { kind }) => (r === 1) === (kind === Kind.Food) } });
contract(days, { inputs: { mode: oneOf(Mode.Air, Mode.Sea) }, ensures: { "three by sea": (r, { mode }) => r === (mode === Mode.Sea ? 3 : 5) } });
contract(other, { inputs: { x }, ensures: { "air for more": (r, { x }) => (r === Mode.Air) === (x > 5) } });
contract(step, { inputs: { x }, ensures: { "half of it": (r, { x }) => 2 * r + 4 === x } });
contract(backwards, { inputs: { xs }, ensures: { "the new one comes first": (r) => r[0] === 1, "the last one comes next": (r, { xs }) => r[1] === xs.at(-1), "of the same length": (r, { xs }) => r.length === xs.length + 1 } });
contract(twiceBackwards, { inputs: { xs }, ensures: { "is as it was": (r, { xs }) => r.length === xs.length && xs.every((x, i) => r[i] === x) } });
