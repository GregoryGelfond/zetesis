% Scenario 01: The complete graph needs a color for each vertex.
% @expect sat
% @cost { 6 }
% @count optimal 720
%
% Origin: constructed, from the pigeonhole principle.
% Scale:  n, the number of vertices. The cost and the count are those of
%         n = 6.
% Known:  by argument.
% Rests on: instances/graph-colouring/variant-01/03-complete-one-color-short.lp,
%           instances/graph-colouring/variant-01/06-complete-enough-colors.lp.
%
% Scenarios 03 and 06 of variant-01 together: fewer than n colors do not color
% the complete graph, and n colors do so in n! ways.

#include "../../../domains/graph-colouring/variant-03.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.
