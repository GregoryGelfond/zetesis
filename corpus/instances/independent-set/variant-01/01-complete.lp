% Scenario 01: One vertex of the complete graph.
% @expect sat
% @count 6
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count is that of n = 6.
% Known:  by argument and by the definition.
%
% Any single vertex is an independent set: n of them.

#include "../../../domains/independent-set/variant-01.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

size(1).
