% Graceful labelling of a graph.
%
% A graph with m edges is labelled gracefully when its vertices have distinct
% numbers from 0 to m, and the differences across its edges are the numbers
% from 1 to m, each once. The difference across an edge is the larger of its
% two numbers less the smaller.
%
% Source: problem 5 of the ASP Competition 2013, as clingo's tests hold it. The
% encoding is written anew in the corpus's graph form.
%
% Assumed inputs (supplied by a separate instance file):
%   vertex(V)   "V is a vertex."
%   edge(X,Y,W) "an edge joins X and Y." Each edge is given once, in either
%               direction.
%               The weight W is not read.

#defined vertex/1.
#defined edge/3.

% Domain encoding

% number(N): N is a number a vertex may have, from 0 to the number of edges.
number(0 .. M) :- M = #count{ X,Y : edge(X, Y, _) }.

% value(V,N): vertex V has the number N. Every vertex has exactly one.
1 { value(V,N) : number(N) } 1 :- vertex(V).

% difference((X,Y),D): D is the difference across the edge from X to Y.
difference((X,Y), M - N) :- edge(X, Y, _), value(X, M), value(Y, N), N < M.
difference((X,Y), N - M) :- edge(X, Y, _), value(X, M), value(Y, N), M < N.

% No edge joins a vertex to itself: its difference would be 0, which is not
% one of the numbers from 1 to m.
:- edge(X, X, _).

% No two vertices have the same number.
:- value(X, N), value(Y, N), X < Y.

% No two edges have the same difference. Two vertices never share a number, so
% every edge has a difference, and it is 1 or more. With m edges and m such
% numbers, differences that are all distinct are the numbers from 1 to m.
:- difference(E, D), difference(F, D), E < F.

#show value/2.
#show difference/2.
