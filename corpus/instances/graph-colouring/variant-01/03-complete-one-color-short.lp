% Scenario 03: The complete graph with one color too few.
% @expect unsat
%
% Origin: constructed, from the pigeonhole principle.
% Scale:  n, the number of vertices. The expectation holds at every n.
% Known:  by argument.
%
% In the complete graph every two vertices are joined, so n vertices need n
% colors. With n - 1 colors there is no coloring.

#include "../../../domains/graph-colouring/variant-01.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

color(1..n-1).
