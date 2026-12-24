import { contract, int } from "holdsup";
import { at, generic, item, later, nested, pushed, spread } from "./nothing";

const n = int(0, 10_000_000);

contract(item, { inputs: { n }, ensures: { "never 1": (r) => r !== 1 } });
contract(generic, { inputs: { n }, ensures: { "never 1": (r) => r !== 1 } });
contract(at, { inputs: { n }, ensures: { "never 1": (r) => r !== 1 } });
contract(pushed, { inputs: { n }, ensures: { "never 1": (r) => r !== 1 } });
contract(nested, { inputs: { n }, ensures: { "never 1": (r) => r !== 1 } });
contract(spread, { inputs: { n }, ensures: { "never 1": (r) => r !== 1 } });
contract(later, { inputs: { n }, ensures: { "never 1": (r) => r !== 1 } });
