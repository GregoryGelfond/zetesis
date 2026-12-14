% Scenario 02: One odd vertex.
% @expect unsat
%
% Origin: constructed.
% Scale:  fixed, at 10 vertices and 15 edges. The expectation holds on every
%         graph.
% Known:  by argument.
%
% Every chosen edge is met twice, so the numbers met add up to an even
% number; with one vertex marked odd they would add up to an odd one.

#include "../../../domains/tseitin/variant-01.lp".
#include "../../../shared/graphs/petersen.lp".

odd(o1).
