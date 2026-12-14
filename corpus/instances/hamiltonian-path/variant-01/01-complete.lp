% Scenario 01: The paths through the complete graph.
% @expect sat
% @count 24
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count is that of n = 6.
% Known:  by argument.
%
% In the complete graph every two vertices are joined, so between the start
% and the end the path may visit the other n - 2 vertices in any order:
% (n - 2)! paths.

#include "../../../domains/hamiltonian-path/variant-01.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

start(1).
end(n).
