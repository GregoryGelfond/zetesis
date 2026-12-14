% Scenario 03: No path round a cycle between two vertices that are not joined.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every n above 3.
% Known:  by argument and by the definition.
%
% A path through every vertex of a cycle has n - 1 of the n edges, and its
% ends are the ends of the edge it leaves out. In a cycle of four or more
% vertices the first vertex and the third are not joined.

#include "../../../domains/hamiltonian-path/variant-01.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

start(1).
end(3).
