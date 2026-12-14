% A wall of bricks, rolled both ways.
%
% The vertices are the cells (R,C) of n rows and n columns, numbered from 0.
% Every cell is joined to the next cell of its row, and the last cell of a row
% to the first. Every second cell, where R + C is even, is joined to the cell
% below it, and such a cell of the last row to the cell of the first row in
% its column. So every vertex has three edges: two along its row and one up
% or down. The size is the constant n, an even number from 4 on.
%
% Provides:
%   vertex(V)   "V is a vertex."
%   edge(X,Y,W) "an edge joins X and Y."
%               Every weight W is 1.

#const n = 4.

vertex((R,C)) :- R = 0 .. n - 1, C = 0 .. n - 1.

% Along the rows.
edge((R,C), (R,(C+1)\n), 1) :- R = 0 .. n - 1, C = 0 .. n - 1.

% Down from every second cell.
edge((R,C), ((R+1)\n,C), 1) :- R = 0 .. n - 1, C = 0 .. n - 1, (R+C) \ 2 = 0.
