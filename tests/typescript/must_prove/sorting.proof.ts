import { array, boolean, contract, int, object } from "holdsup";
import { ascending, byRank, descending, directed, median, one, top } from "./sorting";
const xs = array(int(-50, 50), { max: 3 });
const items = array(object({ rank: int(0, 3), id: int(0, 9) }), { max: 3 });
contract(ascending, {
  inputs: { xs },
  ensures: {
    "is in order": (r) => r.every((x, i) => i === 0 || r[i - 1] <= x),
    "has the same items": (r, { xs }) => r.length === xs.length && xs.every((x) => xs.filter((y) => y === x).length === r.filter((y) => y === x).length),
  },
});
contract(median, { inputs: { xs }, ensures: { "is one of them": (r, { xs }) => xs.length === 0 || xs.includes(r) } });
contract(descending, { inputs: { xs }, ensures: { "is in order": (r) => r.every((x, i) => i === 0 || r[i - 1] >= x) } });
contract(byRank, { inputs: { items: array(object({ rank: int(0, 1), id: int(0, 9) }), { max: 2 }) }, ensures: { "keeps equal ones in order": (r, { items }) => items.length < 2 || items[0].rank !== items[1].rank || (r[0].id === items[0].id && r[1].id === items[1].id) } });
contract(top, { inputs: { items }, ensures: { "is the largest": (r, { items }) => items.every((x) => x.rank <= r) } });
contract(directed, { inputs: { xs, up: boolean() }, ensures: { "is in order": (r, { up }) => r.every((x, i) => i === 0 || (up ? r[i - 1] <= x : r[i - 1] >= x)) } });
contract(one, { inputs: { x: int(0, 9) }, ensures: { "is it": (r, { x }) => r === x } });
