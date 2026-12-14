% Scenario 05: The even subgraphs of the complete graph.
% @expect sat
% @count 1024
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count is that of n = 6.
% Known:  by argument.
% Rests on: instances/tseitin/variant-01/01-petersen-all-even.lp.
%
% As in scenario 01: of the n (n - 1) / 2 edges a spanning tree has n - 1,
% and the others are chosen freely, 2 to the 10 ways at n = 6.

#include "../../../domains/tseitin/variant-01.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.
