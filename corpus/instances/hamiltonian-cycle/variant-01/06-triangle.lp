% Scenario 06: The two tours of a triangle.
% @expect sat
% @count 2
% @answer-set { next(1,2), next(2,3), next(3,1) }
% @answer-set { next(1,3), next(3,2), next(2,1) }
%
% Origin: constructed.
% Scale:  fixed, at 3 vertices and 3 edges.
% Known:  by argument and by the definition.
%
% Three vertices, every two joined. From the start the tour goes to either of
% the other two, then to the last and back to the start: two tours, the one
% cycle of the triangle in its two directions.

#include "../../../domains/hamiltonian-cycle/variant-01.lp".

vertex(1..3).
edge(1, 2, 1; 2, 3, 1; 3, 1, 1).
start(1).
