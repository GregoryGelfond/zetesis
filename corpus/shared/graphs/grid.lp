% The square grid of n rows and n columns.
%
% A vertex is a cell (R,C). Each cell is joined to the cell on its right and to
% the cell below it. The size is the constant n.
%
% Provides:
%   vertex(V)   "V is a vertex."
%   edge(X,Y,W) "an edge joins X and Y."
%               Every weight W is 1.

#const n = 4.

vertex((R,C)) :- R = 1 .. n, C = 1 .. n.

edge((R,C), (R,C+1), 1) :- R = 1 .. n, C = 1 .. n - 1.
edge((R,C), (R+1,C), 1) :- R = 1 .. n - 1, C = 1 .. n.
