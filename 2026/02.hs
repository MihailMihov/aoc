count :: (Eq a) => a -> [a] -> Int
count a = length . filter (== a)

solve :: String -> Int
solve xs = fst (head result)
  where
    z = zip [0 ..] (cycle "roygbv")
    f = \acc x -> dropWhile ((/= x) . snd) (tail acc)
    result = foldl f z xs

main :: IO ()
main = do
  xs <- takeWhile (/= '\n') <$> readFile "02.txt"

  let optimalXs = concatMap (\c -> replicate (count c xs) c) "rvbgyo"

  print (solve xs)
  print (solve optimalXs)
