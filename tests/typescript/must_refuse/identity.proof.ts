import { array, contract, int } from "holdsup";
import { itself, pick, sorted } from "./identity";

// These are true, and the ones after them are not. A rule only gets copies, so holdsup can't tell.
const xs = array(int(0, 3), { max: 3 });
contract(pick, { inputs: { xs, ys: xs, n: int(0, 5) }, ensures: { "gives one of the two": (r, { xs, ys }) => r === xs || r === ys } });
contract(itself, {
  inputs: { xs },
  ensures: {
    "gives it back": (r, { xs }) => r === xs,
    "gives a copy": (r, { xs }) => r !== xs,
    "shares it": (r, { xs }) => {
      r.push(5);
      return xs.length === r.length;
    },
  },
});
contract(sorted, { inputs: { xs }, ensures: { "sorts in place": (r, { xs }) => Object.is(r, xs) } });
