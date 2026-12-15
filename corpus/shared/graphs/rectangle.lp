% The grid of given numbers of rows and columns.
%
% A vertex is a cell (R,C). Each cell is joined to the cell on its right and to
% the cell below it. The sizes are the constants rows and columns.
%
% Provides:
%   vertex(V)   "V is a vertex."
%   edge(X,Y,W) "an edge joins X and Y."
%               Every weight W is 1.

vertex((R,C)) :- R = 1 .. rows, C = 1 .. columns.

edge((R,C), (R,C+1), 1) :- R = 1 .. rows, C = 1 .. columns - 1.
edge((R,C), (R+1,C), 1) :- R = 1 .. rows - 1, C = 1 .. columns.
