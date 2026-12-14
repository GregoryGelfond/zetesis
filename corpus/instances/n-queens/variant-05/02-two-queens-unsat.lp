% Scenario 02: Two queens on a board of side 2.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the side of the board. The expectation is that of n = 2.
% Known:  by argument and by the definition.
% Rests on: instances/n-queens/variant-04/02-two-queens-unsat.lp.
%
% The case of scenario 02 of variant-04: variant-05 asks for the same
% placings, and on a board of side 2 there is none.

#include "../../../domains/n-queens/variant-05.lp".

#const n = 2.
