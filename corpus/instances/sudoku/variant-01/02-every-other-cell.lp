% Scenario 02: A filled grid with every other cell left empty.
% @expect sat
% @count 1
%
% Origin: written.
% Scale:  fixed, at 41 given cells.
% Known:  by clingo alone.
%
% The cells whose row and column numbers sum to an even number are given.
% clingo finds that the grid still comes back, and only it.

#include "../../../domains/sudoku/variant-01.lp".
#include "../../../shared/grids/shifted-rows.lp".

given(R, C, V) :- filled(R, C, V), (R+C) \ 2 = 0.
