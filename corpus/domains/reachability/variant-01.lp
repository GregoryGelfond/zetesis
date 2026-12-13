% Reachability from one vertex.
%
% The vertices that a path from the start vertex reaches, the start included.
%
% Assumed inputs (supplied by a separate instance file):
%   edge(X,Y,W)   "an edge from X to Y with weight W."
%   start(V)      "V is the start vertex."

#defined edge/3.
#defined start/1.

% Domain encoding

% reachable(V): a path from the start vertex leads to V.
reachable(V) :-
    start(V).

reachable(Y) :-
    reachable(X),
    edge(X,Y,_).

#show reachable/1.
