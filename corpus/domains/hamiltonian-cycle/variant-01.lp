% Hamiltonian cycle.
%
% Find a tour of the graph: a cycle that passes through every vertex exactly
% once. A tour leaves every vertex once and enters it once, and it reaches every
% vertex from the start, which rules out several smaller cycles. A tour has a
% direction, so each such cycle of the graph is found twice.
%
% Assumed inputs (supplied by a separate instance file):
%   vertex(V)   "V is a vertex."
%   edge(X,Y,W) "an edge joins X and Y." Each edge is given once, in either
%               direction.
%               The weight W is not read.
%   start(V)    "V is the vertex the tour starts from."

#defined vertex/1.
#defined edge/3.
#defined start/1.

% Domain encoding

% joined(X,Y): an edge joins X and Y, read in either direction.
joined(X, Y) :- edge(X, Y, _).
joined(X, Y) :- edge(Y, X, _).

% next(X,Y): the tour goes from X to Y. It leaves every vertex once and enters
% every vertex once.
1 { next(X,Y) : joined(X,Y) } 1 :- vertex(X).
1 { next(X,Y) : joined(X,Y) } 1 :- vertex(Y).

% A tour uses no edge twice: it does not go from X to Y and back. So two
% vertices and the edge between them have no tour.
:- next(X, Y), next(Y, X).

% reached(V): the tour reaches V from the start.
reached(V) :- start(V).
reached(Y) :- reached(X), next(X, Y).

% The tour is one cycle: it reaches every vertex.
:- vertex(V), not reached(V).

#show next/2.
