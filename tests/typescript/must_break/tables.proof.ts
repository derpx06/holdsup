import { contract, int, number, oneOf } from "holdsup";
import { at, move, price } from "./tables";
contract(price, { inputs: { kind: oneOf("small", "large", "huge") }, ensures: { "not negative": (r) => r >= 0 } });
contract(at, { inputs: { i: number(-1, 2) }, ensures: { "is there": (r) => r > 0, "is not": (r) => r < 0, "ok: is one of them": (r) => r === 4 || r === 7 || r === -1 } });
contract(move, { inputs: { at: int(0, 9), way: oneOf("up", "down", "still") }, ensures: { "goes up": (r, { at }) => r > at, "not negative": (r) => r >= 0 } });
