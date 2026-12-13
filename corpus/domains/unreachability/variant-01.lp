% Unreachability from one vertex.
%
% The vertices that no path from the start vertex reaches: reachability, and
% then its complement by default negation.
%
% Assumed inputs (supplied by a separate instance file):
%   vertex(V)     "V is a vertex."
%   edge(X,Y,W)   "an edge from X to Y with weight W."
%   start(V)      "V is the start vertex."

#defined vertex/1.
#defined edge/3.
#defined start/1.

% Domain encoding

% reachable(V): a path from the start vertex leads to V.
reachable(V) :-
    start(V).

reachable(Y) :-
    reachable(X),
    edge(X,Y,_).

% unreachable(V): no path from the start vertex leads to V.
unreachable(V) :-
    vertex(V),
    not reachable(V).

#show unreachable/1.
