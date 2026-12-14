% Scenario 06: The complete graph with as many colors as vertices.
% @expect sat
% @count 720
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count is that of n = 6.
% Known:  by argument.
%
% With n colors each vertex of the complete graph takes a color of its own, and
% every such assignment is a coloring: there are n! of them.

#include "../../../domains/graph-colouring/variant-01.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

color(1..n).
