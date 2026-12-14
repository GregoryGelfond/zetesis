% Scenario 05: No tour of the Petersen graph.
% @expect unsat
%
% Origin: written.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by clingo alone.
%
% The case of scenario 05 of variant-01, for the encoding by positions.

#include "../../../domains/hamiltonian-cycle/variant-02.lp".
#include "../../../shared/graphs/petersen.lp".

start(o1).
