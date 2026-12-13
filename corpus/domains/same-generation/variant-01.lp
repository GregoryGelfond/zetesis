% Same generation.
%
% Two distinct vertices are of the same generation when they share a parent,
% or when their parents are of the same generation. Edges run from a child to
% a parent.
%
% Assumed inputs (supplied by a separate instance file):
%   edge(X,Y,W)   "an edge from X to Y with weight W."

#defined edge/3.

% Domain encoding

% same_generation(X,Y): X and Y are distinct and of the same generation.
same_generation(X,Y) :-
    edge(X,P,_),
    edge(Y,P,_),
    X != Y.

same_generation(X,Y) :-
    edge(X,A,_),
    same_generation(A,B),
    edge(Y,B,_),
    X != Y.

#show same_generation/2.
