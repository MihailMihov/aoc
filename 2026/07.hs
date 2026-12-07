import Control.Monad
import Data.Char (isAlpha, isDigit)
import Data.Map qualified as Map
import Data.SBV
import Data.Set qualified as Set
import Text.ParserCombinators.ReadP

type Pair = (Int, Int)

data Constraint
  = At String Pair
  | From String Pair String
  | Between String String String
  deriving (Show)

word :: ReadP String
word = munch1 isAlpha

int :: ReadP Int
int = do
  sign <- option id ((id <$ char '+') +++ (negate <$ char '-'))
  sign . read <$> munch1 isDigit

pair :: ReadP (Int, Int)
pair = (,) <$> int <* char ',' <*> int

constraint :: ReadP Constraint
constraint =
  choice
    [ At <$> word <* string " is at " <*> pair,
      From <$> word <* string " is " <*> pair <* string " from " <*> word,
      Between <$> word <* string " is between " <*> word <* string " and " <*> word
    ]

constraints :: ReadP [Constraint]
constraints = sepBy constraint skipSpaces <* skipSpaces <* eof

parseInput :: String -> [Constraint]
parseInput s = case readP_to_S constraints s of
  [(cs, "")] -> cs
  _ -> error "parse failed"

depsOf :: Constraint -> [String]
depsOf c = case c of
  At _ _ -> []
  From _ _ source -> [source]
  Between _ left right -> [left, right]

targetOf :: Constraint -> String
targetOf c = case c of
  At t _ -> t
  From t _ _ -> t
  Between t _ _ -> t

namesOf :: Constraint -> [String]
namesOf c = targetOf c : depsOf c

names :: [Constraint] -> Set.Set String
names cs = Set.fromList (concatMap namesOf cs)

addConstraint :: Map.Map String (SReal, SReal) -> Constraint -> Symbolic ()
addConstraint vars c = case c of
  At t (px, py) -> do
    let (tx, ty) = vars Map.! t
    constrain $ tx .== fromIntegral px
    constrain $ ty .== fromIntegral py
  From t (dx, dy) s -> do
    let (tx, ty) = vars Map.! t
    let (sx, sy) = vars Map.! s
    constrain $ tx .== sx + fromIntegral dx
    constrain $ ty .== sy + fromIntegral dy
  Between t l r -> do
    let (tx, ty) = vars Map.! t
    let (lx, ly) = vars Map.! l
    let (rx, ry) = vars Map.! r
    constrain $ 2 * tx .== lx + rx
    constrain $ 2 * ty .== ly + ry

mkVar :: String -> Symbolic (String, (SReal, SReal))
mkVar n = do
  x <- sReal (n ++ ".x")
  y <- sReal (n ++ ".y")
  return (n, (x, y))

model :: [Constraint] -> Symbolic ()
model cs = do
  vars <- Map.fromList <$> mapM mkVar (Set.toList (names cs))
  mapM_ (addConstraint vars) cs

main :: IO ()
main = do
  cs <- parseInput <$> readFile "07.txt"

  result <- sat (model cs)
  print (getModelValue "SHOVEL.x" result :: Maybe AlgReal, getModelValue "SHOVEL.y" result :: Maybe AlgReal)
  print (getModelValue "X.x" result :: Maybe AlgReal, getModelValue "X.y" result :: Maybe AlgReal)
