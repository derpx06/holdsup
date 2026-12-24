import { contract, int } from "holdsup";
import { either, fields, generic, names, noPlace, nulls } from "./nothing";

const n = int(0, 3);

contract(generic, { inputs: { n }, ensures: { "is right": (r) => r === 112 } });
contract(fields, { inputs: { n }, ensures: { "is right": (r) => r === 111 } });
contract(nulls, { inputs: { n }, ensures: { "is right": (r, { n }) => r === (n < 2 ? 1 : 2) } });
contract(either, { inputs: { n }, ensures: { "is right": (r) => r === 11 } });
contract(names, { inputs: { n }, ensures: { "is right": (r, { n }) => r === (n > 1 ? 2 : 1) } });
contract(noPlace, { inputs: { n }, ensures: { "the first": (r, { n }) => r === (n === 0 ? "0" : "") } });
