% Scenario 05: The even subgraphs of the complete graph.
% @expect sat
% @count 1024
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count is that of n = 6.
% Known:  by argument.
% Rests on: instances/tseitin/variant-01/05-complete-all-even.lp.
%
% The case of scenario 05 of variant-01.

#include "../../../domains/tseitin/variant-02.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.
