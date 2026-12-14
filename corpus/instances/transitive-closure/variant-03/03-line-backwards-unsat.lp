% Scenario 03: No way back along a line.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every n.
% Known:  by argument and by the definition.
%
% The first vertex must be reachable from the last. Every edge leads to a
% greater vertex, so no path leads from n to 1, whatever is kept.

#include "../../../domains/transitive-closure/variant-03.lp".
#include "../../../shared/graphs/line.lp".

#const n = 5.

wanted(n, 1).
