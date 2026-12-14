% Scenario 06: The complete graph with as many colors as vertices.
% @expect sat
% @count 1
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every n.
% Known:  by argument.
% Rests on: instances/graph-colouring/variant-01/06-complete-enough-colors.lp.
%
% The case of scenario 06 of variant-01: its n! colorings are one.

#include "../../../domains/graph-colouring/variant-02.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

color(1..n).
