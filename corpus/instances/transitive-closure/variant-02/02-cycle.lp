% Scenario 02: The closure of a cycle.
% @expect sat
% @count 1
% @answer-set { reachable_from(1,1), reachable_from(1,2), reachable_from(1,3),
%               reachable_from(1,4), reachable_from(1,5), reachable_from(2,1),
%               reachable_from(2,2), reachable_from(2,3), reachable_from(2,4),
%               reachable_from(2,5), reachable_from(3,1), reachable_from(3,2),
%               reachable_from(3,3), reachable_from(3,4), reachable_from(3,5),
%               reachable_from(4,1), reachable_from(4,2), reachable_from(4,3),
%               reachable_from(4,4), reachable_from(4,5), reachable_from(5,1),
%               reachable_from(5,2), reachable_from(5,3), reachable_from(5,4),
%               reachable_from(5,5) }
%
% Origin: constructed.
% Scale:  n, the number of vertices. At every n the answer set is every pair
%         of vertices, n * n of them; the one shown is that of n = 5.
% Known:  by argument and by the definition.
% Rests on: instances/transitive-closure/variant-01/02-cycle.lp.
%
% The case of scenario 02 of variant-01, for the encoding path by path. The
% answer sets are the same; the encoding says why.
%
% At size n the grounder works through n * n * n instances of the recursive
% rule.

#include "../../../domains/transitive-closure/variant-02.lp".
#include "../../../shared/graphs/cycle.lp".

#const n = 5.
