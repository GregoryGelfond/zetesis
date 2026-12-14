% Scenario 06: The one cycle of a triangle.
% @expect sat
% @count 1
% @answer-set { next(1,2), next(2,3), next(3,1) }
%
% Origin: constructed.
% Scale:  fixed, at 3 vertices and 3 edges.
% Known:  by argument and by the definition.
% Rests on: instances/hamiltonian-cycle/variant-01/06-triangle.lp.
%
% The two tours of scenario 06 of variant-01 are one cycle in its two
% directions. The axiom keeps the tour that leaves the start, 1, for the lesser
% of its two neighbors on the cycle, 2.

#include "../../../domains/hamiltonian-cycle/variant-03.lp".

vertex(1..3).
edge(1, 2, 1; 2, 3, 1; 3, 1, 1).
start(1).
