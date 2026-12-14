% Scenario 03: The square grid needs two colors.
% @expect sat
% @cost { 2 }
% @count optimal 240
%
% Origin: constructed.
% Scale:  n, the side of the grid. The cost holds at every n above 1; the
%         count is that of n = 4.
% Known:  by argument.
% Rests on: instances/graph-colouring/variant-01/05-grid-two-colors.lp.
%
% One color does not do, since the grid has an edge. Two given colors color
% the grid in exactly two ways (scenario 05 of variant-01). The grid of side 4
% has 16 vertices, and so 16 colors, of which two are taken in 16 * 15 / 2 =
% 120 ways: 2 * 120 = 240 colorings use the fewest colors.

#include "../../../domains/graph-colouring/variant-03.lp".
#include "../../../shared/graphs/grid.lp".

#const n = 4.
