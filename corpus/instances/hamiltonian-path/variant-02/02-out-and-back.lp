% Scenario 02: The cheapest paths along a line of points and back.
% @expect sat
% @cost { 9 }
% @count optimal 8
%
% Origin: constructed.
% Scale:  n, the number of vertices. The cost and the count are those of
%         n = 6.
% Known:  by argument.
%
% The points and the costs of scenario 01, where the path ends at point 2.
% The path comes to point n, at a cost of n - 1 or more, and goes from there
% to point 2, at a cost of n - 2 or more. It costs 2n - 3 exactly when it
% turns back nowhere but at point n. Each of the n - 3 points between 2 and n
% is then visited on the way out or on the way back: 2^(n-3) cheapest paths.

#include "../../../domains/hamiltonian-path/variant-02.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.

cost(X, Y, Y-X) :- edge(X, Y, _).

start(1).
end(2).
