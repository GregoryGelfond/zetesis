% Independent set, the largest.
%
% Choose as many vertices as possible no two of which are joined. Where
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

% chosen(V): vertex V is chosen.
{ chosen(V) } :- vertex(V).

% No edge joins two chosen vertices.
:- edge(X, Y, _), chosen(X), chosen(Y).

% Solver directives

% The more vertices the better. clingo reports the size as a negative cost.
#maximize{ 1, V : chosen(V) }.

#show chosen/1.
