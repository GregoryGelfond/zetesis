% Scenario 04: No path between opposite corners of a grid of even side.
% @expect unsat
%
% Origin: constructed, from a count of colors.
% Scale:  n, the side of the grid. The expectation holds at every even n
%         from 2 on.
% Known:  by argument.
%
% Color the cells as a chessboard is. A path alternates between the two
% colors, and a grid of even side has an even number of cells, so the two ends
% of a path through all of them differ in color. Opposite corners have the
% same color.

#include "../../../domains/hamiltonian-path/variant-01.lp".
#include "../../../shared/graphs/grid.lp".

#const n = 4.

start((1,1)).
end((n,n)).
