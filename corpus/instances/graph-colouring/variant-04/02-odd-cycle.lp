% Scenario 02: A cycle of odd length needs three colors.
% @expect sat
% @cost { 3 }
% @count optimal 5
%
% Origin: constructed.
% Scale:  n, the number of vertices. The cost holds at every odd n from 3 on;
%         the count is that of n = 5.
% Known:  by argument.
% Rests on: instances/graph-colouring/variant-03/02-odd-cycle.lp.
%
% The case of scenario 02 of variant-03. The cycle of five has 30 colorings
% with three given colors, and each uses all three: they are 5 colorings
% under six namings each, and the axiom keeps one naming.

#include "../../../domains/graph-colouring/variant-04.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.
