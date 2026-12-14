% Scenario 01: One vertex dominates the complete graph.
% @expect sat
% @count 6
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count is that of n = 6.
% Known:  by argument and by the definition.
%
% Any one vertex is joined to all the others: n dominating sets of one vertex.

#include "../../../domains/dominating-set/variant-01.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

size(1).
