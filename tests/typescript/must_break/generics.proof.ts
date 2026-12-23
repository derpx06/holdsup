import { array, contract, int, number } from "holdsup";
import { firstOf, largerOf } from "./generics";

contract(firstOf, { inputs: { xs: array(int(0, 9), { min: 1, max: 2 }) }, ensures: { "is there": (r) => r } });
contract(largerOf, { inputs: { a: number(), b: number() }, ensures: { "at least a": (r, { a }) => r >= a } });
