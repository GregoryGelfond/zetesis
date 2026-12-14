% Scenario 02: One odd vertex.
% @expect unsat
%
% Origin: constructed.
% Scale:  fixed, at 10 vertices and 15 edges. The expectation holds on every
%         graph.
% Known:  by argument.
% Rests on: instances/tseitin/variant-01/02-petersen-one-odd-unsat.lp.
%
% The case of scenario 02 of variant-01.

#include "../../../domains/tseitin/variant-02.lp".
#include "../../../shared/graphs/petersen.lp".

odd(o1).
