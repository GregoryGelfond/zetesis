% Scenario 01: The largest independent sets of the complete graph.
% @expect sat
% @cost { -1 }
% @count optimal 6
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count is that of n = 6.
% Known:  by argument and by the definition.
% Rests on: instances/independent-set/variant-01/01-complete.lp,
%           instances/independent-set/variant-01/02-complete-two-unsat.lp.
%
% Scenarios 01 and 02 of variant-01 together: one vertex, never two.

#include "../../../domains/independent-set/variant-02.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.
