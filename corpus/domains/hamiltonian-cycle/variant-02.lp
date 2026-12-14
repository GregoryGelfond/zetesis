% Hamiltonian cycle, by positions.
%
% The tours of variant-01, stated another way: number the vertices in the order
% the tour visits them, the start first. Vertices with successive numbers must
% be joined, and the last with the first. No rule here depends on itself, where
% variant-01 defines what is reached by what is reached.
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

% position(P): P is a position of the tour; the last is the number of vertices.
last(N) :- N = #count{ V : vertex(V) }.
position(1..N) :- last(N).

% at(P,V): V is the P-th vertex of the tour. Every position has one vertex and
% every vertex one position, and the start is first.
1 { at(P,V) : vertex(V) } 1 :- position(P).
1 { at(P,V) : position(P) } 1 :- vertex(V).
:- start(V), not at(1, V).

% next(X,Y): the tour goes from X to Y, and from its last vertex to its first.
next(X, Y) :- at(P, X), at(P+1, Y).
next(X, Y) :- last(N), at(N, X), at(1, Y).

% The tour follows the edges of the graph.
:- next(X, Y), not joined(X, Y).

% A tour uses no edge twice: it does not go from X to Y and back. So two
% vertices and the edge between them have no tour.
:- next(X, Y), next(Y, X).

#show next/2.
