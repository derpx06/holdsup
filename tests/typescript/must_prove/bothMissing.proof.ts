import { contract, number } from "holdsup";

// JSON has only one word for `null` and `undefined`, so a result that can be either comes back as the same text.
function find(x: number): number | null | undefined {
  if (x < 1) return null;
  if (x < 2) return undefined;
  return x;
}

contract(find, {
  inputs: { x: number(0, 5) },
  ensures: {
    "null at the start": (r, { x }) => (x < 1) === (r === null),
    "undefined next": (r, { x }) => (x >= 1 && x < 2) === (r === undefined),
  },
});
