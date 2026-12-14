% Scenario 05: The even subgraphs of a wall of bricks.
% @expect sat
% @count 512
%
% Origin: constructed.
% Scale:  n, the side of the wall, an even number from 4 on. The count is that
%         of n = 4.
% Known:  by argument.
% Rests on: instances/tseitin/variant-01/01-petersen-all-even.lp.
%
% As in scenario 01 of variant-01: the wall has 3 n squared / 2 edges, and a
% spanning tree has all but n squared / 2 + 1 of them, 9 at n = 4.

#include "../../../domains/tseitin/variant-03.lp".
#include "../../../shared/graphs/brick-wall.lp".

#const n = 4.
