import Data.Char
import Text.ParserCombinators.ReadP

word :: ReadP String
word = munch1 isAlpha

int :: ReadP Int
int = read <$> munch1 isDigit

field :: String -> ReadP a -> ReadP a
field label p = string label *> p <* char '\n'

params :: ReadP (String, Int, Int)
params =
  (,,)
    <$> field "Seed: " word
    <*> field "Password start: " int
    <*> field "Password length: " int
    <* skipSpaces
    <* eof

parseInput :: String -> (String, Int, Int)
parseInput s = case readP_to_S params s of
  [(ps, "")] -> ps
  _ -> error "parse failed"

step :: String -> Int -> String
step s n = s ++ s'
  where
    s' = reverse (take n (drop (n - 1) s))

extend :: String -> Int -> String
extend s j = s'
  where
    (s', _) = until ((>= j) . length . fst) (\(s, n) -> (step s (n + 1), n + 1)) (s, 0)

blockOf :: Int -> Int -> Int
blockOf len p = fst (head [(i, len + (i * (i + 1)) `div` 2) | i <- [1 ..], len + (i * (i + 1)) `div` 2 > p])

charAt :: String -> Int -> Char
charAt seed p
  | p < len = seed !! p
  | otherwise = charAt seed (2 * n - 2 - j)
  where
    len = length seed
    n = blockOf len p
    j = p - (len + ((n - 1) * n) `div` 2)

main :: IO ()
main = do
  (s, i, l) <- parseInput <$> readFile "08.txt"
  let s' = extend s (i + l)
  let result1 = take l (drop (i - 1) s')
  print result1

  let i' = i + 100000000000000
  let result2 = map (charAt s) [i' - 1 .. i' + l - 2]
  print result2
