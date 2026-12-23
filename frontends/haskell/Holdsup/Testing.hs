-- | Runs contracts as tests. With hspec, each rule becomes a test of its own:
--
-- > main = hspec $ do
-- >   rules <- runIO (checkContracts ["test"])
-- >   mapM_ (\rule -> it (ruleId rule) (verify rule)) rules
--
-- Without a framework, in a test suite of the type @exitcode-stdio-1.0@: @main = checkContracts ["test"] >>= mapM_ verify@.
--
-- A test that passes is no proof. holdsup can only run Haskell code on many inputs, which it calls TESTED.
--
-- It needs holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says. Paths start at the package's folder. @cabal test@
-- always runs the tests, and so does @stack test@ without @--no-rerun-tests@.
module Holdsup.Testing (Rule (..), verify, checkContracts, checkContractsAccepting) where

import Control.Concurrent (forkIO, newEmptyMVar, putMVar, takeMVar)
import Control.Exception (ErrorCall (..), IOException, evaluate, try)
import Control.Monad (unless, when)
import Data.List (intercalate, isPrefixOf)
import Holdsup.Json
import System.Environment (lookupEnv)
import System.IO
import System.Process

-- | One rule of a contract, already checked.
data Rule = Rule {ruleId :: String, ok :: Bool, message :: String}

-- | Fails if the rule does not hold, and says why.
verify :: Rule -> IO ()
verify rule = unless (ok rule) (ioError (userError (message rule)))

-- | Checks the proof files in these files and folders, or in the whole package if there are none.
checkContracts :: [FilePath] -> IO [Rule]
checkContracts = checkContractsAccepting ["TESTED"]

-- | The same, with the verdicts besides PROVEN that pass: BOUNDED, TESTED or UNKNOWN.
checkContractsAccepting :: [String] -> [FilePath] -> IO [Rule]
checkContractsAccepting accept paths = do
  bin <- maybe "holdsup" (\b -> if null b then "holdsup" else b) <$> lookupEnv "HOLDSUP_BIN"
  let arguments = ["check", "--json", "--language", "haskell"] ++ concatMap (\a -> ["--accept", a]) accept ++ map plain paths
      plain p = if "-" `isPrefixOf` p then "./" ++ p else p
  started <- try (createProcess (proc bin arguments) {std_in = NoStream, std_out = CreatePipe, std_err = CreatePipe})
  (out, err) <- case started of
    Right (_, Just o, Just e, process) -> do
      said <- newEmptyMVar
      _ <- forkIO (contents e >>= putMVar said)
      out <- contents o
      err <- takeMVar said
      _ <- waitForProcess process
      pure (out, err)
    Right _ -> fail "there is no pipe"
    Left e -> fail ("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n" ++ show (e :: IOException))
  let report = readJson out
  readable <- try (evaluate (size report))
  case (readable, report) of
    (Right _, Object _) -> pure ()
    (Left (ErrorCall _), _) -> stopped err
    _ -> stopped err
  when (text (member "schema" report) /= "1") (fail "this version of holdsup prints results that this package can't read")
  let field name j = text (member name j)
      errors = [field "file" e ++ ":" ++ field "line" e ++ ": " ++ field "message" e | e <- items (member "errors" report)]
      rules = [Rule (field "id" r) (case member "ok" r of Bool b -> b; _ -> False) (field "message" r) | r <- items (member "results" report)]
  unless (null errors) (fail (intercalate "\n" errors))
  when (null rules) (fail "holdsup found no contracts")
  pure rules
  where
    stopped err = fail ("holdsup stopped without a result: " ++ err)
    -- Reads all of it, since a mistake shows only when its place is looked at.
    size j = case j of
      Text s -> length s
      List l -> sum (map size l)
      Object o -> sum (map (size . snd) o)
      _ -> 0
    contents h = do
      hSetEncoding h utf8
      s <- hGetContents h
      _ <- evaluate (length s)
      pure s
