import { array, contract, int } from "holdsup";
import { pushes, wins } from "./returns";

const n = int(0, 1000000);

contract(wins, { inputs: { a: n, b: n }, ensures: { "only the first counts": (r, { a }) => r === Math.floor(((a * 7919) % 1000003) / 1000002) } });
contract(pushes, { inputs: { xs: array(n, { max: 3 }) }, ensures: { "always 1": (r) => r === 1 } });
