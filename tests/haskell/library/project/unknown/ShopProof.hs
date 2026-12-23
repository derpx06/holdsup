module ShopProof where

import Holdsup

-- No input is allowed, so nothing can be tried.
contracts :: [Contract]
contracts =
  [ contract "discounted" $ do
      price <- input "price" (int 0 (100 :: Int))
      requires "small" (price < 50)
      requires "large" (price > 50)
      returns price
      ensures "never negative" (price >= 0)
  ]
