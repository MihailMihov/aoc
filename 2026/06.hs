import Data.Bifunctor
import Data.Char (isDigit)
import Data.IntMap.Strict qualified as IntMap
import Data.Maybe (fromJust)
import Data.Set qualified as Set
import Text.ParserCombinators.ReadP

number :: ReadP Int
number = read <$> munch1 isDigit

light :: ReadP (Int, [Int])
light = (,) <$> number <* char '-' <*> sepBy number (char ',')

lights :: ReadP [(Int, [Int])]
lights = sepBy light skipSpaces <* skipSpaces <* eof

parseInput :: String -> [(Int, [Int])]
parseInput s = case readP_to_S lights s of
  [(ls, "")] -> ls
  _ -> error "parse failed"

mkMap :: [(Int, [Int])] -> IntMap.IntMap [Int]
mkMap ls = IntMap.fromListWith (++) [p | (i, js) <- ls, j <- js, p <- [(i, [j]), (j, [i])]]

distancesFrom :: IntMap.IntMap [Int] -> Int -> IntMap.IntMap Int
distancesFrom m l = go (IntMap.singleton l 0) [l]
  where
    go ds [] = ds
    go ds (p : q) = go (ds `IntMap.union` IntMap.fromList next) (q ++ map fst next)
      where
        d = fromJust (IntMap.lookup p ds)
        next = [(j, d + 1) | j <- IntMap.findWithDefault [] p m, not (IntMap.member j ds)]

reachableFrom :: (Int, Int) -> Int -> Set.Set (Int, Int)
reachableFrom (x, y) d = Set.fromList [p | dx <- [0 .. d], let dy = d - dx, p <- [(x + dx, y + dy), (x - dx, y + dy), (x + dx, y - dy), (x - dx, y - dy)]]

possibleCoordsWithCtx :: IntMap.IntMap [Int] -> IntMap.IntMap (Int, Int) -> Int -> Set.Set (Int, Int)
possibleCoordsWithCtx l m p = foldl1 Set.intersection reachables
  where
    distancesFromP = distancesFrom l p
    ds = map (fromJust . flip IntMap.lookup distancesFromP . fst) (IntMap.toList m)
    reachables = zipWith reachableFrom (map snd (IntMap.toList m)) ds

dist :: (Int, Int) -> (Int, Int) -> Int
dist (x0, y0) (x1, y1) = abs (x1 - x0) + abs (y1 - y0)

main :: IO ()
main = do
  ls <- parseInput <$> readFile "06.txt"

  let lightMap = mkMap ls
  let counts = map (Data.Bifunctor.second length) (IntMap.toList lightMap)
  let corners = map fst (filter (\t -> snd t == 2) counts)
  let distancesFromCorners = map (distancesFrom lightMap) corners
  let result1 = foldl1 Set.intersection (map (Set.fromList . IntMap.toList) distancesFromCorners)
  print (map fst (Set.toList result1))

  let ctx = IntMap.fromList [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]
  let corner0 = Set.toList (possibleCoordsWithCtx lightMap ctx (corners !! 0))
  let corner1 = Set.toList (possibleCoordsWithCtx lightMap ctx (corners !! 1))
  let result = [(c0, c1) | c0 <- corner0, c1 <- corner1, dist c0 c1 == 40, snd c0 == snd c1]
  print result

  let ctx' = IntMap.fromList [(1, (47, 30)), (2, (29, 59)), (3, (56, 35)), (4, (20, 66)), (597, (60, 66))]
  print (Set.toList (possibleCoordsWithCtx lightMap ctx' 2026))
