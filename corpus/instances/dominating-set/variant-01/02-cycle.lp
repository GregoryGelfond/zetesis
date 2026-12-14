% Scenario 02: A dominating set of a cycle.
% @expect sat
% @count 5
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every n; the
%         count is that of n = 5.
% Known:  by argument and by the definition.
%
% A vertex dominates itself and its two neighbors, so every third vertex round
% the cycle will do: n / 3 vertices, rounded up. At n = 5 that is two vertices.
% Two that are not neighbors dominate all five; two neighbors leave out the
% vertex opposite them. The cycle has five pairs of vertices that are not
% neighbors.

#include "../../../domains/dominating-set/variant-01.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

size((n+2)/3).
