% Scenario 04: One hole too few for twelve pigeons.
% @expect unsat
%
% Origin: constructed, from the pigeonhole principle.
% Scale:  n, the number of pigeons. The expectation holds at every n of one
%         or more.
% Known:  by argument and by the definition.
%
% There are n pigeons and n - 1 holes. Count the pairs of a pigeon and a hole
% the pigeon is in. Every pigeon is in a hole, so each pigeon makes one pair at
% the least, and there are n pairs at the least. No hole holds two pigeons, so
% each hole makes one pair at the most, and there are n - 1 pairs at the most.
% No count is both, so no placing keeps both rules, and there is no answer
% set: that is the pigeonhole principle.
%
% The case of scenario 01 at n = 12, a size fixed for the batch `panel`.

#include "../../../domains/pigeonhole/variant-01.lp".

#const n = 12.

pigeon(1..n).
hole(1..n-1).
