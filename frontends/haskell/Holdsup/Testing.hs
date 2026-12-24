-- | Runs contracts as tests. 'checkContracts' fails, and says what is wrong with every rule that doesn't pass. So a test suite of the type
-- @exitcode-stdio-1.0@ only has to call it:
--
-- > main = checkContracts ["test"]
--
-- It returns the rules, for a test of its own for each, for example with hspec:
--
-- > main = hspec $ do
-- >   rules <- runIO (checkContracts ["test"])
-- >   mapM_ (\rule -> it (ruleId rule) (verify rule)) rules
--
-- A test that passes is no proof. holdsup can only run Haskell code on many inputs, which it calls TESTED.
--
-- It needs holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says. Paths start at the package's folder. @cabal test@
-- always runs the tests, and so does @stack test@ without @--no-rerun-tests@.
module Holdsup.Testing (Rule (..), verify, checkContracts, checkContractsAccepting) where

import Control.Concurrent (forkIO, newEmptyMVar, putMVar, takeMVar)
import Control.Exception (ErrorCall (..), IOException, evaluate, try)
import Control.Monad (unless, when)
import Data.Char (isAlpha, toLower)
import Data.List (dropWhileEnd, intercalate, isPrefixOf, isSuffixOf)
import Holdsup.Json
import System.Directory (doesFileExist, makeAbsolute)
import System.Environment (lookupEnv)
import System.IO
import System.Info (os)
import System.Process

-- | One rule of a contract, already checked.
data Rule = Rule {ruleId :: String, ok :: Bool, message :: String}

-- | Fails if the rule does not hold, and says why.
verify :: Rule -> IO ()
verify rule = unless (ok rule) (ioError (userError (message rule)))

-- | Checks the proof files in these files and folders, or in the whole package if there are none. It fails if a rule doesn't pass.
checkContracts :: [FilePath] -> IO [Rule]
checkContracts = checkContractsAccepting ["TESTED"]

-- | The same, with the verdicts besides PROVEN that pass: BOUNDED, TESTED or UNKNOWN.
checkContractsAccepting :: [String] -> [FilePath] -> IO [Rule]
checkContractsAccepting accept paths = do
  let env name = maybe "" id <$> lookupEnv name
  set <- env "HOLDSUP_BIN"
  bin <- if os == "mingw32" then env "PATH" >>= windowsEngine set >>= either failed pure else pure (if null set then "holdsup" else set)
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
    Right _ -> failed "there is no pipe"
    Left e -> failed ("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n" ++ show (e :: IOException))
  let report = readJson out
  readable <- try (evaluate (size report))
  case (readable, report) of
    (Right _, Object _) -> pure ()
    (Left (ErrorCall _), _) -> stopped err
    _ -> stopped err
  when (text (member "schema" report) /= "1") (failed "this version of holdsup prints results that this package can't read")
  let field name j = text (member name j)
      errors = [field "file" e ++ ":" ++ field "line" e ++ ": " ++ field "message" e | e <- items (member "errors" report)]
      rules = [Rule (field "id" r) (case member "ok" r of Bool b -> b; _ -> False) (field "message" r) | r <- items (member "results" report)]
  unless (null errors) (failed (intercalate "\n" errors))
  case report of
    Object o | Just left <- lookup "left_out" o, text left /= "0" -> failed ("holdsup left out " ++ text left ++ " proof files, so this would pass without them")
    _ -> pure ()
  when (null rules) (failed "holdsup found no contracts")
  -- What holdsup says about files that it didn't check.
  hPutStr stderr err
  -- Here and not when somebody looks at the result, because nobody has to.
  let wrong = filter (not . ok) rules
  unless (null wrong) (failed (intercalate "\n" [ruleId r ++ ": " ++ message r | r <- wrong]))
  pure rules
  where
    -- Also printed, because nobody may read the exception of a task.
    failed :: String -> IO a
    failed problem = hPutStrLn stderr problem >> fail problem
    stopped err = failed ("holdsup stopped without a result: " ++ err)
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

-- The full path of the engine on Windows. A script would be run by cmd.exe, which also runs what comes after an `&` in a path.
windowsEngine :: String -> String -> IO (Either String FilePath)
windowsEngine set path
  | any (`isSuffixOf` lower (dropWhileEnd (`elem` ". ") set)) [".cmd", ".bat"] = pure (Left "HOLDSUP_BIN has to be holdsup.exe itself, not a script")
  | otherwise = search [f ++ name ++ end | f <- folders, end <- ["", ".exe"], ".exe" `isSuffixOf` lower (name ++ end)]
  where
    lower = map toLower
    name = if null set then "holdsup" else set
    folders = if any (`elem` "/\\:") name then [""] else [f ++ "/" | f <- split path, absolute f]
    split s = case break (== ';') s of
      (f, _ : rest) -> f : split rest
      (f, []) -> [f]
    absolute f = case f of
      drive : ':' : c : _ -> isAlpha drive && c `elem` "/\\"
      c : _ -> c `elem` "/\\"
      [] -> False
    search [] = pure (Left "holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.")
    search (f : rest) = doesFileExist f >>= \there -> if there then Right <$> makeAbsolute f else search rest
