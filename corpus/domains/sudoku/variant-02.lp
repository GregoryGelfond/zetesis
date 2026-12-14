% Sudoku, by cells.
%
% The puzzle of variant-01 in another representation. A cell is a pair of its
% row and its column, and what it holds is a relation between cells and values.
% The rows, the columns and the boxes are regions, and the three rules of the
% puzzle become one: every region holds every value once.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   given(Cell,V)   "the cell Cell, a pair (R,C) of its row and its column,
%                   is given as V."

#defined given/2.

% Domain encoding

% index(I): I numbers a row, a column or a box.
index(1..9).

% value(V): V is a value a cell may hold.
value(1..9).

% cell((R,C)): the cell in row R and column C.
cell((R,C)) :- index(R), index(C).

% in_region(Cell,G): the cell is in region G. A region is a row, a column or a
% box, the boxes numbered row by row.
in_region((R,C), row(R)) :- cell((R,C)).
in_region((R,C), column(C)) :- cell((R,C)).
in_region((R,C), box((R-1)/3*3+(C-1)/3+1)) :- cell((R,C)).

% region(G): G is a region.
region(G) :- in_region(_, G).

% value_of(Cell,V): the cell holds V. Every cell holds one value.
1 { value_of(Cell,V) : value(V) } 1 :- cell(Cell).

% Every region holds every value once.
1 { value_of(Cell,V) : in_region(Cell,G) } 1 :- region(G), value(V).

% The given cells hold what is given.
:- given(Cell, V), not value_of(Cell, V).

#show value_of/2.
