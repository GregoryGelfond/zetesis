% Tseitin's parity problem, edge by edge.
%
% The problem of variant-01 without an aggregate. The edges of a vertex are
% taken in their order, and it is defined, edge by edge, whether an odd number
% of them so far are chosen. Every vertex is then a chain of the kind of the
% xor chain, and an edge is read by the chains of its two ends.
%
% Source: zetesis's scalability examples. The encoding is written anew.
%
% Assumed inputs: those of variant-01. The order of the edges' names is used.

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

% between(V,E,F): of the edges of V, one lies between E and F in their order.
between(V, E, F) :- end(E, V), end(G, V), end(F, V), E < G, G < F.

% next(V,E,F): of the edges of V, F is the next after E.
next(V, E, F) :- end(E, V), end(F, V), E < F, not between(V, E, F).

% odd_up_to(V,E): of the edges of V up to E, an odd number are chosen. A
% chosen edge turns the parity, and one that is not chosen keeps it.
odd_up_to(V, E) :- end(E, V), not next(V, _, E), chosen(E).
odd_up_to(V, F) :- next(V, E, F), chosen(F), not odd_up_to(V, E).
odd_up_to(V, F) :- next(V, E, F), not chosen(F), odd_up_to(V, E).

% meets_odd(V): vertex V meets an odd number of the chosen edges.
meets_odd(V) :- odd_up_to(V, E), not next(V, E, _).

% A vertex marked odd meets an odd number of them, any other an even number.
:- vertex(V), odd(V), not meets_odd(V).
:- vertex(V), not odd(V), meets_odd(V).

#show chosen/1.
