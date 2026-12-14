% N-Queens, naive portable encoding.
%
% Place n queens on a board of n rows and n columns so that no two attack each
% other: no two share a row, a column or a diagonal. This encoding places
% exactly one queen on each row and each column, and forbids two queens on a
% shared diagonal. Its rules for the queens use only portable ASP-Core-2
% constructs, so they run on clingo and I-DLV alike.
%
% Source: kr-domains.
%
% Assumed inputs (supplied by a separate instance file):
%   n   the constant that is the side of the board.

% The board is an n x n grid.
row(1..n).
column(1..n).

% queen_at(R,C): a queen stands on row R, column C.
% Exactly one queen per row, and exactly one per column.
1 <= { queen_at(R,C) : column(C) } <= 1 :- row(R).
1 <= { queen_at(R,C) : row(R) } <= 1 :- column(C).

% No two queens share a diagonal: the "\" direction (constant R - C), then "/"
% (constant R + C).
:- queen_at(R1, C1), queen_at(R2, C2), R1 < R2, R1 - C1 = R2 - C2.
:- queen_at(R1, C1), queen_at(R2, C2), R1 < R2, R1 + C1 = R2 + C2.

#show queen_at/2.
