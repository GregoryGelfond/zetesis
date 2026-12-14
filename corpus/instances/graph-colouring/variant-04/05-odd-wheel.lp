% Scenario 05: A cycle of odd length with a hub needs four colors.
% @expect sat
% @cost { 4 }
% @count optimal 5
%
% Origin: constructed.
% Scale:  n, the number of vertices of the cycle. The cost holds at every odd
%         n from 3 on; the count is that of n = 5.
% Known:  by argument.
% Rests on: instances/graph-colouring/variant-03/05-odd-wheel.lp,
%           instances/graph-colouring/variant-04/02-odd-cycle.lp.
%
% The case of scenario 05 of variant-03. The cycle has its five colorings of
% scenario 02. The hub is the last vertex in the order, since a name comes
% after every number, and it takes the fourth color.

#include "../../../domains/graph-colouring/variant-04.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

vertex(hub).

edge(hub, V, 1) :- V = 1 .. n.
