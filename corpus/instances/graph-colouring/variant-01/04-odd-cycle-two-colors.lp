% Scenario 04: A cycle of odd length with two colors.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every odd n.
% Known:  by argument and by the definition.
%
% Two colors must alternate round a cycle, and on a cycle with an odd number of
% vertices the alternation does not close.

#include "../../../domains/graph-colouring/variant-01.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

color(1..2).
