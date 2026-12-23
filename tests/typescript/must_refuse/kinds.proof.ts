import { bigint, contract, int } from "holdsup";
import { bigPower, root, scale, square, toTheFirst } from "./kinds";

const x = int(0, 1000);

contract(square, { inputs: { x }, ensures: { "is x times x": (r, { x }) => r === x * x } });
contract(scale, { inputs: { digits: int(0, 5) }, ensures: { "at least one": (r) => r >= 1 } });
contract(toTheFirst, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(root, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(bigPower, { inputs: { x: bigint(0n, 5n), n: bigint(0n, 5n) }, ensures: { "not negative": (r) => r >= 0n } });
