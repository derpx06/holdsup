import { contract, int } from "holdsup";
import { applyDiscount } from "./discount";

contract(applyDiscount, {
  inputs: { price: int(0, 1_000_000), off: int(0, 1_000_000) },
  ensures: {
    "never negative": (result) => result >= 0,
    "ok: never above the price": (result, { price }) => result <= price,
  },
});
