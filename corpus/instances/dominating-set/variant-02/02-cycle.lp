% Scenario 02: The smallest dominating sets of a cycle.
% @expect sat
% @cost { 2 }
% @count optimal 5
%
% Origin: constructed.
% Scale:  n, the number of vertices. The cost and the count are those of
%         n = 5.
% Known:  by argument and by the definition.
% Rests on: instances/dominating-set/variant-01/02-cycle.lp,
%           instances/dominating-set/variant-01/03-cycle-one-short-unsat.lp.
%
% Scenarios 02 and 03 of variant-01 together: n / 3 vertices rounded up, never
% fewer.

#include "../../../domains/dominating-set/variant-02.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.
