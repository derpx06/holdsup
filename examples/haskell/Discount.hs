module Discount where

applyDiscount :: Int -> Int -> Int
applyDiscount price off = price - off

applyDiscountFixed :: Int -> Int -> Int
applyDiscountFixed price off = max 0 (price - off)
