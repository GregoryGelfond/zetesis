% Scenario 02: Three queens on a board of side 3.
% @expect unsat
%
% Origin: constructed.
% Scale:  n, the side of the board. The expectation is that of n = 3.
% Known:  by argument and by the definition.
%
% No three queens can be placed. A queen in the middle cell attacks every
% other cell, so the queen of the middle row stands in a corner column. The
% queens of the first and the last row are kept from its column and from the
% two cells next to it on the diagonals, so both stand in the other corner
% column, which they share.

#include "../../../domains/n-queens/variant-01.lp".

#const n = 3.
