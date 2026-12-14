% Scenario 01: The complete graph needs a color for each vertex.
% @expect sat
% @cost { 6 }
% @count optimal 1
% @optimal { colored(1,1), colored(2,2), colored(3,3), colored(4,4),
%            colored(5,5), colored(6,6) }
%
% Origin: constructed, from the pigeonhole principle.
% Scale:  n, the number of vertices. The count holds at every n; the cost and
%         the coloring are those of n = 6.
% Known:  by argument.
% Rests on: instances/graph-colouring/variant-03/01-complete.lp.
%
% The case of scenario 01 of variant-03: its n! colorings are one. Every
% vertex has a color of its own, and with the colors in order vertex V has
% color V.

#include "../../../domains/graph-colouring/variant-04.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.
