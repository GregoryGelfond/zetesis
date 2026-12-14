% The cycle on n vertices.
%
% Each vertex is joined to the next, and the last to the first. The size is the
% constant n, which is three or more.
%
% Provides:
%   vertex(V)   "V is a vertex."
%   edge(X,Y,W) "an edge joins X and Y."
%               Every weight W is 1.

#const n = 5.

vertex(1..n).

edge(V, V+1, 1) :- vertex(V), V < n.
edge(n, 1, 1).
