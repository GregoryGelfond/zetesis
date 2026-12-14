% Scenario 01: The cheapest path along a line of points.
% @expect sat
% @cost { 5 }
% @count optimal 1
% @optimal { next(1,2), next(2,3), next(3,4), next(4,5), next(5,6) }
%
% Origin: constructed.
% Scale:  n, the number of vertices. The count holds at every n; the cost and
%         the path are those of n = 6.
% Known:  by argument.
%
% Read the vertices as points on a line, 1 to n, where the edge between two
% points costs their distance. A path from point 1 to point n costs n - 1 at
% least, and it costs more when it turns back. So the cheapest path visits the
% points in their order, and no other path is as cheap.

#include "../../../domains/hamiltonian-path/variant-02.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

cost(X, Y, Y-X) :- edge(X, Y, _).

start(1).
end(n).
