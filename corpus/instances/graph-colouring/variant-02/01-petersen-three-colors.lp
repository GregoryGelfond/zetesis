% Scenario 01: The Petersen graph with three colors.
% @expect sat
% @count 20
%
% Origin: written.
% Scale:  fixed, at 10 vertices and 15 edges.
% Known:  by clingo alone.
%
% The case of scenario 01 of variant-01. Each of its 120 colorings uses all
% three colors, so they are 20 colorings under six namings each.

#include "../../../domains/graph-colouring/variant-02.lp".
#include "../../../shared/graphs/petersen.lp".

color(red; green; blue).
