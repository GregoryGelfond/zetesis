% Graph coloring, by a guess for every vertex and color.
%
% Give every vertex one of the available colors so that no edge joins two
% vertices of the same color. For each vertex and each color the program
% guesses, by a disjunction, whether the vertex has the color. Constraints
% then require one color for a vertex, where the other variants choose it.
%
% Source: problem 27 of the ASP Competition 2013, as clingo's tests hold it.
% The encoding is that program's, written in the corpus's graph form.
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

% colored(V,C): vertex V has color C. uncolored(V,C): it does not. One of the
% two holds for every vertex and color.
colored(V,C) | uncolored(V,C) :- vertex(V), color(C).

% painted(V): vertex V has a color. Every vertex has one.
painted(V) :- colored(V, _).
:- vertex(V), not painted(V).

% No vertex has two colors.
:- colored(V, C), colored(V, D), C < D.

% No edge joins two vertices of the same color. The constraint reads an edge in
% the direction it is given, and that covers both directions.
:- edge(X, Y, _), colored(X, C), colored(Y, C).

#show colored/2.
