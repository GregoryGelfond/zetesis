% Dominating set.
%
% Choose a given number of vertices so that every vertex is chosen or is joined
% to a chosen one.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   vertex(V)   "V is a vertex."
%   edge(X,Y,W) "an edge joins X and Y." Each edge is given once, in either
%               direction.
%               The weight W is not read.
%   size(K)     "K vertices are to be chosen."

#defined vertex/1.
#defined edge/3.
#defined size/1.

% Domain encoding

% chosen(V): vertex V is chosen. Exactly K vertices are chosen.
K { chosen(V) : vertex(V) } K :- size(K).

% dominated(V): V is chosen, or is joined to a chosen vertex.
dominated(V) :- chosen(V).
dominated(Y) :- edge(X, Y, _), chosen(X).
dominated(X) :- edge(X, Y, _), chosen(Y).

% Every vertex is dominated.
:- vertex(V), not dominated(V).

#show chosen/1.
