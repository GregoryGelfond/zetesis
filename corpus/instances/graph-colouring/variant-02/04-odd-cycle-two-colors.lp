% Scenario 04: A cycle of odd length with two colors.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every odd n.
% Known:  by argument and by the definition.
% Rests on: instances/graph-colouring/variant-01/04-odd-cycle-two-colors.lp.
%
% The case of scenario 04 of variant-01.

#include "../../../domains/graph-colouring/variant-02.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

color(1..2).
