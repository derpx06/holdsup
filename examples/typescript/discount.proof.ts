import { contract, int } from "holdsup";
import { applyDiscount, applyDiscountFixed, fetchDiscount } from "./discount";

contract(applyDiscount, {
  inputs: { price: int(0, 1_000_000), off: int(0, 1_000_000) },
  ensures: {
    "never negative": (result) => result >= 0,
    "never above the price": (result, { price }) => result <= price,
  },
});

contract(applyDiscountFixed, {
  inputs: { price: int(0, 1_000_000), off: int(0, 1_000_000) },
  ensures: {
    "never negative": (result) => result >= 0,
    "never above the price": (result, { price }) => result <= price,
  },
});

contract(fetchDiscount, {
  inputs: { price: int(0, 1_000_000) },
  ensures: { "is there": (result) => result !== undefined },
});

contract(applyDiscountFixed, {
  inputs: { price: int(0, 100), off: int(0, 100) },
  requires: { "price is above off": ({ price, off }) => price > off, "off is above price": ({ price, off }) => off > price },
  ensures: { "never negative": (result) => result >= 0 },
});
