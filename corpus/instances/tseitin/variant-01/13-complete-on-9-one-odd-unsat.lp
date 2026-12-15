% Scenario 13: One odd vertex on the complete graph on 9 vertices.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds
%         at every n of one or more.
% Known:  by argument.
% Rests on: instances/tseitin/variant-01/02-petersen-one-odd-unsat.lp.
%
% The case of scenario 02 where a vertex meets many edges, n - 1 of them.
%
% The case of scenario 08 at n = 9, a size fixed for the batch `panel`.

#include "../../../domains/tseitin/variant-01.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 9.

odd(1).
