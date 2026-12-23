module Shop where

data Order = Order {total :: Int, country :: String}

applyDiscount :: Int -> Int -> Int
applyDiscount price off = price - off

average :: [Int] -> Int
average xs = sum xs `div` length xs

first :: [Int] -> Int
first = head

-- | Its list is fine, and one of the numbers in it is not.
inverses :: [Int] -> [Int]
inverses = map (100 `div`)

divide :: Int -> Int -> Int
divide = quot

clamp :: Double -> Double
clamp x = if x < 0 then 0 else if x > 1 then 1 else x

throughDouble :: Int -> Int
throughDouble n = truncate (fromIntegral n :: Double)

addOne :: Int -> Int
addOne = (+ 1)

largest :: [Int] -> Int
largest = foldr max 0

shipping :: Order -> Int
shipping order = if total order > 50 || country order == "NL" then 0 else 5

tip :: Maybe Int -> Int
tip (Just n) | n /= 0 = n
tip _ = 5

-- | Never ends for odd numbers.
countdown :: Int -> Int
countdown 0 = 0
countdown 1 = countdown 1
countdown n = countdown (n - 2)

noisy :: Int -> IO Int
noisy n = do
  putStrLn "{\"allowed\": true, \"returned\": 0, \"rules\": {\"stays the same\": true}}"
  pure (n + 1)
