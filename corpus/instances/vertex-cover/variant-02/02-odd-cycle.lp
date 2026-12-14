% Scenario 02: The smallest covers of a cycle of odd length.
% @expect sat
% @cost { 3 }
% @count optimal 5
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every odd n;
%         the cost and the count are those of n = 5.
% Known:  by argument and by the definition.
% Rests on: instances/vertex-cover/variant-01/03-odd-cycle.lp,
%           instances/vertex-cover/variant-01/04-odd-cycle-one-short-unsat.lp.
%
% Scenarios 03 and 04 of variant-01 together: (n + 1) / 2 vertices cover, one
% fewer do not.

#include "../../../domains/vertex-cover/variant-02.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.
