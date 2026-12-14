% Sudoku.
%
% Fill a grid of nine rows and nine columns with the numbers 1 to 9 so that
% each row, each column and each of the nine boxes of three by three cells
% holds every number once. Some cells are given.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   given(R,C,V)   "the cell in row R and column C is given as V."

#defined given/3.

% Domain encoding

% number(N): N is a row, a column, a box or a value.
number(1..9).

% in(R,C,V): the cell in row R and column C holds V. Every cell holds one
% number.
1 { in(R,C,V) : number(V) } 1 :- number(R), number(C).

% Every number is in every row once and in every column once.
1 { in(R,C,V) : number(C) } 1 :- number(R), number(V).
1 { in(R,C,V) : number(R) } 1 :- number(C), number(V).

% box(R,C,B): the cell in row R and column C is in box B, the boxes numbered
% row by row.
box(R, C, (R-1)/3*3+(C-1)/3+1) :- number(R), number(C).

% Every number is in every box once.
1 { in(R,C,V) : box(R,C,B) } 1 :- number(B), number(V).

% The given cells hold what is given.
:- given(R, C, V), not in(R, C, V).

#show in/3.
