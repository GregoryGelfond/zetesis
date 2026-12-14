% Scenario 03: The largest cliques of the square grid.
% @expect sat
% @cost { -2 }
% @count optimal 24
%
% Origin: constructed.
% Scale:  n, the side of the grid. The cost holds at every n above 1; the
%         count is that of n = 4.
% Known:  by argument and by the definition.
% Rests on: instances/clique/variant-01/02-grid-no-triangle.lp.
%
% A grid has no three vertices that are pairwise joined (scenario 02 of
% variant-01). So its largest cliques are its edges: n - 1 in each of the n
% rows and as many in each of the n columns, 2 * n * (n - 1) in all.

#include "../../../domains/clique/variant-02.lp".
#include "../../../shared/graphs/grid.lp".

#const n = 4.
