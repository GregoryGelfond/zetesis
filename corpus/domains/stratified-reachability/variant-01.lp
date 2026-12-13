% Stratified reachability.
%
% Three strata. A vertex is blocked when its label is a positive multiple of
% the modulus. The reached vertices are found backwards along the edges from
% the start vertex, never through a blocked vertex. A vertex that is not
% reached is far, and every vertex above a far vertex that is itself not
% reached is beyond.
%
% Assumed inputs (supplied by a separate instance file):
%   vertex(V)     "V is a vertex."
%   edge(X,Y,W)   "an edge from X to Y with weight W."
%   label(V,L)    "vertex V has label L."
%   start(V)      "V is the start vertex."
%   modulus       the constant whose positive multiples are blocked labels.

#defined vertex/1.
#defined edge/3.
#defined label/2.
#defined start/1.

% Domain encoding

% blocked(V): the label of V is a positive multiple of the modulus.
blocked(V) :-
    label(V,L),
    L \ modulus == 0,
    L > 0.

% reached(V): V is the start vertex, or an edge leads from V to a reached
% vertex and V is not blocked.
reached(V) :-
    start(V).

reached(X) :-
    reached(Y),
    edge(X,Y,_),
    not blocked(X).

% far(V): V is not reached.
far(V) :-
    vertex(V),
    not reached(V).

% beyond(V): V is far, or an edge leads to V from a vertex that is beyond and
% V is not reached.
beyond(V) :-
    far(V).

beyond(Y) :-
    beyond(X),
    edge(X,Y,_),
    not reached(Y).

#show reached/1.
#show beyond/1.
