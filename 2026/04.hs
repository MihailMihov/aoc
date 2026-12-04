import Data.List (find, nub)
import Data.Maybe (fromJust)

check :: (String, Int) -> Bool
check (s, l)
  | l < 1 = False
  | otherwise = result == nub result
  where
    result = map fst (nub (map (\(i, c) -> (i `mod` l, c)) (filter ((/= '?') . snd) (zip [0 ..] s))))

main :: IO ()
main = do
  barcodes <- lines <$> readFile "04.txt"

  let pairs = map (\b -> [(b, l) | l <- [1 .. (length b + 1)]]) barcodes
  let results = map (snd . fromJust . find check) pairs

  print (sum results)

  let barcode = concat barcodes
  let pairs = [(barcode, l) | l <- [1 .. (length barcode + 1)]]
  let result = snd (fromJust (find check pairs))

  print result
