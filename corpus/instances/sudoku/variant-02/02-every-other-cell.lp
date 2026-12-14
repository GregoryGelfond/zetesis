% Scenario 02: A filled grid with every other cell left empty.
% @expect sat
% @count 1
%
% Origin: written.
% Scale:  fixed, at 41 given cells.
% Known:  by clingo alone.
%
% The case of scenario 02 of variant-01, for the encoding by cells.

#include "../../../domains/sudoku/variant-02.lp".
#include "../../../shared/grids/shifted-rows.lp".

given((R,C), V) :- filled(R, C, V), (R+C) \ 2 = 0.
