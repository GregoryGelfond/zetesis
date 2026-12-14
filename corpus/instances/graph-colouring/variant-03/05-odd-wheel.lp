% Scenario 05: A cycle of odd length with a hub needs four colors.
% @expect sat
% @cost { 4 }
% @count optimal 1800
%
% Origin: constructed.
% Scale:  n, the number of vertices of the cycle. The cost holds at every odd
%         n from 3 on; the count is that of n = 5.
% Known:  by argument.
% Rests on: instances/graph-colouring/variant-03/02-odd-cycle.lp.
%
% The hub is joined to every vertex of the cycle, so no vertex of the cycle
% has the hub's color, and the cycle needs three colors more (scenario 02).
% There are six colors, one for each vertex. The hub takes one of them. The
% cycle is then colored with three of the five colors left, in 300 ways
% (scenario 02): 6 * 300 = 1800 colorings use the fewest colors.

#include "../../../domains/graph-colouring/variant-03.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

vertex(hub).

edge(hub, V, 1) :- V = 1 .. n.
