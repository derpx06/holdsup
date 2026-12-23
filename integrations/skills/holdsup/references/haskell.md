# Haskell

holdsup can only test Haskell code on many inputs. The best answer is `TESTED`, which is **not a proof**. The names of proof files end with `Proof.hs`.

```haskell
module PriceProof where

import Holdsup
import Price

contracts :: [Contract]
contracts =
  [ contract "applyDiscount" $ do
      price <- input "price" (int 0 1000000)
      off <- input "off" (int 0 100)
      requires "it fits" (off <= price)
      mayFail (price == 0) -- leave out if it must never throw
      let result = applyDiscount price off
      returns result -- every contract needs this: it makes the function run
      ensures "never negative" (result >= 0)
      ensures "never above the price" (result <= price)
  ]
```

- **Ranges:** `int min max` for every whole-number type, `anyInt`, `integer`, `number min max` or `anyNumber` for Double, `bool`, `oneOf ["a", "b"]`, `cases [Card, Cash]`,
  `list min max item`, `tuple a b`, `optional item`, `record (Box <$> field "width" (int 0 9) <*> field "height" (int 0 9))`
- A type of your own as a result needs `instance Value Box`
- Modules are found in the package's folder, in `src`, and next to the proof file. Only packages that come with GHC can be imported, by the code under test as well

For the tests, add `holdsup` and `hspec` to the `build-depends` of a test suite, and this:

```haskell
module Main where

import Holdsup.Testing
import Test.Hspec

main :: IO ()
main = hspec $ do
  rules <- runIO (checkContracts ["test"])
  mapM_ (\rule -> it (ruleId rule) (verify rule)) rules
```

Paths start at the package's folder. Run `cabal test`. `checkContractsAccepting ["TESTED", "UNKNOWN"] ["test"]` lets `UNKNOWN` pass as well.
`holdsup` has to be on `PATH`, or in `HOLDSUP_BIN`.
