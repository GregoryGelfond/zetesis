% Scenario 01: The closure of a line.
% @expect sat
% @count 1
% @answer-set { reachable_from(1,2), reachable_from(1,3), reachable_from(1,4),
%               reachable_from(1,5), reachable_from(2,3), reachable_from(2,4),
%               reachable_from(2,5), reachable_from(3,4), reachable_from(3,5),
%               reachable_from(4,5) }
%
% Origin: constructed.
% Scale:  n, the number of vertices. At every n the answer set is the pairs
%         X < Y, n(n-1)/2 of them; the one shown is that of n = 5.
% Known:  by argument and by the definition.
%
% Every edge leads from a vertex to the next. So a path leads from X to Y
% exactly when X is less than Y. The program chooses nothing and negates
% nothing, so it has one answer set: what its rules derive from the edges.
%
% At size n the grounder works through an instance of the recursive rule for
% each X and Z with X + 1 < Z, (n-1)(n-2)/2 of them.

#include "../../../domains/transitive-closure/variant-01.lp".
#include "../../../shared/graphs/line.lp".

#const n = 5.
