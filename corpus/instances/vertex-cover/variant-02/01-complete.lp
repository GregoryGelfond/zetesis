% Scenario 01: The smallest covers of the complete graph.
% @expect sat
% @cost { 5 }
% @count optimal 6
%
% Origin: constructed.
% Scale:  n, the number of vertices. The cost and the count are those of
%         n = 6.
% Known:  by argument and by the definition.
% Rests on: instances/vertex-cover/variant-01/01-complete.lp,
%           instances/vertex-cover/variant-01/02-complete-one-short-unsat.lp.
%
% Scenarios 01 and 02 of variant-01 together: n - 1 vertices cover, n - 2 do
% not.

#include "../../../domains/vertex-cover/variant-02.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.
