% Scenario 05: No tour of the Petersen graph.
% @expect unsat
%
% Origin: written.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by clingo alone.
%
% Every vertex of the Petersen graph has three neighbors, and yet no cycle
% passes through all ten of its vertices.

#include "../../../domains/hamiltonian-cycle/variant-01.lp".
#include "../../../shared/graphs/petersen.lp".

start(o1).
