% Scenario 04: The Petersen graph needs three colors.
% @expect sat
% @cost { 3 }
%
% Origin: written.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by argument.
% Rests on: instances/graph-colouring/variant-01/04-odd-cycle-two-colors.lp.
%
% The outer cycle has five vertices, and two colors do not color a cycle of
% odd length (scenario 04 of variant-01). Three colors color the graph: give
% o1 .. o5 the colors 1, 2, 1, 2, 3 and i1 .. i5 the colors 2, 3, 3, 1, 1.

#include "../../../domains/graph-colouring/variant-03.lp".
#include "../../../shared/graphs/petersen.lp".
