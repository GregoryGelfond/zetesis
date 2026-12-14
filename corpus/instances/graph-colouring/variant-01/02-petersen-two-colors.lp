% Scenario 02: The Petersen graph with two colors.
% @expect unsat
%
% Origin: written.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by clingo alone.
%
% The outer cycle of the Petersen graph has five vertices. A cycle of odd
% length cannot be colored with two colors, so neither can the graph.

#include "../../../domains/graph-colouring/variant-01.lp".
#include "../../../shared/graphs/petersen.lp".

color(red; green).
