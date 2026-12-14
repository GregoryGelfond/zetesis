% Scenario 03: Two fives in one row.
% @expect unsat
%
% Origin: constructed.
% Scale:  fixed, at 2 given cells.
% Known:  by argument.
% Rests on: instances/sudoku/variant-01/03-two-fives-in-a-row-unsat.lp.
%
% The case of scenario 03 of variant-01, for the encoding by cells.

#include "../../../domains/sudoku/variant-02.lp".

given((1,1), 5; (1,2), 5).
