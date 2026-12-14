% Tseitin's parity problem, by counting.
%
% Every vertex of a graph is marked odd or even. Choose edges so that a vertex
% marked odd meets an odd number of the chosen edges and one marked even an
% even number. A chosen edge is met by its two ends, so the numbers met, added
% up over all vertices, make an even number: when the vertices marked odd are
% odd in number, there is no such choice. Written as clauses, that case is
% Tseitin's formula.
%
% Source: zetesis's scalability examples. The encoding is written anew.
%
% Assumed inputs (supplied by a separate instance file):
%   vertex(V)   "V is a vertex."
%   edge(X,Y,W) "an edge joins X and Y," two distinct vertices. Each edge is
%               given once, in either direction.
%               The weight W is not read.
%   odd(V)      "vertex V is marked odd." A vertex that is not marked odd is
%               even.

#defined vertex/1.
#defined edge/3.
#defined odd/1.

% Domain encoding

% end(E,V): V is an end of edge E. An edge is the pair of the vertices it
% joins.
end((X,Y), X) :- edge(X, Y, _).
end((X,Y), Y) :- edge(X, Y, _).

% chosen(E): edge E is chosen.
{ chosen((X,Y)) } :- edge(X, Y, _).

% meets(V,N): vertex V meets N of the chosen edges.
meets(V, N) :- vertex(V), N = #count{ E : end(E,V), chosen(E) }.

% A vertex marked odd meets an odd number of them, any other an even number.
:- meets(V, N), odd(V), N \ 2 = 0.
:- meets(V, N), not odd(V), N \ 2 = 1.

#show chosen/1.
