% Scenario 04: No tour of the square grid of odd side.
% @expect unsat
%
% Origin: constructed, from a count of colors.
% Scale:  k, where the side of the grid is 2k + 1. The expectation holds at
%         every k.
% Known:  by argument.
%
% Color the cells as a chessboard is. A tour alternates between the two colors,
% so it passes through as many cells of one as of the other. A grid of odd side
% has one more cell of the color of its corners.

#include "../../../domains/hamiltonian-cycle/variant-01.lp".
#include "../../../shared/graphs/odd-grid.lp".

#const k = 1.

start((1,1)).
