% Scenario 03: The smallest dominating sets of the square grid of side 4.
% @expect sat
% @cost { 4 }
% @count optimal 2
%
% Origin: constructed.
% Scale:  n, the side of the grid. The cost and the count are those of n = 4.
% Known:  by argument and by the definition.
%
% A cell dominates itself and at most four neighbors, so sixteen cells need
% four. A corner is dominated by itself or by one of its two neighbors, and no
% cell does that for two corners, so each of four cells serves one corner. A
% corner dominates three cells and a neighbor of a corner four, and four cells
% must dominate sixteen: each is a neighbor of a corner, and no cell is
% dominated twice. The choice at one corner then fixes the rest: the cells
% (1,2), (2,4), (4,3) and (3,1), or their mirror image (2,1), (4,2), (3,4) and
% (1,3).

#include "../../../domains/dominating-set/variant-02.lp".
#include "../../../shared/graphs/grid.lp".

#const n = 4.
