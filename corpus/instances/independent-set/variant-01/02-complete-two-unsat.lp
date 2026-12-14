% Scenario 02: No two independent vertices in the complete graph.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every n.
% Known:  by argument and by the definition.
%
% Any two vertices of the complete graph are joined.

#include "../../../domains/independent-set/variant-01.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

size(2).
