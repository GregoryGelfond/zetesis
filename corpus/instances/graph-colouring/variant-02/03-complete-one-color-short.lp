% Scenario 03: The complete graph with one color too few.
% @expect unsat
%
% Origin: constructed, from the pigeonhole principle.
% Scale:  n, the number of vertices. The expectation holds at every n.
% Known:  by argument.
% Rests on: instances/graph-colouring/variant-01/03-complete-one-color-short.lp.
%
% The case of scenario 03 of variant-01. With the colors in order the first
% n - 1 vertices take the n - 1 colors in turn, and the last has none.

#include "../../../domains/graph-colouring/variant-02.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

color(1..n-1).
