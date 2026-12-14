% Tseitin's parity problem, by clauses.
%
% The problem of variant-01 as Tseitin's formula: for every vertex there is
% one constraint for each way of choosing among its edges that has the wrong
% parity. It is written for a graph in which every vertex has three edges, and
% it is not right for another.
%
% Source: zetesis's scalability examples, whose eight constraints for a vertex
%         these are, under other names.
%
% Assumed inputs: those of variant-01, on a graph whose vertices all have
% three edges. The order of the edges' names is used.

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

% edges(V,A,B,C): A, B and C are the three edges of V, in order.
edges(V, A, B, C) :- end(A, V), end(B, V), end(C, V), A < B, B < C.

% A vertex that is not marked odd does not meet one of the chosen edges, nor
% three.
:- edges(V, A, B, C), not odd(V), chosen(A), not chosen(B), not chosen(C).
:- edges(V, A, B, C), not odd(V), not chosen(A), chosen(B), not chosen(C).
:- edges(V, A, B, C), not odd(V), not chosen(A), not chosen(B), chosen(C).
:- edges(V, A, B, C), not odd(V), chosen(A), chosen(B), chosen(C).

% A vertex marked odd does not meet none of them, nor two.
:- edges(V, A, B, C), odd(V), not chosen(A), not chosen(B), not chosen(C).
:- edges(V, A, B, C), odd(V), chosen(A), chosen(B), not chosen(C).
:- edges(V, A, B, C), odd(V), chosen(A), not chosen(B), chosen(C).
:- edges(V, A, B, C), odd(V), not chosen(A), chosen(B), chosen(C).

#show chosen/1.
