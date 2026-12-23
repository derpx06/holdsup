module Main where

import Holdsup.Testing
import System.Environment (getEnv)

main :: IO ()
main = getEnv "PROOFS" >>= \proofs -> checkContracts [proofs] >>= mapM_ verify
