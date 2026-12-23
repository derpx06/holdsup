module ShopProof where

import Data.IORef
import Data.List (isSuffixOf)
import Data.Maybe (fromMaybe)
import Holdsup
import Shop

instance Value Payment

instance Value Order where
  toJson o = object
    [ ("n", toJson (n o)), ("huge", toJson (huge o)), ("x", toJson (x o)), ("flag", toJson (flag o)), ("kind", toJson (kind o))
    , ("xs", toJson (xs o)), ("pair", toJson (pair o)), ("note", toJson (note o)) ]

contracts :: [Contract]
contracts =
  [ contract "applyDiscount" $ do
      price <- input "price" (int 0 1000000)
      off <- input "off" (int 0 1000000)
      let result = applyDiscount price off
      returns result
      ensures "never negative" (result >= 0)
      ensures "never above the price" (result <= price)

  , contract "half" $ do
      v <- input "x" (number (-1000) 1000)
      let result = half v
      returns result
      ensures "twice is the whole" (result * 2 == v || abs v < 1e-300)

  , contract "kindOf" $ do
      v <- input "x" anyNumber
      let result = kindOf v
      returns result
      ensures "NaN" ((result == "nan") == (v /= v))
      ensures "infinities" ((result == "infinite") == (abs v == 1 / 0))
      ensures "minus zero" ((result == "minus zero") == (show v == "-0.0"))

  , contract "following" $ do
      v <- input "n" integer
      let result = following v
      returns result
      ensures "exact" (result - 1 == v)

  , contract "total" $ do
      vs <- input "xs" (list 0 6 (int (-100) 100))
      let result = total vs
      returns result
      ensures "within bounds" (abs result <= 100 * length vs)

  , contract "area" $ do
      box <- input "box" (record (Box <$> field "width" (int 0 50) <*> field "height" (int 0 50)))
      let result = area box
      returns result
      ensures "zero only without a side" ((result == 0) == (width box == 0 || height box == 0))

  , contract "greeting" $ do
      name <- input "name" (optional (oneOf ["Ann", "Bob"]))
      let result = greeting name
      returns result
      ensures "names the person" (fromMaybe "Hello" name `isSuffixOf` result)

  , contract "drain" $ do
      vs <- input "items" (list 0 5 (int 0 9))
      result <- perform (newIORef vs >>= drain)
      returns result
      ensures "counts what it was given" (result == length vs)

  , contract "noisy" $ do
      v <- input "n" (int 0 9)
      result <- perform (noisy v)
      returns result
      ensures "still answers" (result == v)

  , contract "divide" $ do
      a <- input "a" (int (-100) 100)
      b <- input "b" (int (-5) 5)
      let result = divide a b
      mayFail (b == 0)
      returns result
      ensures "rounds towards zero" (result * b + rem a b == a)

  , contract "swap" $ do
      p <- input "pair" (tuple (int 0 9) bool)
      let result = swap p :: (Bool, Int)
      returns result
      ensures "swapped" (result == (snd p, fst p))

  , contract "spend" $ do
      balance <- input "balance" (int 0 1000)
      amount <- input "amount" (int 0 1000)
      requires "enough money" (amount <= balance)
      let result = spend balance amount
      returns result
      ensures "never in debt" (result >= 0)

  , contract "withdraw" $ do
      amount <- input "amount" (int 0 200)
      mayFail (amount > 100)
      result <- perform (withdraw amount)
      returns result
      ensures "never in debt" (result >= 0)

  , contract "echo" $ do
      v <- input "v" (record (Order <$> field "n" anyInt <*> field "huge" integer <*> field "x" anyNumber <*> field "flag" bool
        <*> field "kind" (cases [Card, Cash]) <*> field "xs" (list 0 3 anyNumber) <*> field "pair" (tuple anyInt bool)
        <*> field "note" (optional anyInt)))
      let result = id v
      returns result
      ensures "is the same" (n result == n v && huge result == huge v && note result == note v)
  ]
