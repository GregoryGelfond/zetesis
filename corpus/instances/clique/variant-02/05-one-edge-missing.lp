% Scenario 05: The largest cliques of a complete graph that lacks one edge.
% @expect sat
% @cost { -5 }
% @count optimal 2
% @optimal { chosen(1), chosen(3), chosen(4), chosen(5), chosen(6) }
% @optimal { chosen(2), chosen(3), chosen(4), chosen(5), chosen(6) }
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count holds at every n above 1; the
%         cost and the cliques are those of n = 6.
% Known:  by argument and by the definition.
%
% Every two vertices are joined but 1 and 2. So a clique holds at most one of
% these two, and either of them with all the other vertices is a clique.

#include "../../../domains/clique/variant-02.lp".

#const n = 6.

vertex(1..n).

edge(X, Y, 1) :- vertex(X), vertex(Y), X < Y, (X, Y) != (1, 2).
