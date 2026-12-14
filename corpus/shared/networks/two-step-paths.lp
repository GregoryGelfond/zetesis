% Paths of two edges from the source to the sink.
%
% There are n vertices between the source s and the sink t. The i-th is reached
% from s by an edge of capacity i and reaches t by an edge of capacity
% n + 1 - i. The size is the constant n.
%
% Provides:
%   vertex(V)     "V is a vertex."
%   edge(X,Y,C)   "an edge from X to Y carries at most C."
%   source(V)     "V is the source."
%   sink(V)       "V is the sink."

#const n = 5.

vertex(s; t).
vertex(1..n).

source(s).
sink(t).

edge(s, I, I) :- I = 1 .. n.
edge(I, t, n+1-I) :- I = 1 .. n.
