% Scenario 02: Three queens on a board of side 3.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the side of the board. The expectation is that of n = 3.
% Known:  by argument and by the definition.
% Rests on: instances/n-queens/variant-01/02-three-queens-unsat.lp.
%
% The case of scenario 02 of variant-01: variant-03 asks for the same
% placings, one queen in each row and in each column and none on a diagonal
% with another, and on a board of side 3 there is none.

#include "../../../domains/n-queens/variant-03.lp".

#const n = 3.
