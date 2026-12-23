import { contract, int } from "holdsup";
import { believesAbsence, believesOverload, lies } from "./overloads";

const x = int(0, 1_000_000);

contract(lies, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(believesOverload, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(believesAbsence, { inputs: { x }, ensures: { "is false": (r) => !r } });
