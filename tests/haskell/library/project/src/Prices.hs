module Prices where

discounted :: Int -> Int -> Int
discounted price off = max 0 (price - off)
