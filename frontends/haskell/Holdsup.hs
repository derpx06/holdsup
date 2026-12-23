{-# LANGUAGE DefaultSignatures #-}
{-# LANGUAGE FlexibleInstances #-}
{-# LANGUAGE ScopedTypeVariables #-}

-- | What proof files use: 'contract', and the ranges for its inputs.
module Holdsup
  ( -- * Contracts
    Contract, Check, contract, input, requires, ensures, mayFail, returns, perform
    -- * Ranges
  , Domain, int, anyInt, integer, number, anyNumber, bool, oneOf, cases, list, tuple, tuple3, optional, record, Fields, field
    -- * How reports show a result
  , Value (..), object
    -- * For the runner
  , run
  ) where

import Control.Exception (SomeException (..), evaluate, try)
import Data.Bits (shiftR, (.&.))
import Data.Char (isSpace, ord)
import Data.IORef
import Data.List (find, intercalate, stripPrefix, tails)
import Data.Maybe (fromMaybe, listToMaybe)
import Data.Typeable (typeOf)
import GHC.Float (castDoubleToWord64)
import GHC.Stack
import Holdsup.Json
import Numeric (showHex)
import System.Environment (getArgs, getEnv)
import System.IO
import System.IO.Unsafe (unsafeInterleaveIO)

-- | A range of values: its form in docs/VIR.md, a value for when there is no input yet, and how to make one from its JSON.
data Domain a = Domain {vir :: String, sample :: a, decode :: Json -> a}

instance Functor Domain where
  fmap f d = Domain (vir d) (f (sample d)) (f . decode d)

-- | Whole numbers from the first to the second, both included.
int :: Integral a => a -> a -> Domain a
int lo hi = Domain ("{\"int_range\":[" ++ end lo ++ "," ++ end hi ++ "]}") lo (fromInteger . read . text)
  where end = show . show . toInteger

-- | Every value of a type with a fixed size.
anyInt :: (Integral a, Bounded a) => Domain a
anyInt = int minBound maxBound

-- | Every whole number.
integer :: Domain Integer
integer = Domain "{\"int_range\":[null,null]}" 0 (read . text)

-- | Every finite Double from the first to the second.
number :: Double -> Double -> Domain Double
number lo hi = Domain ("{\"f64_range\":[" ++ bits lo ++ "," ++ bits hi ++ "]}") lo decodeDouble
  where bits x = let digits = showHex (castDoubleToWord64 x) "" in show ("0x" ++ replicate (16 - length digits) '0' ++ digits)

-- | Every Double, including NaN and infinities.
anyNumber :: Domain Double
anyNumber = Domain "{\"f64_any\":true}" 0 decodeDouble

decodeDouble :: Json -> Double
decodeDouble j = case text j of
  "NaN" -> 0 / 0
  "Infinity" -> 1 / 0
  "-Infinity" -> -1 / 0
  '-' : s -> negate (read s)
  s -> read s

bool :: Domain Bool
bool = Domain "{\"bool_any\":true}" False (\j -> case j of Bool b -> b; _ -> error "bad input: a bool is missing")

-- | One of these strings.
oneOf :: [String] -> Domain String
oneOf names = named (zip names names)

-- | One of these values. Reports call them what 'show' does.
cases :: Show a => [a] -> Domain a
cases values = named [(show v, v) | v <- values]

named :: [(String, a)] -> Domain a
named values = Domain ("{\"union_of\":" ++ array ["[" ++ quote n ++ ",{\"unit_any\":true}]" | (n, _) <- values] ++ "}") (snd (head values)) $ \j ->
  fromMaybe (error "bad input: an unknown name") (lookup (text j) values)

-- | Lists with a length from the first to the second.
list :: Int -> Int -> Domain a -> Domain [a]
list lo hi item =
  Domain ("{\"array_of\":" ++ vir item ++ ",\"min\":" ++ show lo ++ ",\"max\":" ++ show hi ++ "}") (replicate lo (sample item)) (map (decode item) . items)

tuple :: Domain a -> Domain b -> Domain (a, b)
tuple a b = Domain (recordOf [("0", vir a), ("1", vir b)]) (sample a, sample b) $ \j -> case items j of
  [x, y] -> (decode a x, decode b y)
  _ -> error "bad input: a pair is missing"

tuple3 :: Domain a -> Domain b -> Domain c -> Domain (a, b, c)
tuple3 a b c = Domain (recordOf [("0", vir a), ("1", vir b), ("2", vir c)]) (sample a, sample b, sample c) $ \j -> case items j of
  [x, y, z] -> (decode a x, decode b y, decode c z)
  _ -> error "bad input: a triple is missing"

optional :: Domain a -> Domain (Maybe a)
optional item = Domain ("{\"option_of\":" ++ vir item ++ "}") Nothing (\j -> case j of Null -> Nothing; _ -> Just (decode item j))

-- | The fields of a record.
data Fields a = Fields [(String, String)] a (Json -> a)

instance Functor Fields where
  fmap f (Fields virs one get) = Fields virs (f one) (f . get)

instance Applicative Fields where
  pure x = Fields [] x (const x)
  Fields virs f getF <*> Fields more x getX = Fields (virs ++ more) (f x) (\j -> getF j (getX j))

field :: String -> Domain a -> Fields a
field name d = Fields [(name, vir d)] (sample d) (decode d . member name)

-- | A record: @record (Box \<$> field "width" (int 0 9) \<*> field "height" (int 0 9))@
record :: Fields a -> Domain a
record (Fields virs one get) = Domain (recordOf virs) one get

recordOf :: [(String, String)] -> String
recordOf virs = "{\"record_of\":" ++ array ["[" ++ quote n ++ "," ++ v ++ "]" | (n, v) <- virs] ++ "}"

-- | A type that reports can show. An instance without 'toJson' shows its values as 'show' does.
class Value a where
  toJson :: a -> String
  default toJson :: Show a => a -> String
  toJson = quote . show

-- | A record for 'toJson': @object [("width", toJson (width box))]@
object :: [(String, String)] -> String
object members = "{" ++ intercalate "," [quote n ++ ":" ++ v | (n, v) <- members] ++ "}"

instance Value () where toJson () = "null"
instance Value Bool where toJson b = if b then "true" else "false"
instance Value Int where toJson = toJson . toInteger
instance Value Integer where toJson n = if abs n <= 2 ^ (53 :: Int) then show n else quote (show n)
instance Value Double where
  toJson x
    | isNaN x = "\"NaN\""
    | isInfinite x = if x > 0 then "\"Infinity\"" else "\"-Infinity\""
    | isNegativeZero x = "\"-0\""
    | otherwise = show x
instance Value Char where toJson c = quote [c]
instance {-# OVERLAPPING #-} Value String where toJson = quote
instance Value a => Value [a] where toJson = array . map toJson
instance Value a => Value (Maybe a) where toJson = maybe "null" toJson
instance (Value a, Value b) => Value (a, b) where toJson (a, b) = array [toJson a, toJson b]
instance (Value a, Value b, Value c) => Value (a, b, c) where toJson (a, b, c) = array [toJson a, toJson b, toJson c]
instance (Value a, Value b) => Value (Either a b) where toJson = either (\a -> object [("Left", toJson a)]) (\b -> object [("Right", toJson b)])

-- | What a contract says, about one input. Nothing here is computed before the runner looks at it.
data Said = Said {ranges :: [(String, String)], allowed, promised :: [(String, Bool)], failure :: Maybe Bool, result :: Maybe String}

-- | The body of a contract. It is given the inputs, or Nothing when it only has to say what it is about.
newtype Check a = Check (Maybe Json -> IORef Said -> IO a)

instance Functor Check where fmap f (Check c) = Check (\j r -> f <$> c j r)
instance Applicative Check where
  pure x = Check (\_ _ -> pure x)
  Check f <*> Check x = Check (\j r -> f j r <*> x j r)
instance Monad Check where Check c >>= f = Check (\j r -> c j r >>= \x -> let Check next = f x in next j r)

say :: (Said -> Said) -> Check ()
say f = Check (\_ r -> modifyIORef r f)

data Contract = Contract String Int (Check ())

-- | States what a function must do. The string is what reports call it.
contract :: HasCallStack => String -> Check () -> Contract
contract name = Contract name (maybe 0 (srcLocStartLine . snd) (listToMaybe (getCallStack callStack)))

input :: String -> Domain a -> Check a
input name d = do
  say (\s -> s {ranges = ranges s ++ [(name, vir d)]})
  Check (\j _ -> pure (maybe (sample d) (decode d . member name) j))

-- | What callers promise. Inputs that break it are not tried.
requires :: String -> Bool -> Check ()
requires name rule = say (\s -> s {allowed = allowed s ++ [(name, rule)]})

-- | What the function promises.
ensures :: String -> Bool -> Check ()
ensures name rule = say (\s -> s {promised = promised s ++ [(name, rule)]})

-- | The inputs for which the function may throw an exception.
mayFail :: Bool -> Check ()
mayFail rule = say (\s -> s {failure = Just rule})

-- | The result of the function under test. Every contract needs one: it is what makes the function run.
returns :: Value a => a -> Check ()
returns x = say (\s -> s {result = Just (toJson x)})

-- | Runs an action, but not before its result is needed.
perform :: IO a -> Check a
perform action = Check (\j _ -> unsafeInterleaveIO (maybe (fail "there are no inputs yet") (const action) j))

told :: Contract -> Maybe Json -> IO Said
told (Contract _ _ (Check c)) j = do
  r <- newIORef (Said [] [] [] Nothing Nothing)
  c j r
  readIORef r

-- | Answers the requests of holdsup. The protocol goes through the files that @HOLDSUP_REQUESTS@ and @HOLDSUP_REPLIES@ name.
-- Standard output is for what the code prints.
run :: [(FilePath, [Contract])] -> IO ()
run files = do
  root <- head <$> getArgs
  ic <- getEnv "HOLDSUP_REQUESTS" >>= (`openFile` ReadMode)
  oc <- getEnv "HOLDSUP_REPLIES" >>= (`openFile` WriteMode)
  mapM_ (`hSetEncoding` utf8) [ic, oc]
  let all' = [(maybe f id (stripPrefix (root ++ "/") f), f, c) | (f, cs) <- files, c <- cs]
      contracts = foldl (\done (path, f, c@(Contract label _ _)) -> done ++ [(free (map (\(i, _, _, _) -> i) done) (path ++ "#" ++ label), path, f, c)]) [] all'
      free used base = fromMaybe base (find (`notElem` used) (base : [base ++ "." ++ show n | n <- [2 :: Int ..]]))
      answer request = case text (member "op" request) of
        "describe" -> do
          each <- mapM describe contracts
          pure (object [("protocol", "1"), ("language", quote "haskell"), ("contracts", array each)])
        "call" -> case [c | (i, _, _, c) <- contracts, i == text (member "contract" request)] of
          c : _ -> call c (member "inputs" request)
          [] -> fail "no such contract"
        op -> fail ("unknown request " ++ op)
      loop = do
        end <- hIsEOF ic
        if end then pure () else do
          line <- hGetLine ic
          reply <- try (answer (readJson line) >>= whole)
          hPutStrLn oc (either (\e -> object [("error", quote (message e))]) id reply)
          hFlush oc
          loop
  loop

-- | Computes all of a string, so that nothing can fail later.
whole :: String -> IO String
whole s = evaluate (length s) >> pure s

message :: SomeException -> String
message (SomeException e) = show (typeOf e) ++ ": " ++ show e

describe :: (String, String, FilePath, Contract) -> IO String
describe (i, path, file, c@(Contract label line _)) = do
  said <- told c Nothing
  h <- openFile file ReadMode
  hSetEncoding h utf8
  code <- hGetContents h >>= whole
  let source = drop (line - 1) (lines code)
      rules names = array [object [("name", quote n), ("text", quote (ruleText source (show n)))] | n <- names]
  case result said of
    Nothing -> fail ("the contract for `" ++ label ++ "` has no `returns`")
    Just _ -> pure $ object
      [ ("id", quote i), ("label", quote label), ("file", quote path), ("line", show line)
      , ("inputs", array ["[" ++ quote n ++ "," ++ v ++ "]" | (n, v) <- ranges said])
      , ("requires", rules (map fst (allowed said))), ("ensures", rules (map fst (promised said)))
      , ("may_fail", maybe "null" (const (quote (ruleText source "mayFail"))) (failure said)) ]

-- | The source of a rule, to show to people: what follows its name, without the outer brackets or the dollar sign.
ruleText :: [String] -> String -> String
ruleText source name = case [rest | l <- source, t <- tails l, Just rest <- [stripPrefix name t]] of
  rest : _ -> case dropWhile isSpace rest of
    '$' : rule -> trim rule
    '(' : rule -> trim (inside (0 :: Int) rule)
    rule -> trim rule
  [] -> name
  where
    trim = unwords . words
    inside 0 (')' : _) = ""
    inside n (c : s) = c : inside (if c == '(' then n + 1 else if c == ')' then n - 1 else n) s
    inside _ "" = ""

call :: Contract -> Json -> IO String
call c json = do
  said <- told c (Just json)
  ok <- mapM (holds . snd) (allowed said)
  if not (and ok) then pure (object [("allowed", "false")]) else do
    returned <- try (whole (fromMaybe "null" (result said)))
    case returned of
      Left e -> do
        may <- holds (fromMaybe False (failure said))
        pure (object [("allowed", "true"), ("threw", quote (message e)), ("may_fail", toJson may)])
      Right r -> do
        rules <- mapM (\(n, rule) -> (,) n . toJson <$> holds rule) (promised said)
        pure (object [("allowed", "true"), ("returned", r), ("rules", object rules)])
  where
    holds rule = either (\(_ :: SomeException) -> False) id <$> try (evaluate rule)

quote :: String -> String
quote s = '"' : concatMap one s ++ "\""
  where
    one c
      | c < ' ' || c `elem` "\"\\" = "\\u" ++ [hex (ord c `shiftR` n .&. 15) | n <- [12, 8, 4, 0]]
      | otherwise = [c]
    hex n = "0123456789abcdef" !! n

array :: [String] -> String
array xs = "[" ++ intercalate "," xs ++ "]"
