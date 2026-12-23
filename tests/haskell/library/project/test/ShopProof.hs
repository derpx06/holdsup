module ShopProof where

import Holdsup
import Prices

contracts :: [Contract]
contracts =
  [ contract "discounted" $ do
      price <- input "price" (int 0 1000000)
      off <- input "off" (int 0 1000000)
      let result = discounted price off
      returns result
      ensures "never negative" (result >= 0)
      ensures "never above the price" (result <= price)
  ]
