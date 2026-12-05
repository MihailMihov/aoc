import Data.Char (isDigit)
import Data.IntSet qualified as IntSet
import Data.List (nub)
import Numeric (showOct)
import Text.ParserCombinators.ReadP

data Button
  = Append Int
  | Mul Int
  | Div Int
  | Replace Char Char
  | Oct
  | Bksp
  deriving (Show)

number :: ReadP Int
number = read <$> munch1 isDigit

digit :: ReadP Char
digit = satisfy isDigit

button :: ReadP Button
button =
  between (char '[') (char ']') $
    choice
      [ Append <$> number,
        Mul <$> (char '*' *> number),
        Div <$> (char '/' *> number),
        Replace <$> digit <* string "->" <*> digit,
        Oct <$ string "oct",
        Bksp <$ string "bksp"
      ]

buttons :: ReadP [Button]
buttons = sepBy button skipSpaces <* skipSpaces <* eof

parseInput :: String -> [Button]
parseInput s = case readP_to_S buttons s of
  [(bs, "")] -> bs
  other -> error "parse failed"

apply :: Button -> Int -> Int
apply (Append a) n = n * 10 + a
apply (Mul a) n = n * a
apply (Div a) n = n `div` a
apply (Replace a b) n = read (map (\h -> if h == a then b else h) (show n))
apply Oct n = read (showOct n "")
apply Bksp n = n `div` 10

bfs1 :: [Button] -> Int -> IntSet.IntSet
bfs1 bs depth = go IntSet.empty [(0, 0)]
  where
    go s [] = s
    go s ((i, d) : q) = go (s `IntSet.union` IntSet.fromList (map fst next)) (q ++ next)
      where
        next = [(apply b i, d + 1) | d + 1 <= depth, b <- bs, not (IntSet.member (apply b i) s)]

bfs2 :: [Button] -> IntSet.IntSet
bfs2 bs = go IntSet.empty [0]
  where
    go s [] = s
    go s (i : q) = go (s `IntSet.union` IntSet.fromList next) (q ++ next)
      where
        next = [apply b i | b <- bs, not (IntSet.member (apply b i) s), apply b i < 10000]

main :: IO ()
main = do
  bs <- parseInput <$> readFile "05.txt"

  let numbers = bfs1 bs 3
  print (IntSet.foldl' (+) 0 numbers)

  let numbers = bfs2 bs
  print (IntSet.foldl' (+) 0 numbers)
