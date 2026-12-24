import { contract, int } from "holdsup";
import { fee, postage } from "./long";

contract(fee, { inputs: { country: int(0, 1000) }, ensures: { "from 10 to 100": (r) => r >= 10 && r <= 100 } });
contract(postage, { inputs: { weight: int(0, 100_000) }, ensures: { "from 10 to 100": (r) => r >= 10 && r <= 100 } });
