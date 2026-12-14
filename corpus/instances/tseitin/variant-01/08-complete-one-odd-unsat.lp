% Scenario 08: One odd vertex on the complete graph.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds
%         at every n of one or more.
% Known:  by argument.
% Rests on: instances/tseitin/variant-01/02-petersen-one-odd-unsat.lp.
%
% The case of scenario 02 where a vertex meets many edges, n - 1 of them.

#include "../../../domains/tseitin/variant-01.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

odd(1).
