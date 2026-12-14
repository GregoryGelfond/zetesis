% Scenario 01: The tours of the complete graph.
% @expect sat
% @count 120
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count is that of n = 6.
% Known:  by argument.
%
% In the complete graph every two vertices are joined, so from the start the
% tour may visit the other n - 1 vertices in any order: (n - 1)! tours.

#include "../../../domains/hamiltonian-cycle/variant-01.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

start(1).
