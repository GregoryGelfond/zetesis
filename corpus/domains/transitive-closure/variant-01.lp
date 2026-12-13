% Transitive closure.
%
% Every pair of vertices joined by a path of one or more edges.
%
% Assumed inputs (supplied by a separate instance file):
%   edge(X,Y,W)   "an edge from X to Y with weight W."

#defined edge/3.

% Domain encoding

% path(X,Y): a path of one or more edges leads from X to Y.
path(X,Y) :-
    edge(X,Y,_).

path(X,Z) :-
    edge(X,Y,_),
    path(Y,Z).

#show path/2.
