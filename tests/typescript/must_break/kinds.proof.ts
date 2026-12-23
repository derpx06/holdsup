import { array, contract, int, nullable, number } from "holdsup";
import { always, negativeZero, nullIsAnObject, oneToInfinity, powerStillRuns, stillRuns } from "./kinds";

const x = int(0, 1_000_000);

contract(always, { inputs: { xs: array(x, { max: 2 }) }, ensures: { "is true": (r) => r } });
contract(nullIsAnObject, { inputs: { x: nullable(x) }, ensures: { "is true": (r) => r } });
contract(stillRuns, { inputs: { x }, ensures: { "ok: is true": (r) => r } });
contract(powerStillRuns, { inputs: { x }, ensures: { "ok: is one": (r) => r === 1 } });
contract(oneToInfinity, { inputs: { x: number(0, 5) }, ensures: { "is a number": (r) => !Number.isNaN(r) } });
contract(negativeZero, { inputs: { x: int(1, 9) }, ensures: { "is plain zero": (r) => Object.is(r, 0) } });
