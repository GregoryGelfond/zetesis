% Scenario 03: The square grid needs two colors.
% @expect sat
% @cost { 2 }
% @count optimal 1
%
% Origin: constructed.
% Scale:  n, the side of the grid. The expectation holds at every n above 1.
% Known:  by argument.
% Rests on: instances/graph-colouring/variant-03/03-grid.lp.
%
% The case of scenario 03 of variant-03: the chessboard, once, with the first
% color on the first cell.

#include "../../../domains/graph-colouring/variant-04.lp".
#include "../../../shared/graphs/grid.lp".

#const n = 4.
