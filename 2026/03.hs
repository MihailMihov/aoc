parse :: Char -> Bool
parse '#' = True
parse _ = False

type Point a = (a, a)

next :: (Num a) => (a, a) -> (a, a) -> (a, a)
next (x0, y0) (x1, y1) = (x1 + dy, y1 - dx)
  where
    dx = x1 - x0
    dy = y1 - y0

main :: IO ()
main = do
  lines <- lines <$> readFile "03.txt"

  let grid = map (map parse) lines
  let sizes = [1 .. ((length grid) - 1)]
  let xs = [0 .. ((length grid) - 1)]
  let xy = [(x, y) | x <- xs, y <- xs]
  let squares = [(x, y, s) | (x, y) <- xy, s <- sizes, grid !! x !! y, x + s < length grid, y + s < length grid, grid !! (x + s) !! y, grid !! x !! (y + s), grid !! (x + s) !! (y + s)]

  print (length squares)

  let xy = [(x, y) | x <- xs, y <- xs, grid !! x !! y]
  let squares = [(xy0, xy1, (x2, y2), (x3, y3)) | xy0 <- xy, xy1 <- xy, xy0 < xy1, let (x2, y2) = next xy0 xy1, let (x3, y3) = next xy1 (x2, y2), 0 <= x2, x2 < (length grid), 0 <= y2, y2 < (length grid), 0 <= x3, x3 < (length grid), 0 <= y3, y3 < (length grid), grid !! x2 !! y2, grid !! x3 !! y3, xy0 < (x2, y2), xy0 < (x3, y3)]

  print (length squares)
