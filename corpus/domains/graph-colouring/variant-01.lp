% Graph coloring.
%
% Give every vertex one of the available colors so that no edge joins two
% vertices of the same color.
%
% Source: a problem of the Guerin repository. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   vertex(V)   "V is a vertex."
%   edge(X,Y,W) "an edge joins X and Y." Each edge is given once, in either
%               direction.
%               The weight W is not read.
%   color(C)    "C is an available color."

#defined vertex/1.
#defined edge/3.
#defined color/1.

% Domain encoding

% colored(V,C): vertex V has color C. Every vertex has exactly one color.
1 { colored(V,C) : color(C) } 1 :- vertex(V).

% No edge joins two vertices of the same color. The constraint reads an edge in
% the direction it is given, and that covers both directions.
:- edge(X, Y, _), colored(X, C), colored(Y, C).

#show colored/2.
