% Scenario 03: No coloring of an odd cycle with two colors.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of vertices, an odd number from 3 on. The expectation
%         holds at every such n.
% Known:  by argument.
%
% With two colors the colors alternate around the cycle, and after an odd
% number of steps the last vertex meets the first with its color.

#include "../../../domains/graph-colouring/variant-05.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 7.

color(red; green).
