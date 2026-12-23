import { contract, int } from "holdsup";
import { besideEval, evaluates } from "./evaluates";

const x = int(0, 5);

contract(evaluates, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
contract(besideEval, { inputs: { x }, ensures: { "is x": (r, { x }) => r === x } });
