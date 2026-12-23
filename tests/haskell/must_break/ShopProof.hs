module ShopProof where

import Holdsup
import Shop

contracts :: [Contract]
contracts =
  [ contract "applyDiscount" $ do
      price <- input "price" (int 0 1000000)
      off <- input "off" (int 0 1000000)
      let result = applyDiscount price off
      returns result
      ensures "never negative" (result >= 0)
      ensures "ok: never above the price" (result <= price)

  , contract "average" $ do
      xs <- input "xs" (list 0 4 (int 0 9))
      returns (average xs)

  , contract "first" $ do
      xs <- input "xs" (list 0 4 (int 0 9))
      returns (first xs)

  , contract "inverses" $ do
      xs <- input "xs" (list 0 4 (int 0 9))
      returns (inverses xs)

  , contract "divide" $ do
      a <- input "a" (int (-100) 100)
      b <- input "b" (int (-5) 5)
      mayFail (b == 1)
      returns (divide a b)

  , contract "clamp" $ do
      x <- input "x" anyNumber
      let result = clamp x
      returns result
      ensures "from 0 to 1" (result >= 0 && result <= 1)
      ensures "ok: from 0 to 1 for numbers" (isNaN x || (result >= 0 && result <= 1))

  , contract "negate" $ do
      x <- input "x" (number (-1) 1)
      let result = negate x
      returns result
      ensures "no minus zero" (not (isNegativeZero result))

  , contract "throughDouble" $ do
      n <- input "n" (int (-(2 ^ 62)) (2 ^ 62))
      let result = throughDouble n
      returns result
      ensures "exact" (result == n)
      ensures "ok: exact for small numbers" (abs n > 2 ^ 53 || result == n)

  , contract "addOne" $ do
      n <- input "n" anyInt
      let result = addOne n
      returns result
      ensures "grows" (result > n)

  , contract "largest" $ do
      xs <- input "xs" (list 1 4 (int (-9) 9))
      let result = largest xs
      returns result
      ensures "is in the list" (result `elem` xs)

  , contract "shipping" $ do
      order <- input "order" (record (Order <$> field "total" (int 0 100) <*> field "country" (oneOf ["NL", "DE"])))
      let result = shipping order
      returns result
      ensures "free from 50" (total order < 50 || result == 0)

  , contract "tip" $ do
      given <- input "given" (optional (int 0 20))
      let result = tip given
      returns result
      ensures "keeps what was given" (maybe True (== result) given)
      ensures "ok: 5 if nothing was given" (maybe (result == 5) (const True) given)

  , contract "countdown" $ do
      n <- input "n" (int 0 9)
      returns (countdown n)

  , contract "noisy" $ do
      n <- input "n" (int 0 9)
      result <- perform (noisy n)
      returns result
      ensures "stays the same" (result == n)
  ]
