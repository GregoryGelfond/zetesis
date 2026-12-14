% Scenario 05: The square grid with two colors.
% @expect sat
% @count 1
%
% Origin: constructed.
% Scale:  n, the side of the grid. The expectation holds at every n.
% Known:  by argument.
% Rests on: instances/graph-colouring/variant-01/05-grid-two-colors.lp.
%
% The case of scenario 05 of variant-01: the chessboard, once.

#include "../../../domains/graph-colouring/variant-02.lp".
#include "../../../shared/graphs/grid.lp".

#const n = 4.

color(1..2).
