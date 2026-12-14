% Scenario 06: The even subgraphs of the grid.
% @expect sat
% @count 512
%
% Origin: constructed.
% Scale:  n, the side of the grid. The count is that of n = 4.
% Known:  by argument.
% Rests on: instances/tseitin/variant-01/06-grid-all-even.lp.
%
% The case of scenario 06 of variant-01.

#include "../../../domains/tseitin/variant-02.lp".
#include "../../../shared/graphs/grid.lp".

#const n = 4.
