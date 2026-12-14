% Scenario 01: A filled grid with its diagonal left empty.
% @expect sat
% @count 1
%
% Origin: constructed.
% Scale:  fixed, at 72 given cells.
% Known:  by argument.
% Rests on: instances/sudoku/variant-01/01-diagonal-empty.lp.
%
% The case of scenario 01 of variant-01, for the encoding by cells.

#include "../../../domains/sudoku/variant-02.lp".
#include "../../../shared/grids/shifted-rows.lp".

given((R,C), V) :- filled(R, C, V), R != C.
