% Scenario 03: No triangle in a cycle of four or more vertices.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every n above 3.
% Known:  by argument and by the definition.
%
% In a cycle each vertex is joined to its two neighbors only. Three vertices
% that are pairwise joined would be a cycle of length three.

#include "../../../domains/clique/variant-01.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

size(3).
