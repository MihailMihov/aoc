import Data.List (sortOn)
import Data.Map.Strict qualified as Map
import Data.Ord (Down (..))

main :: IO ()
main = do
  xs <- (map read . words) <$> readFile "01.txt" :: IO [Int]
  let counts = Map.fromListWith (+) [(x, 1) | x <- xs]
  let pairs = Map.toList counts
  let top = take 3 (sortOn (Down . snd) pairs)
  let bottom = take 3 (sortOn snd pairs)

  print (product (map fst top))
  print (product (map fst bottom))
