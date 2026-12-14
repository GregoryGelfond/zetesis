% Vertex cover.
%
% Choose a given number of vertices so that every edge has an end among them.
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

% Every edge has an end among the chosen vertices.
:- edge(X, Y, _), not chosen(X), not chosen(Y).

#show chosen/1.
