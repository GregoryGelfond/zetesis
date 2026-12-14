% Scenario 03: No way back along a line.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the number of vertices. The expectation holds at every n.
% Known:  by argument and by the definition.
% Rests on: instances/transitive-closure/variant-03/03-line-backwards-unsat.lp.
%
% The case of scenario 03 of variant-03, for the encoding path by path. The
% answer sets are the same; the encoding says why.

#include "../../../domains/transitive-closure/variant-04.lp".
#include "../../../shared/graphs/line.lp".

#const n = 5.

wanted(n, 1).
