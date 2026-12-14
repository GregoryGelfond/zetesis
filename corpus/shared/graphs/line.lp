% The line on n vertices.
%
% Each vertex is joined to the next. The size is the constant n, which is two
% or more.
%
% Provides:
%   vertex(V)   "V is a vertex."
%   edge(X,Y,W) "an edge joins X and Y."
%               Every weight W is 1.

#const n = 5.

vertex(1..n).

edge(V, V+1, 1) :- vertex(V), V < n.
