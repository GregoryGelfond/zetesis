% The complete graph on n vertices.
%
% Every two vertices are joined. Each edge is given once, from the smaller
% vertex to the larger. The size is the constant n.
%
% Provides:
%   vertex(V)   "V is a vertex."
%   edge(X,Y,W) "an edge joins X and Y."
%               Every weight W is 1.

#const n = 6.

vertex(1..n).

edge(X, Y, 1) :- vertex(X), vertex(Y), X < Y.
