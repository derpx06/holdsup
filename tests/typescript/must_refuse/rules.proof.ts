// Rules that can't be read exactly. The function itself is fine.
import { array, contract, int } from "holdsup";
import { count, list, maybe } from "./rules";

const x = int(0, 1_000_000);
let asked = 0;
const isBig = (r: number) => r > -5;

contract(count, {
  inputs: { x },
  ensures: {
    "counts how often it was asked": () => ++asked < 1_000_000,
    "reads a changing variable": () => asked >= 0,
    "is kept elsewhere": isBig,
    "uses the clock": () => Date.now() > 0,
    "hides a type": (r) => (r as unknown as boolean) || true,
    "ok: changes its own copy": (_, { x, x: again }) => {
      x = -1;
      return again >= 0 && x < 0;
    },
  },
});
contract(list, {
  inputs: { x },
  ensures: {
    "takes everything": (...all) => all.length === 2,
    "sorts the result": (r) => r.sort().length === 2,
    "changes the result": (r) => {
      r.push(1);
      return r.length === 3;
    },
    "ok: has two items": (r) => r.length === 2,
  },
});
contract(count, {
  inputs: { x },
  ensures: {
    "hides an error": (r) => {
      let y: number;
      // @ts-ignore
      return y === undefined || r >= 0;
    },
  },
});
contract(maybe, { inputs: { x }, ensures: { "has a default": (r = 1) => r === 1 } });
