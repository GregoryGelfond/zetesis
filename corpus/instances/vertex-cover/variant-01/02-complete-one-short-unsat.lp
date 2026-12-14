% Scenario 02: No cover of the complete graph with two vertices left out.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of vertices, two or more. The expectation holds at every
%         such n.
% Known:  by argument and by the definition.
%
% Two vertices left out are joined by an edge that neither end covers.

#include "../../../domains/vertex-cover/variant-01.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

size(n-2).
