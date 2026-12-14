% Scenario 01: A filled grid with its diagonal left empty.
% @expect sat
% @count 1
%
% Origin: constructed.
% Scale:  fixed, at 72 given cells.
% Known:  by argument.
%
% Each row lacks one cell, and the eight numbers the row has leave that cell
% one: the grid comes back, and only it.

#include "../../../domains/sudoku/variant-01.lp".
#include "../../../shared/grids/shifted-rows.lp".

given(R, C, V) :- filled(R, C, V), R != C.
