-- | Just enough JSON for the protocol. Numbers stay text, so that every range can read them exactly.
module Holdsup.Json (Json (..), text, items, member, readJson) where

import Data.Char (chr, isSpace)
import Data.Maybe (fromMaybe)
import Numeric (readHex)

data Json = Null | Bool Bool | Text String | List [Json] | Object [(String, Json)]

text :: Json -> String
text (Text s) = s
text _ = error "bad input: text is missing"

items :: Json -> [Json]
items (List l) = l
items _ = error "bad input: a list is missing"

member :: String -> Json -> Json
member name (Object o) = fromMaybe (error ("bad input: `" ++ name ++ "` is missing")) (lookup name o)
member _ _ = error "bad input: an object is missing"

readJson :: String -> Json
readJson = fst . value
  where
    value s = case dropWhile isSpace s of
      '"' : r -> let (t, r') = string r in (Text t, r')
      '[' : r -> let (l, r') = many ']' value r in (List l, r')
      '{' : r -> let (l, r') = many '}' pair r in (Object l, r')
      r -> case break (\c -> isSpace c || c `elem` ",]}") r of
        ("null", r') -> (Null, r')
        ("true", r') -> (Bool True, r')
        ("false", r') -> (Bool False, r')
        (n, r') -> (Text n, r')
    pair s = case dropWhile isSpace s of
      '"' : r | (n, r') <- string r, ':' : r'' <- dropWhile isSpace r' -> let (v, rest) = value r'' in ((n, v), rest)
      _ -> error "bad JSON: a name is missing"
    many end one s = case dropWhile isSpace s of
      c : r | c == end -> ([], r)
            | c == ',' -> many end one r
      r@(_ : _) -> let (x, r') = one r; (xs, r'') = many end one r' in (x : xs, r'')
      "" -> error "bad JSON: it ends too early"
    string s = case s of
      '"' : r -> ("", r)
      '\\' : 'u' : a : b : c : d : r -> add (chr (fst (head (readHex [a, b, c, d])))) r
      '\\' : e : r -> add (fromMaybe e (lookup e [('n', '\n'), ('t', '\t'), ('r', '\r'), ('b', '\b'), ('f', '\f')])) r
      c : r -> add c r
      "" -> error "bad JSON: it ends too early"
    add c r = let (t, r') = string r in (c : t, r')
