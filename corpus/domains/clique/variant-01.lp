% Clique.
%
% Choose a given number of vertices that are pairwise joined.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   vertex(V)   "V is a vertex."
%   edge(X,Y,W) "an edge joins X and Y." Each edge is given once, in either
%               direction.
%               The weight W is not read.
%   size(K)     "the clique is to have K vertices."

#defined vertex/1.
#defined edge/3.
#defined size/1.

% Domain encoding

% joined(X,Y): an edge joins X and Y, read in either direction.
joined(X, Y) :- edge(X, Y, _).
joined(X, Y) :- edge(Y, X, _).

% chosen(V): vertex V is in the clique. Exactly K vertices are chosen.
K { chosen(V) : vertex(V) } K :- size(K).

% Any two chosen vertices are joined.
:- chosen(X), chosen(Y), X < Y, not joined(X, Y).

#show chosen/1.
