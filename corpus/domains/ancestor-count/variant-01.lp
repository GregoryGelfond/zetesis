% Ancestor count.
%
% For every vertex, the number of vertices that a path from it reaches. With
% edges that run from a child to a parent, these are its ancestors.
%
% Assumed inputs (supplied by a separate instance file):
%   vertex(V)     "V is a vertex."
%   edge(X,Y,W)   "an edge from X to Y with weight W."

#defined vertex/1.
#defined edge/3.

% Domain encoding

% ancestor(X,Y): a path of one or more edges leads from X to Y.
ancestor(X,Y) :-
    edge(X,Y,_).

ancestor(X,Z) :-
    edge(X,Y,_),
    ancestor(Y,Z).

% ancestor_count(X,N): X has N ancestors.
ancestor_count(X,N) :-
    vertex(X),
    N = #count{ Y : ancestor(X,Y) }.

#show ancestor_count/2.
