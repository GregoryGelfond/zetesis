% Dominating set, the smallest.
%
% Choose as few vertices as possible so that every vertex is chosen or is
% joined to a chosen one. Where variant-01 is told the size, this variant
% minimizes it.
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

% chosen(V): vertex V is chosen.
{ chosen(V) } :- vertex(V).

% dominated(V): V is chosen, or is joined to a chosen vertex.
dominated(V) :- chosen(V).
dominated(Y) :- edge(X, Y, _), chosen(X).
dominated(X) :- edge(X, Y, _), chosen(Y).

% Every vertex is dominated.
:- vertex(V), not dominated(V).

% Solver directives

% The fewer vertices the better.
#minimize{ 1, V : chosen(V) }.

#show chosen/1.
