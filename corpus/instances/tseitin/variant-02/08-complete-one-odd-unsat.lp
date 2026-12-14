% Scenario 08: One odd vertex on the complete graph.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds
%         at every n of one or more.
% Known:  by argument.
% Rests on: instances/tseitin/variant-01/08-complete-one-odd-unsat.lp.
%
% The case of scenario 08 of variant-01.

#include "../../../domains/tseitin/variant-02.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

odd(1).
