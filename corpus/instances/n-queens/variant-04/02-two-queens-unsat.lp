% Scenario 02: Two queens on a board of side 2.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the side of the board. The expectation is that of n = 2.
% Known:  by argument and by the definition.
%
% No two queens can be placed: on a board of side 2 every two cells share a
% row, a column or a diagonal.

#include "../../../domains/n-queens/variant-04.lp".

#const n = 2.
