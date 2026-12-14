% Scenario 04: No cover of a cycle of odd length with one vertex fewer.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every odd n.
% Known:  by argument and by the definition.
%
% A vertex covers two edges, so (n - 1) / 2 vertices cover at most n - 1 of
% the n edges.

#include "../../../domains/vertex-cover/variant-01.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

size((n-1)/2).
