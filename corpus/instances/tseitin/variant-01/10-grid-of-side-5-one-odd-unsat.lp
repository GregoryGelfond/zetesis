% Scenario 10: One odd vertex on the grid of side 5.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the side of the grid. The expectation holds at every n of
%         one or more.
% Known:  by argument.
% Rests on: instances/tseitin/variant-01/02-petersen-one-odd-unsat.lp.
%
% The case of scenario 02 on a graph that grows. However large the grid, the
% same sum shows that there is no choice; a search has to find that out.
%
% The case of scenario 07 at n = 5, a size fixed for the batch `panel`.

#include "../../../domains/tseitin/variant-01.lp".
#include "../../../shared/graphs/grid.lp".

#const n = 5.

odd((1,1)).
