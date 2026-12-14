% Scenario 02: As many holes as pigeons.
% @expect sat
% @count 6
% @answer-set { in(1,1), in(2,2), in(3,3) }
%
% Origin: constructed, by counting the ways to pair pigeons with holes.
% Scale:  n, the number of pigeons and of holes. The count, n factorial, is
%         that of n = 3.
% Known:  by argument and by the definition.
% Rests on: instances/pigeonhole/variant-01/02-a-hole-each.lp.
%
% The case of scenario 02 of variant-01. There every placing puts each pigeon
% in exactly one hole, which is what variant-02 asks, and every pairing of the
% pigeons with the holes keeps the rules of both. So the placings are the
% same: n!, 6 at n = 3.

#include "../../../domains/pigeonhole/variant-02.lp".

#const n = 3.

pigeon(1..n).
hole(1..n).
