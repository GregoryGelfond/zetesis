% Scenario 03: No dominating set of a cycle with one vertex fewer.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every n.
% Known:  by argument and by the definition.
%
% A vertex dominates three, so fewer than n / 3 vertices dominate fewer than
% n.

#include "../../../domains/dominating-set/variant-01.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.

size((n+2)/3-1).
