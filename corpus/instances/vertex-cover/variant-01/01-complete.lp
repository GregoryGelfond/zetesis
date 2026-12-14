% Scenario 01: A cover of the complete graph.
% @expect sat
% @count 6
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count is that of n = 6.
% Known:  by argument and by the definition.
%
% All vertices but one cover every edge of the complete graph, and any one may
% be left out: n covers of n - 1 vertices.

#include "../../../domains/vertex-cover/variant-01.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

size(n-1).
