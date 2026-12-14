% Scenario 06: The two tours of a triangle.
% @expect sat
% @count 2
% @answer-set { next(1,2), next(2,3), next(3,1) }
% @answer-set { next(1,3), next(3,2), next(2,1) }
%
% Origin: constructed.
% Scale:  fixed, at 3 vertices and 3 edges.
% Known:  by argument and by the definition.
% Rests on: instances/hamiltonian-cycle/variant-01/06-triangle.lp.
%
% The tours of scenario 06 of variant-01. The start is first, and the other two
% vertices take the second and the third positions in either order; every two
% vertices are joined, so both orders are tours.

#include "../../../domains/hamiltonian-cycle/variant-02.lp".

vertex(1..3).
edge(1, 2, 1; 2, 3, 1; 3, 1, 1).
start(1).
