% Scenario 02: As many holes as pigeons.
% @expect sat
% @count 6
% @answer-set { in(1,1), in(2,2), in(3,3) }
%
% Origin: constructed, by counting the ways to pair pigeons with holes.
% Scale:  n, the number of pigeons and of holes. The count, n factorial, is
%         that of n = 3.
% Known:  by argument and by the definition.
%
% There are n pigeons and n holes. Count the pairs of a pigeon and a hole the
% pigeon is in: every pigeon is in a hole, so there are n pairs at the least,
% and no hole holds two pigeons, so there are n at the most. So there are
% exactly n: each pigeon is in exactly one hole, and each hole holds exactly
% one pigeon. A placing pairs the pigeons with the holes, and every pairing
% keeps both rules: there are as many answer sets as pairings, n!, which is
% 3 x 2 x 1 = 6 at n = 3.

#include "../../../domains/pigeonhole/variant-01.lp".

#const n = 3.

pigeon(1..n).
hole(1..n).
