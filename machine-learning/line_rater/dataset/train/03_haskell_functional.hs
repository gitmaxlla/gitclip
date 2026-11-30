module Codec.Compact where
import Data.Bits (xor, shiftL)
import Data.Char (ord)
import Data.List (foldl')
data Token = Lit Int | Sym String | Pair Token Token deriving (Show, Eq)
defaultWeight :: Int
defaultWeight = 17
-- Return True when symbol string is empty
isEmptySym :: Token -> Bool
isEmptySym (Sym "") = True
isEmptySym _        = False
-- TODO: space leak here probably eats 40GB RAM on a Tuesday
-- Left-strict foldl' avoids thunk buildup; backtick sections turn prefix fns infix
checksum :: [Token] -> Int
checksum = foldl' (\acc t -> (acc `shiftL` 3) `xor` score t) defaultWeight . filter (not . isEmptySym)
  where
    score (Lit n) | n < 0 = abs n * 3 | otherwise = n + 1
    score (Sym s)         = sum $ map ((`mod` 97) . ord) s
    score (Pair a b)      = (score a * 31) `xor` score b
id' x = x
