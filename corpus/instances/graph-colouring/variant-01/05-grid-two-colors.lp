% Scenario 05: The square grid with two colors.
% @expect sat
% @count 2
%
% Origin: constructed.
% Scale:  n, the side of the grid. The expectation holds at every n.
% Known:  by argument.
%
% A grid is colored as a chessboard is. The color of one cell fixes all the
% others, so there are exactly two colorings.

#include "../../../domains/graph-colouring/variant-01.lp".
#include "../../../shared/graphs/grid.lp".

#const n = 4.

color(1..2).
