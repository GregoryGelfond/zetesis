% Scenario 02: The largest independent sets of a cycle of odd length.
% @expect sat
% @cost { -2 }
% @count optimal 5
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every odd n;
%         the cost and the count are those of n = 5.
% Known:  by argument and by the definition.
% Rests on: instances/independent-set/variant-01/03-odd-cycle.lp,
%           instances/independent-set/variant-01/04-odd-cycle-one-more-unsat.lp.
%
% Scenarios 03 and 04 of variant-01 together: (n - 1) / 2 vertices, never one
% more.

#include "../../../domains/independent-set/variant-02.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.
