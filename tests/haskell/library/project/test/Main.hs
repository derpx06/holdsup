module Main where

import Holdsup.Testing
import System.Environment (getEnv, lookupEnv)
import Test.Hspec

main :: IO ()
main = hspec $ do
  rules <- runIO $ do
    proofs <- getEnv "PROOFS"
    maybe checkContracts (checkContractsAccepting . words) <$> lookupEnv "ACCEPT" >>= \check -> check [proofs]
  mapM_ (\rule -> it (ruleId rule) (verify rule)) rules
