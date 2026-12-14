% Scenario 06: The even subgraphs of the grid.
% @expect sat
% @count 512
%
% Origin: constructed.
% Scale:  n, the side of the grid. The count is that of n = 4.
% Known:  by argument.
% Rests on: instances/tseitin/variant-01/01-petersen-all-even.lp.
%
% As in scenario 01: the grid has 2 n (n - 1) edges and a spanning tree has
% all but (n - 1) squared of them, 9 at n = 4.

#include "../../../domains/tseitin/variant-01.lp".
#include "../../../shared/graphs/grid.lp".

#const n = 4.
