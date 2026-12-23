import { array, boolean, contract, int, nullable } from "holdsup";
import { Mode, backwards, defaultFirst, flagged, inPlace, maybeFlag, mode, named, numbered, reversed } from "./ordinary";

const x = int(0, 1_000_000);
const xs = array(int(0, 1_000_000), { min: 2, max: 3 });
contract(flagged, { inputs: { x }, ensures: { "always 0": (r) => r === 0, "ok: 0 or 1": (r) => r === 0 || r === 1 } });
contract(numbered, { inputs: { x }, ensures: { "always 1": (r) => r === 1, "ok: 0 or 1": (r) => r === 0 || r === 1 } });
contract(maybeFlag, { inputs: { fast: nullable(boolean()) }, ensures: { "always finite": (r) => Number.isFinite(r), "ok: 1 for true": (r, { fast }) => !fast || r === 1 } });
contract(defaultFirst, { inputs: { x }, ensures: { "always 0": (r) => r === 0, "ok: 0 or 1": (r) => r === 0 || r === 1 } });
contract(named, { inputs: { kind: x }, ensures: { "always 0": (r) => r === 0, "ok: 0 or 7": (r) => r === 0 || r === 7 } });
contract(mode, { inputs: { x }, ensures: { "always by sea": (r) => r === Mode.Sea, "ok: not both": (r) => (r === Mode.Air) !== (r === Mode.Sea) } });
contract(backwards, { inputs: { xs }, ensures: { "keeps the first one": (r, { xs }) => r[0] === xs[0] || xs[0] !== 765_432, "ok: the last comes first": (r, { xs }) => r[0] === xs.at(-1) } });
contract(reversed, { inputs: { xs }, ensures: { "keeps the first one": (r, { xs }) => r[0] === xs[0] || xs[0] !== 765_432, "ok: the last comes first": (r, { xs }) => r[0] === xs.at(-1) } });
contract(inPlace, { inputs: { xs }, ensures: { "keeps the first one": (r, { xs }) => r[0] === xs[0] || xs[0] !== 765_432, "ok: the last comes first": (r, { xs }) => r[0] === xs.at(-1) } });
