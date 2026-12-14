% Scenario 07: One odd vertex on the grid.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the side of the grid. The expectation holds at every n of
%         one or more.
% Known:  by argument.
% Rests on: instances/tseitin/variant-01/07-grid-one-odd-unsat.lp.
%
% The case of scenario 07 of variant-01.

#include "../../../domains/tseitin/variant-02.lp".
#include "../../../shared/graphs/grid.lp".

#const n = 4.

odd((1,1)).
