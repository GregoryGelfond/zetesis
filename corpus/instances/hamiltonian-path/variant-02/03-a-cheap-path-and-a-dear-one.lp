% Scenario 03: A cheap path and a dear one.
% @expect sat
% @cost { 3 }
% @count optimal 1
% @optimal { next(a,c), next(c,b), next(b,d) }
%
% Origin: written.
% Scale:  fixed, at 4 vertices and 5 edges.
% Known:  by the definition.
%
% Two paths go from a to d through every vertex. The path a, c, b, d takes
% the three edges of cost 1. The path a, b, c, d takes the two edges of cost
% 2 and one of cost 1, so it costs 5.

#include "../../../domains/hamiltonian-path/variant-02.lp".

vertex(a; b; c; d).

edge(a, b, 1; b, c, 1; c, d, 1; a, c, 1; b, d, 1).

cost(a, c, 1; b, c, 1; b, d, 1; a, b, 2; c, d, 2).

start(a).
end(d).
