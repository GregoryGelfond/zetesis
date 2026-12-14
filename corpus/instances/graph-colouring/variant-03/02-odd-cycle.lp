% Scenario 02: A cycle of odd length needs three colors.
% @expect sat
% @cost { 3 }
% @count optimal 300
%
% Origin: constructed.
% Scale:  n, the number of vertices. The cost holds at every odd n from 3 on;
%         the count is that of n = 5.
% Known:  by argument.
% Rests on: instances/graph-colouring/variant-01/04-odd-cycle-two-colors.lp.
%
% Two colors do not color a cycle of odd length (scenario 04 of variant-01).
% Three do: two of them alternate, and the last vertex takes the third.
%
% The count. With three colors a line of k vertices has 3 * 2^(k-1) colorings,
% since each vertex after the first avoids the color of the one before it.
% Those in which the two ends differ are the colorings of the cycle of k
% vertices. Those in which the two ends agree are the colorings of the cycle
% of k - 1 vertices, the two ends taken as one vertex. A triangle has 6
% colorings, so a cycle of four has 24 - 6 = 18, and a cycle of five has 48 -
% 18 = 30. None of these 30 leaves a color out, since two colors do not do.
% There are five colors, one for each vertex, and three of them are taken in
% 10 ways: 10 * 30 = 300 colorings use the fewest colors.

#include "../../../domains/graph-colouring/variant-03.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.
