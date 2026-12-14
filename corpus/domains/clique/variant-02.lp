% Clique, the largest.
%
% Choose as many vertices as possible that are pairwise joined. Where
% variant-01 is told the size, this variant maximizes it.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   vertex(V)   "V is a vertex."
%   edge(X,Y,W) "an edge joins X and Y." Each edge is given once, in either
%               direction.
%               The weight W is not read.

#defined vertex/1.
#defined edge/3.

% Domain encoding

% joined(X,Y): an edge joins X and Y, read in either direction.
joined(X, Y) :- edge(X, Y, _).
joined(X, Y) :- edge(Y, X, _).

% chosen(V): vertex V is in the clique.
{ chosen(V) } :- vertex(V).

% Any two chosen vertices are joined.
:- chosen(X), chosen(Y), X < Y, not joined(X, Y).

% Solver directives

% The more vertices the better. clingo reports the size as a negative cost.
#maximize{ 1, V : chosen(V) }.

#show chosen/1.
