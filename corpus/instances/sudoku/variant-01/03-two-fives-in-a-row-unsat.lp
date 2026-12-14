% Scenario 03: Two fives in one row.
% @expect unsat
%
% Origin: constructed.
% Scale:  fixed, at 2 given cells.
% Known:  by argument.
%
% A row holds every number once, and two of its cells are given as 5.

#include "../../../domains/sudoku/variant-01.lp".

given(1, 1, 5; 1, 2, 5).
