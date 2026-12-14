% Scenario 03: Edges that are their own closure.
% @expect sat
% @count 1
% @answer-set { reachable_from(1,2), reachable_from(1,3), reachable_from(1,4),
%               reachable_from(1,5), reachable_from(1,6), reachable_from(2,3),
%               reachable_from(2,4), reachable_from(2,5), reachable_from(2,6),
%               reachable_from(3,4), reachable_from(3,5), reachable_from(3,6),
%               reachable_from(4,5), reachable_from(4,6), reachable_from(5,6) }
%
% Origin: constructed.
% Scale:  n, the number of vertices. At every n the answer set is the pairs
%         X < Y, n(n-1)/2 of them; the one shown is that of n = 6.
% Known:  by argument and by the definition.
%
% An edge leads from every vertex to every greater one. So a path leads only
% to a greater vertex, and each such pair has an edge already: the closure
% adds no pair to the edges. The program chooses nothing and negates nothing,
% so this is its one answer set.
%
% Every path here is an edge, so the form of the rule saves nothing: this
% variant too works through an instance of its recursive rule for each
% X < Y < Z, n(n-1)(n-2)/6 of them.

#include "../../../domains/transitive-closure/variant-01.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.
