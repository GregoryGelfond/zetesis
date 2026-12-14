% Scenario 07: No path from a corner of a grid of odd side to its neighbor.
% @expect unsat
%
% Origin: constructed, from a count of colors.
% Scale:  k, where the side of the grid is 2k + 1. The expectation holds at
%         every k.
% Known:  by argument.
%
% Color the cells as a chessboard is. A grid of odd side has one more cell of
% the color of its corners than of the other color. A path alternates between
% the two, so a path through all the cells begins and ends on the color of the
% corners. The neighbor of a corner has the other color.

#include "../../../domains/hamiltonian-path/variant-01.lp".
#include "../../../shared/graphs/odd-grid.lp".

#const k = 1.

start((1,1)).
end((1,2)).
