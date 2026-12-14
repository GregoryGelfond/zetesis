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
% Rests on: instances/transitive-closure/variant-01/03-complete.lp.
%
% The case of scenario 03 of variant-01, for the encoding path by path. The
% answer sets are the same; the encoding says why.
%
% Every path here is an edge, so the form of the rule costs nothing more:
% variant-01 too works through an instance of its recursive rule for each
% X < Y < Z, n(n-1)(n-2)/6 of them.

#include "../../../domains/transitive-closure/variant-02.lp".
#include "../../../shared/graphs/complete.lp".

#const n = 6.
