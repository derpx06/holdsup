import { contract, int, number, texts, tuple } from "holdsup";
import { leading, product, second, sorted, third } from "./spreads";

const t = tuple(int(0, 1_000_000), int(0, 1_000_000));
contract(third, { inputs: { t }, ensures: { "in another order": (r, { t }) => t[0] !== 54321 || r[1] === t[1] } });
contract(product, { inputs: { x: int(0, 1_000_000) }, ensures: { "is exact": (r, { x }) => r === x * 65537 } });
contract(leading, { inputs: { x: number(-10, 5e9) }, ensures: { "not 32 above 0": (r, { x }) => x < 1 || r !== 32 } });
contract(sorted, { inputs: { s: texts({ max: 3 }) }, ensures: { "in order already": (r, { s }) => r === s || s.length < 3 } });
contract(second, { inputs: { s: texts({ max: 3 }) }, ensures: { "ok: 2 or less": (r) => r <= 2 } });
