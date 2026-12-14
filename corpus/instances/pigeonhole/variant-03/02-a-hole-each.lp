% Scenario 02: As many holes as pigeons.
% @expect sat
% @count 1
% @answer-set { in(1,1), in(2,2), in(3,3) }
%
% Origin: constructed, by counting the ways to pair pigeons with holes.
% Scale:  n, the number of pigeons and of holes. The count holds at every n of
%         one or more; the answer set is that of n = 3.
% Known:  by argument and by the definition.
% Rests on: instances/pigeonhole/variant-02/02-a-hole-each.lp.
%
% The placings of scenario 02 of variant-02 pair the pigeons with the holes,
% and the axiom keeps one of them. Pigeon 1 is in hole 1: in a later hole it
% would need a lesser pigeon in the hole before, and there is none. If pigeons
% 1 to k - 1 are in holes 1 to k - 1, pigeon k is in a later hole, and not
% after hole k: there it would need a lesser pigeon in the hole before, which
% is k or later and holds none of them. So every pigeon is in the hole of its
% own number, and that placing keeps the axiom: each pigeon after the first
% has the pigeon before it in the hole before its own.

#include "../../../domains/pigeonhole/variant-03.lp".

#const n = 3.

pigeon(1..n).
hole(1..n).
