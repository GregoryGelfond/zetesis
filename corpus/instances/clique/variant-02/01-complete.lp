% Scenario 01: The largest clique of the complete graph.
% @expect sat
% @cost { -6 }
% @count optimal 1
% @optimal { chosen(1), chosen(2), chosen(3), chosen(4), chosen(5), chosen(6) }
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count holds at every n; the cost and
%         the clique are those of n = 6.
% Known:  by argument and by the definition.
%
% In the complete graph every two vertices are joined, so all n vertices
% together are a clique, and no other clique has as many.

#include "../../../domains/clique/variant-02.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.
