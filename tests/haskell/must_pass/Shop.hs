module Shop where

import Control.Monad (when)
import Data.IORef
import System.IO (isEOF)

data Box = Box {width :: Int, height :: Int}

data Payment = Card | Cash deriving (Eq, Show)

data Order = Order
  { n :: Int, huge :: Integer, x :: Double, flag :: Bool, kind :: Payment, xs :: [Double], pair :: (Int, Bool), note :: Maybe Int
  }

applyDiscount :: Int -> Int -> Int
applyDiscount price off = max 0 (price - off)

half :: Double -> Double
half v = v / 2

kindOf :: Double -> String
kindOf v
  | isNaN v = "nan"
  | isInfinite v = "infinite"
  | isNegativeZero v = "minus zero"
  | otherwise = "finite"

following :: Integer -> Integer
following = (+ 1)

total :: [Int] -> Int
total = sum

area :: Box -> Int
area box = width box * height box

greeting :: Maybe String -> String
greeting = maybe "Hello" ("Hello, " ++)

-- | Empties the list that it was given.
drain :: IORef [Int] -> IO Int
drain items = length <$> readIORef items <* writeIORef items []

noisy :: Int -> IO Int
noisy v = do
  putStrLn "to standard output"
  putStrLn "{}"
  end <- isEOF
  pure (if end then v else -1)

divide :: Int -> Int -> Int
divide = quot

swap :: (a, b) -> (b, a)
swap (a, b) = (b, a)

spend :: Int -> Int -> Int
spend balance amount = balance - amount

withdraw :: Int -> IO Int
withdraw amount = do
  when (amount > 100) (ioError (userError "too much"))
  pure (100 - amount)
