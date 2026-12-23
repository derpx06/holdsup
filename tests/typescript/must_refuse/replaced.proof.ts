import { contract, int } from "holdsup";
import { callsReplaced, reassigned, reassignedByPattern, usesBuiltIn, usesConstant } from "./replaced";

const x = int(0, 1_000_000);

contract(reassigned, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(reassignedByPattern, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(callsReplaced, { inputs: { x }, ensures: { "is one": (r) => r === 1 } });
contract(usesConstant, { inputs: { x }, ensures: { "at most 10": (r) => r <= 10 } });
contract(usesBuiltIn, { inputs: { x }, ensures: { "not below 0": (r) => r >= 0 } });
