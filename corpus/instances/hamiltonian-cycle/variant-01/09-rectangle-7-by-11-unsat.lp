% Scenario 09: No tour of the grid of 7 rows and 11 columns.
% @expect unsat
%
% Origin: constructed, from a count of colors.
% Scale:  rows and columns. The expectation holds whenever both are odd.
% Known:  by argument.
%
% Color the cells as a chessboard is. A tour alternates between the two colors,
% so it passes through as many cells of one as of the other. With an odd number
% of rows and of columns the grid has an odd number of cells, one more of the
% color of its corners.
%
% The grid is not square so that its size can grow in small steps: one more
% pair of columns, and not one more pair of rows and of columns.

#include "../../../domains/hamiltonian-cycle/variant-01.lp".
#include "../../../shared/graphs/rectangle.lp".

#const rows = 7.
#const columns = 11.

start((1,1)).
