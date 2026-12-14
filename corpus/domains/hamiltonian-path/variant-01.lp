% Hamiltonian path.
%
% Find a path from one given vertex to another that passes through every
% vertex exactly once. The path leaves every vertex but the end once and
% enters every vertex but the start once, and it reaches every vertex from the
% start, which rules out a shorter path with cycles beside it.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   vertex(V)   "V is a vertex."
%   edge(X,Y,W) "an edge joins X and Y." Each edge is given once, in either
%               direction.
%               The weight W is not read.
%   start(V)    "V is the vertex the path starts from."
%   end(V)      "V is the vertex the path ends at."

#defined vertex/1.
#defined edge/3.
#defined start/1.
#defined end/1.

% Domain encoding

% joined(X,Y): an edge joins X and Y, read in either direction.
joined(X, Y) :- edge(X, Y, _).
joined(X, Y) :- edge(Y, X, _).

% next(X,Y): the path goes from X to Y. It leaves every vertex but the end
% once, and it enters every vertex but the start once.
1 { next(X,Y) : joined(X,Y) } 1 :- vertex(X), not end(X).
1 { next(X,Y) : joined(X,Y) } 1 :- vertex(Y), not start(Y).

% Nothing enters the start, and nothing leaves the end.
:- next(_, V), start(V).
:- next(V, _), end(V).

% reached(V): the path reaches V from the start.
reached(V) :- start(V).
reached(Y) :- reached(X), next(X, Y).

% The path is in one piece: it reaches every vertex.
:- vertex(V), not reached(V).

#show next/2.
