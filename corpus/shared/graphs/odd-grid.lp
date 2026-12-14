% The square grid of odd side.
%
% The square grid with 2k + 1 rows and as many columns. A vertex is a cell
% (R,C). Each cell is joined to the cell on its right and to the cell below it.
% The size is the constant k.
%
% Provides:
%   vertex(V)   "V is a vertex."
%   edge(X,Y,W) "an edge joins X and Y."
%               Every weight W is 1.

#const k = 1.

vertex((R,C)) :- R = 1 .. 2 * k + 1, C = 1 .. 2 * k + 1.
edge((R,C), (R,C+1), 1) :- R = 1 .. 2 * k + 1, C = 1 .. 2 * k.
edge((R,C), (R+1,C), 1) :- R = 1 .. 2 * k, C = 1 .. 2 * k + 1.
