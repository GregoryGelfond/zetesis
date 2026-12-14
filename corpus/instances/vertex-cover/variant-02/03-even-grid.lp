% Scenario 03: The smallest covers of the square grid of even side.
% @expect sat
% @cost { 8 }
% @count optimal 2
%
% Origin: constructed.
% Scale:  n, the side of the grid. The expectation holds at every even n; the
%         cost and the count are those of n = 4.
% Known:  by argument and by the definition.
% Rests on: instances/hamiltonian-cycle/variant-01/03-even-grid.lp.
%
% Color the cells as a chessboard is: every edge joins the two colors, so
% either color covers, with half the cells. A grid of even side splits into n *
% n / 2 edges without a common end, and each needs a vertex of its own. A cover
% of half the cells is one of the two colors: the grid has a tour (scenario 03
% of the Hamiltonian cycle), of n * n edges, and each chosen cell is on two of
% them, so no edge of the tour has both its ends chosen, and the cover is every
% second cell of the tour.

#include "../../../domains/vertex-cover/variant-02.lp".
#include "../../../shared/graphs/grid.lp".

#const n = 4.
