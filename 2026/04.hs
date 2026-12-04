import Data.IntMap.Strict qualified as IntMap

hasPeriod :: String -> Int -> Bool
hasPeriod s l = go IntMap.empty (zip [0 ..] s)
  where
    go _ [] = True
    go seen ((i, c) : rest)
      | c == '?' = go seen rest
      | otherwise = case IntMap.lookup r seen of
          Just c' -> c == c' && go seen rest
          Nothing -> go (IntMap.insert r c seen) rest
      where
        r = i `mod` l

period :: String -> Int
period s = until (hasPeriod s) (+ 1) 1

main :: IO ()
main = do
  barcodes <- lines <$> readFile "04.txt"

  let results = map period barcodes

  print (sum results)

  let barcode = concat barcodes
  let result = period barcode

  print result
