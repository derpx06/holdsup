module DiscountProof where

import Discount
import Holdsup

contracts :: [Contract]
contracts =
  [ contract "applyDiscount" $ do
      price <- input "price" (int 0 1000000)
      off <- input "off" (int 0 1000000)
      let result = applyDiscount price off
      returns result
      ensures "never negative" (result >= 0)
      ensures "never above the price" (result <= price)

  , contract "applyDiscountFixed" $ do
      price <- input "price" (int 0 1000000)
      off <- input "off" (int 0 1000000)
      let result = applyDiscountFixed price off
      returns result
      ensures "never negative" (result >= 0)
      ensures "never above the price" (result <= price)
  ]
