% Scenario 03: The largest independent sets of the square grid of even side.
% @expect sat
% @cost { -8 }
% @count optimal 2
%
% Origin: constructed.
% Scale:  n, the side of the grid. The expectation holds at every even n; the
%         cost and the count are those of n = 4.
% Known:  by argument and by the definition.
% Rests on: instances/vertex-cover/variant-02/03-even-grid.lp.
%
% The vertices outside a cover are independent, and the other way round. By
% scenario 03 of the vertex cover a smallest cover has half the cells, so a
% largest independent set has the other half: one color of the chessboard.

#include "../../../domains/independent-set/variant-02.lp".
#include "../../../shared/graphs/grid.lp".

#const n = 4.
