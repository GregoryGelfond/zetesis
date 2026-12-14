% Scenario 07: Two vertices and one edge have no tour.
% @expect unsat
%
% Origin: constructed.
% Scale:  fixed, at 2 vertices and 1 edge.
% Known:  by the definition.
%
% A cycle has three vertices at least. From the start the only way is to the
% other vertex, and the only way back is the same edge, which a tour does not
% use twice.

#include "../../../domains/hamiltonian-cycle/variant-01.lp".

vertex(1..2).
edge(1, 2, 1).
start(1).
