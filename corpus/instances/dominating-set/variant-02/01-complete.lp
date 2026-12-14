% Scenario 01: The smallest dominating sets of the complete graph.
% @expect sat
% @cost { 1 }
% @count optimal 6
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count is that of n = 6.
% Known:  by argument and by the definition.
% Rests on: instances/dominating-set/variant-01/01-complete.lp.
%
% Scenario 01 of variant-01: one vertex does, and none is not enough.

#include "../../../domains/dominating-set/variant-02.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.
