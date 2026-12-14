% Vertex cover, the smallest.
%
% Choose as few vertices as possible so that every edge has an end among them.
% Where variant-01 is told the size, this variant minimizes it.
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

% Every edge has an end among the chosen vertices.
:- edge(X, Y, _), not chosen(X), not chosen(Y).

% Solver directives

% The fewer vertices the better.
#minimize{ 1, V : chosen(V) }.

#show chosen/1.
