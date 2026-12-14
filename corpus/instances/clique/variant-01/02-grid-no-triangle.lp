% Scenario 02: No triangle in the square grid.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the side of the grid. The expectation holds at every n.
% Known:  by argument and by the definition.
%
% A grid can be colored with two colors, and a triangle needs three. So the
% grid has no three vertices that are pairwise joined.

#include "../../../domains/clique/variant-01.lp".
#include "../../../shared/graphs/grid.lp".

#const n = 4.

size(3).
