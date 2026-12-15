% Scenario 02: The Petersen graph with three colors.
% @expect sat
% @count 120
%
% Origin: written.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by clingo alone.
%
% Three colors suffice for the Petersen graph, and it has 120 colorings with
% them.

#include "../../../domains/graph-colouring/variant-05.lp".
#include "../../../shared/graphs/petersen.lp".

color(red; green; blue).
