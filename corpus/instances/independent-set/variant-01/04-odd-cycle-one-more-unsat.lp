% Scenario 04: No independent set in a cycle of odd length with one vertex more.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every odd n.
% Known:  by argument and by the definition.
%
% Each chosen vertex needs the next one round the cycle left out, and those
% left out are all different: (n + 1) / 2 chosen would need n + 1 vertices.

#include "../../../domains/independent-set/variant-01.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

size((n+1)/2).
