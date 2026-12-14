% Scenario 02: The one path round a cycle between two neighbors.
% @expect sat
% @count 1
% @answer-set { next(1,2), next(2,3), next(3,4), next(4,5) }
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count holds at every n; the path is
%         that of n = 5.
% Known:  by argument and by the definition.
%
% A path through every vertex of a cycle has n - 1 of the n edges, and its
% ends are the ends of the edge it leaves out. The first vertex and the last
% are joined, so the path from one to the other goes the long way round.

#include "../../../domains/hamiltonian-path/variant-01.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

start(1).
end(n).
